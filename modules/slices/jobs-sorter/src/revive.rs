//! Brings back the kernel's reclaim thread, kswapd, after it gives up.
//!
//! kswapd gives up on a node after 16 runs that reclaim nothing, and from
//! then on every program that needs a page reclaims it itself, stalling
//! as it does. Since 7.2 the give-up is cleared only once the node is
//! balanced, its free memory over the high watermark, so that throttling
//! at a cgroup's `memory.high` can't keep reviving a kswapd that can't
//! balance. But a program reclaims only what it needs, which keeps free
//! memory near the min watermark, under high, so a give-up outlasts
//! whatever caused it, until a lump of memory comes free at once. On 2
//! November one ended in the OOM killer with 20 GB of clean file cache
//! and 117 GB of swap free.
//!
//! So while the node has given up, this asks the jobs slice, agents' work,
//! to give memory back through its `memory.reclaim`: reclaim that makes
//! progress clears the give-up once the node is balanced.
//!
//! A give-up's first ask is sized to what the node is short of. Until 10
//! December every ask was [`WHOLE`], and that day the jobs slice gave a
//! gibibyte back 9 to 29 times an hour, 6 TB since the boot by its own
//! count of pages taken so. In an hour watched a second at a time, two of
//! four give-ups began with free memory over every zone's high watermark,
//! once five times over, one began 132 MiB under it and one 285 MiB under,
//! beside a 10 GB read in the slice. What the slice gives back comes off
//! its file cache, read again from the drive when wanted, and off its
//! programs, which go to swap: two asks ten seconds apart put 363 MiB in
//! the swap file. So the first ask is [`MARGIN`] times the pages the
//! populated zones lack of their high watermarks, [`LEAST`] at the
//! least, and [`WHOLE`] at the most. Whether so little brings kswapd
//! back where a gibibyte did isn't known, so a give-up that outlasts it
//! by [`SOON`] asks for [`WHOLE`], as before, and each line says
//! what was asked and how long the give-up then stood.
//!
//! After that it asks at most once every [`SPACED`], so a give-up that
//! lasts doesn't empty the jobs slice, and each ask the give-up outlasts
//! doubles the wait before the next, up to [`LONGEST`]: on 8 November
//! free memory sat at 70 MB for hours, and an ask every 5 s, 599 in six
//! hours, kept the sorter reclaiming at a whole core and pushed agents'
//! work into swap without clearing anything.

use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

/// The most the jobs slice is asked to give back at once, in bytes: a
/// gibibyte, more than the high watermark of about 375 MB.
pub const WHOLE: u64 = 1 << 30;

/// The least it is asked for, in bytes: where free memory is already
/// over every high watermark, reclaim only has to make progress.
pub const LEAST: u64 = 64 << 20;

/// How many times what the node is short of a give-up's first ask is,
/// since programs go on taking pages while the slice gives them back.
pub const MARGIN: u64 = 2;

/// How long a give-up may outlast its first, sized ask before the jobs
/// slice is asked for [`WHOLE`].
pub const SOON: Duration = Duration::from_secs(2);

/// The time between a give-up's first two asks for [`WHOLE`].
pub const SPACED: Duration = Duration::from_secs(5);

/// The most time between two asks while a give-up lasts.
pub const LONGEST: Duration = Duration::from_mins(5);

/// How often the give-up is looked for.
pub const EVERY: Duration = Duration::from_secs(1);

/// The bytes in a page of /proc/zoneinfo's counts, on the machines this
/// runs on.
const PAGE: u64 = 4096;

/// Whether any node in `zoneinfo`, the text of /proc/zoneinfo, has given
/// up reclaiming.
pub fn hopeless(zoneinfo: &str) -> bool {
    zoneinfo.lines().any(|line| {
        line.trim()
            .strip_prefix("node_unreclaimable:")
            .is_some_and(|flag| flag.trim() != "0")
    })
}

/// What one zone of /proc/zoneinfo says of its room.
#[derive(Default)]
struct Zone {
    free: Option<u64>,
    high: Option<u64>,
    managed: Option<u64>,
}

impl Zone {
    /// The pages this zone lacks of its high watermark: none where it
    /// manages no page, as an empty Movable zone does with a high
    /// watermark of 32 all the same, and none where either figure is
    /// missing.
    fn short(&self) -> u64 {
        if self.managed == Some(0) {
            return 0;
        }
        match (self.free, self.high) {
            (Some(free), Some(high)) => high.saturating_sub(free),
            _ => 0,
        }
    }
}

/// The pages the zones in `zoneinfo` lack of their high watermarks, all
/// told.
pub fn short(zoneinfo: &str) -> u64 {
    let figure = |rest: &str| rest.split_whitespace().next()?.parse::<u64>().ok();
    let mut pages = 0u64;
    let mut zone = Zone::default();
    for line in zoneinfo.lines() {
        let line = line.trim();
        if line.starts_with("Node ") {
            pages = pages.saturating_add(zone.short());
            zone = Zone::default();
        } else if let Some(rest) = line.strip_prefix("pages free") {
            zone.free = figure(rest);
        } else if let Some(rest) = line.strip_prefix("high ") {
            zone.high = figure(rest);
        } else if let Some(rest) = line.strip_prefix("managed ") {
            zone.managed = figure(rest);
        }
    }
    pages.saturating_add(zone.short())
}

/// The bytes a give-up's first ask is for, given the pages the node is
/// `short` of its high watermarks.
pub fn sized(short: u64) -> u64 {
    short
        .saturating_mul(PAGE)
        .saturating_mul(MARGIN)
        .clamp(LEAST, WHOLE)
}

/// `bytes` in whole mebibytes, rounded down, for a line.
fn mib(bytes: u64) -> u64 {
    bytes >> 20
}

/// Where a give-up stands.
struct GaveUp {
    /// When it was first seen.
    began: Instant,
    /// When the jobs slice was last asked.
    asked: Instant,
    /// What it was last asked for, in bytes.
    asked_for: u64,
    /// The wait before the next ask for [`WHOLE`].
    spacing: Duration,
}

/// Asks of the jobs slice while a node has given up.
pub struct Reviver {
    reclaim: PathBuf,
    gave_up: Option<GaveUp>,
}

impl Reviver {
    /// A reviver asking of the cgroup at `jobs`.
    pub fn new(jobs: &Path) -> Reviver {
        Reviver {
            reclaim: jobs.join("memory.reclaim"),
            gave_up: None,
        }
    }

    /// Looks at `zoneinfo` at `now` and asks the jobs slice for memory
    /// back if a node has given up and the last ask is long enough ago.
    /// A give-up's first ask is [`sized`] to what the node is short of;
    /// one it outlasts by [`SOON`] is followed by [`WHOLE`], then
    /// [`WHOLE`] again [`SPACED`] later, then after twice the wait
    /// before, up to [`LONGEST`]. A first ask that is [`WHOLE`] already
    /// is followed [`SPACED`] later. Says whether it asked.
    pub fn step(&mut self, zoneinfo: &str, now: Instant) -> bool {
        if !hopeless(zoneinfo) {
            if let Some(gave_up) = self.gave_up.take() {
                eprintln!(
                    "kswapd came back within {} s of giving up, {} s after the jobs slice was \
                     last asked, for {} MiB.",
                    now.duration_since(gave_up.began).as_secs(),
                    now.duration_since(gave_up.asked).as_secs(),
                    mib(gave_up.asked_for)
                );
            }
            return false;
        }
        let Some(gave_up) = &mut self.gave_up else {
            let short = short(zoneinfo);
            let ask = sized(short);
            self.gave_up = Some(GaveUp {
                began: now,
                asked: now,
                asked_for: ask,
                spacing: SPACED,
            });
            self.ask(
                ask,
                &format!(
                    "kswapd gave up reclaiming {} MiB short of its high marks",
                    mib(short.saturating_mul(PAGE))
                ),
            );
            return true;
        };
        let waited = now.duration_since(gave_up.asked);
        let was = gave_up.asked_for;
        if was < WHOLE {
            if waited < SOON {
                return false;
            }
        } else {
            if waited < gave_up.spacing {
                return false;
            }
            // The give-up outlasted the last whole ask, so this one waits
            // longer for the next.
            gave_up.spacing = (gave_up.spacing * 2).min(LONGEST);
        }
        gave_up.asked = now;
        gave_up.asked_for = WHOLE;
        self.ask(
            WHOLE,
            &format!(
                "kswapd gave up reclaiming and stayed so {} s after the jobs slice was asked \
                 for {} MiB",
                waited.as_secs(),
                mib(was)
            ),
        );
        true
    }

    /// Asks the jobs slice for `bytes` back and says so after `why`.
    fn ask(&self, bytes: u64, why: &str) {
        // A reclaim that falls short of the ask says so, having still
        // given back what it could, which is what clears the give-up.
        match fs::write(&self.reclaim, bytes.to_string()) {
            Ok(()) => eprintln!(
                "{why}, so the jobs slice gave back {} MiB to bring it back.",
                mib(bytes)
            ),
            Err(error) => eprintln!(
                "{why}, and the jobs slice gave back less than {} MiB: {error}",
                mib(bytes)
            ),
        }
    }
}

/// Revives kswapd for as long as the program runs, on a thread of its own,
/// since an ask can take a second.
pub fn watch(jobs: &Path) {
    let mut reviver = Reviver::new(jobs);
    thread::spawn(move || {
        loop {
            if let Ok(zoneinfo) = fs::read_to_string("/proc/zoneinfo") {
                reviver.step(&zoneinfo, Instant::now());
            }
            thread::sleep(EVERY);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder of the test's own, standing in for the jobs slice.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("revive-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// /proc/zoneinfo's shape for two nodes, cut to what it says of each
    /// one's give-up: `node_0`'s flag, then `node_1`'s. Its second node
    /// is 156,534 pages short of its high watermark, 611 MiB, so a
    /// give-up here asks for [`WHOLE`] from the first.
    fn zoneinfo(node_0: u8, node_1: u8) -> String {
        format!(
            "Node 0, zone      DMA\n  per-node stats\n      nr_inactive_anon 3890471\n  \
             node_unreclaimable:  {node_0}\n  start_pfn:           1\n  \
             pages free     2785\n        min      3\n        high     41\n\
             Node 1, zone   Normal\n  per-node stats\n  \
             pages free     19119\n        min      16467\n        high     175653\n  \
             node_unreclaimable:  {node_1}\n"
        )
    }

    #[test]
    fn a_node_that_gave_up_is_seen() {
        assert!(
            hopeless(&zoneinfo(1, 1)),
            "node_unreclaimable: 1 on both nodes is a give-up"
        );
        assert!(
            !hopeless(&zoneinfo(0, 0)),
            "node_unreclaimable: 0 on both nodes is no give-up"
        );
    }

    #[test]
    fn one_node_that_gave_up_is_enough() {
        // kswapd runs per node, so one node that gave up stalls whatever
        // allocates from it, however well the other reclaims.
        assert!(
            hopeless(&zoneinfo(1, 0)),
            "node 0 at 1 and node 1 at 0 is a give-up, though node 1 reclaims"
        );
        assert!(
            hopeless(&zoneinfo(0, 1)),
            "node 0 at 0 and node 1 at 1 is a give-up, though node 0 reclaims"
        );
    }

    #[test]
    fn a_give_up_asks_the_jobs_slice_for_memory_back() {
        let folder = folder("asks");
        let mut reviver = Reviver::new(folder.as_path());
        assert!(
            reviver.step(&zoneinfo(1, 1), Instant::now()),
            "a give-up is asked of at once"
        );
        assert_eq!(
            asked(folder.as_path()),
            WHOLE,
            "a node 611 MiB short asks for the whole gibibyte"
        );
    }

    /// What the jobs slice standing in `folder` was last asked for, in
    /// bytes.
    fn asked(folder: &Path) -> u64 {
        fs::read_to_string(folder.join("memory.reclaim"))
            .unwrap()
            .parse()
            .unwrap()
    }

    /// /proc/zoneinfo as optimus printed it on 10 December, cut to the
    /// lines this reads: one node of three populated zones and an empty
    /// Movable one, its Normal zone with `free` pages against a high
    /// watermark of 96,055, and every zone saying `flag`.
    fn optimus(free: u64, flag: u8) -> String {
        format!(
            "Node 0, zone      DMA\n  pages free     2777\n        min      3\n        \
             low      12\n        high     21\n        present  3998\n        \
             managed  3840\n  node_unreclaimable:  {flag}\n\
             Node 0, zone    DMA32\n  pages free     63491\n        min      424\n        \
             low      1450\n        high     2476\n        present  427151\n        \
             managed  410739\n  node_unreclaimable:  {flag}\n\
             Node 0, zone   Normal\n  pages free     {free}\n        min      16467\n        \
             low      56261\n        high     96055\n        present  16217088\n        \
             managed  15917972\n  node_unreclaimable:  {flag}\n\
             Node 0, zone  Movable\n  pages free     0\n        min      32\n        \
             low      32\n        high     32\n        present  0\n        managed  0\n"
        )
    }

    #[test]
    fn a_node_is_short_by_what_its_zones_lack_of_their_high_marks() {
        assert_eq!(
            short(&optimus(23_044, 1)),
            96_055 - 23_044,
            "Normal at 23,044 free of a 96,055 high is 73,011 pages short; DMA and DMA32 \
             are over theirs"
        );
        assert_eq!(
            short(&optimus(494_674, 1)),
            0,
            "Normal at 494,674 free is over its high, so the node is short of nothing"
        );
        assert_eq!(
            short(&zoneinfo(1, 1)),
            175_653 - 19_119,
            "zones that name nothing managed still count"
        );
    }

    #[test]
    fn a_zone_that_manages_nothing_is_short_of_nothing() {
        // An empty Movable zone has no free page and a high watermark of
        // 32 all the same, on every machine: 32 pages short forever.
        assert_eq!(
            short(&optimus(96_055, 1)),
            0,
            "Movable, 0 free of a 32 high with 0 managed, is left out"
        );
    }

    #[test]
    fn a_first_ask_is_twice_what_the_node_is_short_of() {
        assert_eq!(
            sized(73_011),
            73_011 * 4096 * 2,
            "73,011 pages short asks for 146,022 pages, 570 MiB"
        );
        assert_eq!(sized(0), LEAST, "short of nothing still asks the least");
        assert_eq!(
            sized(100),
            LEAST,
            "100 pages short is under the least, so the least is asked"
        );
        assert_eq!(
            sized(156_534),
            WHOLE,
            "156,534 pages short would be 1,222 MiB, so the whole is asked"
        );
        assert_eq!(
            sized(u64::MAX),
            WHOLE,
            "a figure past counting asks the whole"
        );
    }

    #[test]
    fn a_give_up_with_room_to_spare_asks_for_the_least() {
        let folder = folder("least");
        let mut reviver = Reviver::new(folder.as_path());
        assert!(
            reviver.step(&optimus(494_674, 1), Instant::now()),
            "a give-up is asked of at once, room or no room"
        );
        assert_eq!(
            asked(folder.as_path()),
            LEAST,
            "free over every high mark asks for 64 MiB, not a gibibyte"
        );
    }

    #[test]
    fn a_give_up_short_of_room_asks_for_its_shortfall() {
        let folder = folder("sized");
        let mut reviver = Reviver::new(folder.as_path());
        assert!(reviver.step(&optimus(23_044, 1), Instant::now()));
        assert_eq!(
            asked(folder.as_path()),
            73_011 * 4096 * 2,
            "73,011 pages short asks for twice that"
        );
    }

    #[test]
    fn a_give_up_that_outlasts_its_sized_ask_asks_for_the_whole() {
        let folder = folder("then-whole");
        let mut reviver = Reviver::new(folder.as_path());
        let began = Instant::now();
        let at = |seconds| began + Duration::from_secs(seconds);
        assert!(
            reviver.step(&optimus(494_674, 1), at(0)),
            "asked at 0 s, the least"
        );
        assert!(
            !reviver.step(&optimus(494_674, 1), at(1)),
            "not at 1 s, short of SOON"
        );
        assert_eq!(
            asked(folder.as_path()),
            LEAST,
            "nothing more was asked at 1 s"
        );
        assert!(
            reviver.step(&optimus(494_674, 1), at(2)),
            "asked at 2 s, SOON after the sized ask the give-up outlasted"
        );
        assert_eq!(
            asked(folder.as_path()),
            WHOLE,
            "the second ask is the whole, whatever room the node reads"
        );
        assert!(
            !reviver.step(&optimus(494_674, 1), at(6)),
            "not at 6 s, 4 s into the whole's SPACED wait"
        );
        assert!(
            reviver.step(&optimus(494_674, 1), at(7)),
            "asked at 7 s, SPACED after the first whole"
        );
        assert!(
            !reviver.step(&optimus(494_674, 1), at(16)),
            "not at 16 s, 9 s into a doubled 10 s wait"
        );
        assert!(
            reviver.step(&optimus(494_674, 1), at(17)),
            "asked at 17 s, once the doubled wait was out"
        );
        assert_eq!(asked(folder.as_path()), WHOLE, "every later ask is whole");
    }

    #[test]
    fn a_give_up_the_sized_ask_clears_is_asked_of_no_more() {
        let folder = folder("cleared");
        let mut reviver = Reviver::new(folder.as_path());
        let began = Instant::now();
        let at = |seconds| began + Duration::from_secs(seconds);
        assert!(
            reviver.step(&optimus(62_220, 1), at(0)),
            "asked at 0 s, sized"
        );
        assert!(
            !reviver.step(&optimus(461_199, 0), at(1)),
            "the give-up cleared at 1 s: no ask"
        );
        assert!(
            !reviver.step(&optimus(461_199, 0), at(2)),
            "still clear at 2 s: no whole follows a give-up that cleared"
        );
        assert_eq!(
            asked(folder.as_path()),
            (96_055 - 62_220) * 4096 * 2,
            "the one ask was the sized one, 264 MiB"
        );
        assert!(
            reviver.step(&optimus(494_674, 1), at(3)),
            "a new give-up at 3 s is asked of at once"
        );
        assert_eq!(
            asked(folder.as_path()),
            LEAST,
            "and sized afresh, not whole"
        );
    }

    #[test]
    fn nothing_is_asked_while_reclaim_goes_on() {
        let folder = folder("quiet");
        let mut reviver = Reviver::new(folder.as_path());
        assert!(
            !reviver.step(&zoneinfo(0, 0), Instant::now()),
            "no give-up, no ask"
        );
        assert!(
            !folder.as_path().join("memory.reclaim").exists(),
            "with no give-up, memory.reclaim is never written"
        );
    }

    #[test]
    fn a_give_up_that_lasts_is_asked_of_again_only_once_spaced() {
        let folder = folder("spaced");
        let mut reviver = Reviver::new(folder.as_path());
        let began = Instant::now();
        assert!(
            reviver.step(&zoneinfo(1, 1), began),
            "a give-up's first ask is at once"
        );
        assert!(
            !reviver.step(&zoneinfo(1, 1), began + Duration::from_secs(1)),
            "1 s after an ask is too soon"
        );
        assert!(
            reviver.step(&zoneinfo(1, 1), began + SPACED),
            "SPACED after the first ask comes the second"
        );
    }

    #[test]
    fn a_give_up_that_outlasts_each_ask_is_asked_of_less_and_less() {
        // On 8 November free memory sat at 70 MB under a 686 MB high
        // watermark for hours, and an ask every 5 s, 599 in six hours,
        // kept the sorter reclaiming at a whole core and pushed agents'
        // work into swap without ever clearing the give-up.
        //
        // Every wait these tests name, here and below, is SPACED doubled
        // so many times, so each holds only while SPACED is 5 s.
        const {
            assert!(
                SPACED.as_secs() == 5,
                "these steps are timed for a 5 s SPACED"
            );
        };
        let folder = folder("backs-off");
        let mut reviver = Reviver::new(folder.as_path());
        let began = Instant::now();
        let at = |seconds| began + Duration::from_secs(seconds);
        assert!(
            reviver.step(&zoneinfo(1, 1), at(0)),
            "asked at 0 s, at once"
        );
        assert!(
            reviver.step(&zoneinfo(1, 1), at(5)),
            "asked at 5 s, SPACED after the first"
        );
        assert!(
            !reviver.step(&zoneinfo(1, 1), at(14)),
            "not at 14 s, 9 s into a 10 s wait"
        );
        assert!(
            reviver.step(&zoneinfo(1, 1), at(15)),
            "asked at 15 s, once the doubled 10 s wait was out"
        );
        assert!(
            !reviver.step(&zoneinfo(1, 1), at(34)),
            "not at 34 s, 19 s into a 20 s wait"
        );
        assert!(
            reviver.step(&zoneinfo(1, 1), at(35)),
            "asked at 35 s, once the doubled 20 s wait was out"
        );
        // Each ask after doubles the wait for the next, from 40 s until
        // it reaches LONGEST, where it stays.
        let longest = LONGEST.as_secs();
        let mut asked = 35;
        for wait in [40, 80, 160, longest, longest, longest] {
            let due = asked + wait;
            assert!(
                !reviver.step(&zoneinfo(1, 1), at(due - 1)),
                "not at {} s, 1 s short of the {wait} s wait from {asked} s",
                due - 1
            );
            assert!(
                reviver.step(&zoneinfo(1, 1), at(due)),
                "asked at {due} s, once the {wait} s wait from {asked} s was out"
            );
            asked = due;
        }
    }

    #[test]
    fn a_cleared_give_up_starts_the_spacing_again() {
        let folder = folder("starts-again");
        let mut reviver = Reviver::new(folder.as_path());
        let began = Instant::now();
        let at = |seconds| began + Duration::from_secs(seconds);
        assert!(
            reviver.step(&zoneinfo(1, 1), at(0)),
            "asked at 0 s, at once"
        );
        assert!(
            reviver.step(&zoneinfo(1, 1), at(5)),
            "asked at 5 s, SPACED after the first"
        );
        assert!(
            reviver.step(&zoneinfo(1, 1), at(15)),
            "asked at 15 s, once the doubled 10 s wait was out"
        );
        assert!(
            !reviver.step(&zoneinfo(0, 0), at(16)),
            "the give-up cleared at 16 s: no ask"
        );
        assert!(
            reviver.step(&zoneinfo(1, 1), at(17)),
            "a new give-up at 17 s is asked of at once"
        );
        assert!(
            reviver.step(&zoneinfo(1, 1), at(22)),
            "asked at 22 s: the wait starts again at SPACED, not 20 s"
        );
    }
}
