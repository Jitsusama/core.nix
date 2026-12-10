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
//! the swap file. So the first ask is [`MARGIN`] times what the zones
//! lack of their high watermarks, [`LEAST`] at the least, and [`WHOLE`]
//! at the most. Whether so little brings kswapd back where a gibibyte
//! did isn't known, so a give-up still standing at the next look is
//! asked for the rest of [`WHOLE`], which is the gibibyte as before, a
//! look late. Where the zones' room can't be read, the first ask is
//! [`WHOLE`]. Each line says what was asked, and the line that ends a
//! give-up says how many asks it took and how much in all, so the
//! journal counts how often the sized ask was enough.
//!
//! After its gibibyte a give-up is asked at most once every [`SPACED`],
//! so one that lasts doesn't empty the jobs slice, and each ask the
//! give-up outlasts doubles the wait before the next, up to [`LONGEST`]:
//! on 8 November free memory sat at 70 MB for hours, and an ask every
//! 5 s, 599 in six hours, kept the sorter reclaiming at a whole core and
//! pushed agents' work into swap without clearing anything.

use std::ffi::{c_int, c_long};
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

/// The time between a give-up's first two asks once it has been asked
/// for [`WHOLE`] in all.
pub const SPACED: Duration = Duration::from_secs(5);

/// The most time between two asks while a give-up lasts.
pub const LONGEST: Duration = Duration::from_mins(5);

/// How often the give-up is looked for.
pub const EVERY: Duration = Duration::from_secs(1);

unsafe extern "C" {
    fn sysconf(name: c_int) -> c_long;
}

/// `sysconf`'s name for the bytes in a page, on Linux.
const SC_PAGESIZE: c_int = 30;

/// The bytes in a page of memory on the running kernel, which is what
/// /proc/zoneinfo counts in: 4 KiB on most machines and 16 KiB on some,
/// and none where the kernel won't say.
pub fn page() -> Option<u64> {
    // SAFETY: sysconf only reads a constant of the running system.
    let bytes = unsafe { sysconf(SC_PAGESIZE) };
    u64::try_from(bytes).ok().filter(|bytes| *bytes > 0)
}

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
    /// The pages this zone lacks of its high watermark: nought where it
    /// manages no page, as an empty Movable zone does with a high
    /// watermark of 32 all the same, and none where either figure is
    /// missing.
    fn short(&self) -> Option<u64> {
        if self.managed == Some(0) {
            return Some(0);
        }
        Some(self.high?.saturating_sub(self.free?))
    }
}

/// The pages the zones in `zoneinfo` lack of their high watermarks, all
/// told: none where it names no zone, or one whose free pages or high
/// watermark can't be read, so that a text this can't read is never
/// taken for a node with room to spare.
pub fn short(zoneinfo: &str) -> Option<u64> {
    // A zone's own figures are a name, spaces and a number. The lines of
    // its per-processor lists, `high:` among them, end their names with
    // a colon, and are passed over.
    let figure = |line: &str, name: &str| -> Option<u64> {
        let rest = line.strip_prefix(name)?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        rest.trim().parse().ok()
    };
    let mut pages = 0u64;
    let mut zone: Option<Zone> = None;
    for line in zoneinfo.lines() {
        let line = line.trim();
        if line.starts_with("Node ") {
            if let Some(zone) = zone.replace(Zone::default()) {
                pages = pages.saturating_add(zone.short()?);
            }
        } else if let Some(zone) = &mut zone {
            if let Some(free) = figure(line, "pages free") {
                zone.free = Some(free);
            } else if let Some(high) = figure(line, "high") {
                zone.high = Some(high);
            } else if let Some(managed) = figure(line, "managed") {
                zone.managed = Some(managed);
            }
        }
    }
    Some(pages.saturating_add(zone?.short()?))
}

/// The bytes a give-up's first ask is for, given the bytes the node is
/// `short` of its high watermarks.
pub fn sized(short: u64) -> u64 {
    short.saturating_mul(MARGIN).clamp(LEAST, WHOLE)
}

/// `bytes` in whole mebibytes, rounded down, for a line.
fn mib(bytes: u64) -> u64 {
    bytes >> 20
}

/// Where a give-up stands.
struct GaveUp {
    /// When it was first seen.
    began: Instant,
    /// The bytes the node was short of its high watermarks then, or
    /// none where that couldn't be read.
    short: Option<u64>,
    /// When the jobs slice was last asked.
    asked: Instant,
    /// What it was last asked for, in bytes.
    asked_for: u64,
    /// How many times it has been asked.
    asks: u32,
    /// What it has been asked for in all, in bytes.
    in_all: u64,
    /// The wait before the next ask, once it has been asked for
    /// [`WHOLE`] in all.
    spacing: Duration,
}

impl GaveUp {
    /// How far short the node was when it began, for a line.
    fn was_short(&self) -> String {
        self.short.map_or_else(
            || "how far short of its high marks can't be read".to_owned(),
            |bytes| format!("{} MiB short of its high marks", mib(bytes)),
        )
    }

    /// The line that says it ended at `now`.
    fn ended(&self, now: Instant) -> String {
        let asks = match self.asks {
            1 => "once".to_owned(),
            asks => format!("{asks} times"),
        };
        format!(
            "kswapd came back {} s after giving up, {}: the jobs slice was asked {asks}, \
             for {} MiB in all, last {} s before.",
            now.duration_since(self.began).as_secs(),
            self.was_short(),
            mib(self.in_all),
            now.duration_since(self.asked).as_secs()
        )
    }
}

/// Asks of the jobs slice while a node has given up.
pub struct Reviver {
    reclaim: PathBuf,
    /// The bytes in a page of /proc/zoneinfo's counts, where known.
    page: Option<u64>,
    gave_up: Option<GaveUp>,
    /// Each line to say in the journal, oldest first, until [`watch`]
    /// says it.
    said: Vec<String>,
}

impl Reviver {
    /// A reviver asking of the cgroup at `jobs`, on a kernel whose pages
    /// are `page` bytes.
    pub fn new(jobs: &Path, page: Option<u64>) -> Reviver {
        Reviver {
            reclaim: jobs.join("memory.reclaim"),
            page,
            gave_up: None,
            said: Vec::new(),
        }
    }

    /// Looks at `zoneinfo` at `now` and asks the jobs slice for memory
    /// back if a node has given up and the last ask is long enough ago.
    /// A give-up's first ask is [`sized`] to what the node is short of,
    /// or [`WHOLE`] where that can't be read; one still standing at the
    /// next look is asked for what is left of [`WHOLE`]; then [`WHOLE`]
    /// again [`SPACED`] later, then after twice the wait before, up to
    /// [`LONGEST`]. Says whether it asked.
    pub fn step(&mut self, zoneinfo: &str, now: Instant) -> bool {
        if !hopeless(zoneinfo) {
            if let Some(gave_up) = self.gave_up.take() {
                self.said.push(gave_up.ended(now));
            }
            return false;
        }
        let Some(gave_up) = &mut self.gave_up else {
            let short = self
                .page
                .and_then(|page| Some(short(zoneinfo)?.saturating_mul(page)));
            let ask = short.map_or(WHOLE, sized);
            let gave_up = GaveUp {
                began: now,
                short,
                asked: now,
                asked_for: ask,
                asks: 1,
                in_all: ask,
                spacing: SPACED,
            };
            let why = format!("kswapd gave up reclaiming, {}", gave_up.was_short());
            self.gave_up = Some(gave_up);
            self.ask(ask, &why);
            return true;
        };
        let waited = now.duration_since(gave_up.asked);
        let ask = if gave_up.in_all < WHOLE {
            // The sized ask didn't bring kswapd back by this look, so the
            // give-up gets the rest of the gibibyte it had before.
            WHOLE - gave_up.in_all
        } else {
            if waited < gave_up.spacing {
                return false;
            }
            // The give-up outlasted a whole gibibyte, so this ask waits
            // longer for the next.
            gave_up.spacing = (gave_up.spacing * 2).min(LONGEST);
            WHOLE
        };
        let why = format!(
            "kswapd gave up reclaiming and stayed so {} s after the jobs slice was asked for \
             {} MiB",
            waited.as_secs(),
            mib(gave_up.asked_for)
        );
        gave_up.asked = now;
        gave_up.asked_for = ask;
        gave_up.asks = gave_up.asks.saturating_add(1);
        gave_up.in_all = gave_up.in_all.saturating_add(ask);
        self.ask(ask, &why);
        true
    }

    /// Asks the jobs slice for `bytes` back and has it said after `why`.
    fn ask(&mut self, bytes: u64, why: &str) {
        // A reclaim that falls short of the ask says so, having still
        // given back what it could, which is what clears the give-up.
        let line = match fs::write(&self.reclaim, bytes.to_string()) {
            Ok(()) => format!(
                "{why}, so the jobs slice gave back {} MiB to bring it back.",
                mib(bytes)
            ),
            Err(error) => format!(
                "{why}, and the jobs slice gave back less than {} MiB: {error}",
                mib(bytes)
            ),
        };
        self.said.push(line);
    }
}

/// Revives kswapd for as long as the program runs, on a thread of its own,
/// since an ask can take a second.
pub fn watch(jobs: &Path) {
    let mut reviver = Reviver::new(jobs, page());
    thread::spawn(move || {
        loop {
            if let Ok(zoneinfo) = fs::read_to_string("/proc/zoneinfo") {
                reviver.step(&zoneinfo, Instant::now());
                for line in reviver.said.drain(..) {
                    eprintln!("{line}");
                }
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

    /// A reviver asking of `folder` on a kernel of 4 KiB pages.
    fn reviver(folder: &Path) -> Reviver {
        Reviver::new(folder, Some(4096))
    }

    /// What the jobs slice standing in `folder` was last asked for, in
    /// bytes.
    fn asked(folder: &Path) -> u64 {
        fs::read_to_string(folder.join("memory.reclaim"))
            .unwrap()
            .parse()
            .unwrap()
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

    /// One populated zone as /proc/zoneinfo prints it, with the lines
    /// around its room that aren't its room: its counters, and each
    /// processor's own `high:` after the zone's.
    fn zone(name: &str, free: u64, high: u64, managed: u64, flag: u8) -> String {
        format!(
            "Node 0, zone {name:>8}\n  per-node stats\n      nr_inactive_anon 3890471\n  \
             pages free     {free}\n        boost    0\n        min      {min}\n        \
             low      {low}\n        high     {high}\n        promo    {promo}\n        \
             spanned  16217088\n        present  16217088\n        managed  {managed}\n        \
             cma      0\n        protection: (0, 0, 0, 0, 0)\n      nr_free_pages {free}\n      \
             nr_zone_inactive_anon 3890471\n  pagesets\n    cpu: 0\n              \
             count: 512\n              high:  29760\n              batch: 63\n              \
             high_min: 3720\n              high_max: 29760\n    cpu: 1\n              \
             count: 21\n              high:  29760\n              batch: 63\n  \
             node_unreclaimable:  {flag}\n  start_pfn:           1048576\n",
            min = high / 6,
            low = high / 2,
            promo = high + high / 3,
        )
    }

    /// /proc/zoneinfo as a laptop of 62 GiB printed it on 10 December:
    /// one node of three populated zones and an empty Movable one, its
    /// DMA32 zone with `dma32` pages free against a high watermark of
    /// 2,476, its Normal zone with `normal` against 96,055, and every
    /// populated zone saying `flag`.
    fn zones(dma32: u64, normal: u64, flag: u8) -> String {
        format!(
            "{}{}{}Node 0, zone  Movable\n  pages free     0\n        boost    0\n        \
             min      32\n        low      32\n        high     32\n        promo    32\n        \
             spanned  0\n        present  0\n        managed  0\n        cma      0\n        \
             protection: (0, 0, 0, 0, 0)\n",
            zone("DMA", 2_777, 21, 3_840, flag),
            zone("DMA32", dma32, 2_476, 410_739, flag),
            zone("Normal", normal, 96_055, 15_917_972, flag),
        )
    }

    /// The same with DMA32 as it stood, 63,491 pages free, and its
    /// Normal zone with `free`.
    fn laptop(free: u64, flag: u8) -> String {
        zones(63_491, free, flag)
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
    fn a_page_is_what_the_kernel_says_it_is() {
        let page = page().expect("the kernel says its page size");
        assert!(
            page >= 4096 && page.is_power_of_two(),
            "a page of {page} bytes is neither 4 KiB nor a power of two over it"
        );
    }

    #[test]
    fn a_node_is_short_by_what_its_zones_lack_of_their_high_marks() {
        assert_eq!(
            short(&laptop(23_044, 1)),
            Some(96_055 - 23_044),
            "Normal at 23,044 free of a 96,055 high is 73,011 pages short; DMA and DMA32 \
             are over theirs"
        );
        assert_eq!(
            short(&laptop(494_674, 1)),
            Some(0),
            "Normal at 494,674 free is over its high, so the node is short of nothing"
        );
        assert_eq!(
            short(&zoneinfo(1, 1)),
            Some(175_653 - 19_119),
            "zones that name nothing managed still count"
        );
    }

    #[test]
    fn every_zone_short_of_its_mark_counts() {
        assert_eq!(
            short(&zones(1_000, 23_044, 1)),
            Some((2_476 - 1_000) + (96_055 - 23_044)),
            "DMA32 1,476 pages short and Normal 73,011 short are 74,487 short together"
        );
        let two_nodes = format!(
            "{}{}",
            zone("Normal", 90_000, 96_055, 15_917_972, 1),
            zone("Normal", 95_000, 96_055, 15_917_972, 0).replace("Node 0", "Node 1"),
        );
        assert_eq!(
            short(&two_nodes),
            Some((96_055 - 90_000) + (96_055 - 95_000)),
            "a node 6,055 pages short and another 1,055 short are 7,110 short together"
        );
    }

    #[test]
    fn a_zone_that_manages_nothing_is_short_of_nothing() {
        // An empty Movable zone has no free page and a high watermark of
        // 32 all the same, on every machine: 32 pages short forever.
        assert_eq!(
            short(&laptop(96_055, 1)),
            Some(0),
            "Movable, 0 free of a 32 high with 0 managed, is left out"
        );
    }

    #[test]
    fn a_processors_own_high_is_not_the_zones() {
        // Each processor's list prints `high:  29760` after the zone's
        // own `high     96055`. Read as the zone's, Normal at 23,044
        // free would be 6,716 pages short, not 73,011.
        let text = laptop(23_044, 1);
        assert!(
            text.contains("high:  29760") && text.contains("high_max: 29760"),
            "the fixture holds the per-processor lines this must pass over"
        );
        assert_eq!(short(&text), Some(73_011));
    }

    #[test]
    fn a_text_that_cannot_be_read_is_short_of_none_not_nought() {
        assert_eq!(short(""), None, "no zone at all");
        assert_eq!(
            short("node_unreclaimable:  1\n"),
            None,
            "a flag under no zone"
        );
        assert_eq!(
            short(&laptop(23_044, 1).replace("high     96055", "above    96055")),
            None,
            "a zone whose high watermark goes by another name"
        );
        assert_eq!(
            short(&laptop(23_044, 1).replace("pages free     23044", "pages free     many")),
            None,
            "a zone whose free pages aren't a number"
        );
    }

    #[test]
    fn a_first_ask_is_twice_what_the_node_is_short_of() {
        assert_eq!(
            sized(73_011 * 4096),
            73_011 * 4096 * 2,
            "285 MiB short asks for 570 MiB"
        );
        assert_eq!(sized(0), LEAST, "short of nothing still asks the least");
        assert_eq!(
            sized(100 * 4096),
            LEAST,
            "100 pages short is under the least, so the least is asked"
        );
        assert_eq!(
            sized(156_534 * 4096),
            WHOLE,
            "611 MiB short would be 1,222 MiB, so the whole is asked"
        );
        assert_eq!(
            sized(1 << 63),
            WHOLE,
            "a figure whose double is past counting asks the whole, not what it wraps to"
        );
    }

    #[test]
    fn a_give_up_asks_the_jobs_slice_for_memory_back() {
        let folder = folder("asks");
        let mut reviver = reviver(folder.as_path());
        assert!(
            reviver.step(&zoneinfo(1, 1), Instant::now()),
            "a give-up is asked of at once"
        );
        assert_eq!(
            asked(folder.as_path()),
            WHOLE,
            "a node 611 MiB short asks for the whole gibibyte"
        );
        assert_eq!(
            reviver.said,
            [
                "kswapd gave up reclaiming, 611 MiB short of its high marks, so the jobs slice \
              gave back 1024 MiB to bring it back."
            ]
        );
    }

    #[test]
    fn a_give_up_with_room_to_spare_asks_for_the_least() {
        let folder = folder("least");
        let mut reviver = reviver(folder.as_path());
        assert!(
            reviver.step(&laptop(494_674, 1), Instant::now()),
            "a give-up is asked of at once, room or no room"
        );
        assert_eq!(
            asked(folder.as_path()),
            LEAST,
            "free over every high mark asks for 64 MiB, not a gibibyte"
        );
        assert_eq!(
            reviver.said,
            [
                "kswapd gave up reclaiming, 0 MiB short of its high marks, so the jobs slice \
              gave back 64 MiB to bring it back."
            ]
        );
    }

    #[test]
    fn a_give_up_short_of_room_asks_for_its_shortfall() {
        let folder = folder("sized");
        let mut reviver = reviver(folder.as_path());
        assert!(reviver.step(&laptop(23_044, 1), Instant::now()));
        assert_eq!(
            asked(folder.as_path()),
            73_011 * 4096 * 2,
            "73,011 pages short asks for twice that"
        );
        assert_eq!(
            reviver.said,
            [
                "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
              gave back 570 MiB to bring it back."
            ]
        );
    }

    #[test]
    fn a_shortfall_is_counted_in_the_kernels_own_pages() {
        // 6,000 pages short is 23 MiB where a page is 4 KiB and 93 MiB
        // where it is 16 KiB, as on a laptop whose graphics need them.
        let small = folder("small-pages");
        let mut reviver = Reviver::new(small.as_path(), Some(4096));
        assert!(reviver.step(&laptop(90_055, 1), Instant::now()));
        assert_eq!(
            asked(small.as_path()),
            LEAST,
            "twice 23 MiB is under the least"
        );
        let large = folder("large-pages");
        let mut reviver = Reviver::new(large.as_path(), Some(16_384));
        assert!(reviver.step(&laptop(90_055, 1), Instant::now()));
        assert_eq!(
            asked(large.as_path()),
            6_000 * 16_384 * 2,
            "twice 93 MiB is asked whole"
        );
        assert_eq!(
            reviver.said,
            [
                "kswapd gave up reclaiming, 93 MiB short of its high marks, so the jobs slice \
              gave back 187 MiB to bring it back."
            ]
        );
    }

    #[test]
    fn a_give_up_whose_room_cannot_be_read_asks_for_the_whole() {
        let unread = laptop(494_674, 1).replace("high     96055", "above    96055");
        let folder = folder("unread");
        let mut reviver = reviver(folder.as_path());
        assert!(reviver.step(&unread, Instant::now()));
        assert_eq!(
            asked(folder.as_path()),
            WHOLE,
            "a zone with no high watermark to read asks as it did before sizing"
        );
        assert_eq!(
            reviver.said,
            [
                "kswapd gave up reclaiming, how far short of its high marks can't be read, so the \
              jobs slice gave back 1024 MiB to bring it back."
            ]
        );
        let pageless = self::folder("pageless");
        let mut reviver = Reviver::new(pageless.as_path(), None);
        assert!(reviver.step(&laptop(494_674, 1), Instant::now()));
        assert_eq!(
            asked(pageless.as_path()),
            WHOLE,
            "a kernel that won't say its page size asks as it did before sizing"
        );
    }

    #[test]
    fn a_give_up_that_outlasts_its_sized_ask_gets_the_rest_of_the_whole() {
        const {
            assert!(
                SPACED.as_secs() == 5,
                "these steps are timed for a 5 s SPACED"
            );
        };
        let folder = folder("then-the-rest");
        let mut reviver = reviver(folder.as_path());
        let began = Instant::now();
        let at = |seconds| began + Duration::from_secs(seconds);
        assert!(
            reviver.step(&laptop(23_044, 1), at(0)),
            "asked at 0 s, 570 MiB for 285 short"
        );
        assert!(
            reviver.step(&laptop(23_044, 1), at(1)),
            "asked at 1 s, the next look, the give-up still standing"
        );
        assert_eq!(
            asked(folder.as_path()),
            WHOLE - 73_011 * 4096 * 2,
            "the second ask is what the first left of a gibibyte, 453 MiB, not a gibibyte more"
        );
        assert!(
            !reviver.step(&laptop(23_044, 1), at(5)),
            "not at 5 s, 4 s into the SPACED wait that follows a whole gibibyte"
        );
        assert!(
            reviver.step(&laptop(23_044, 1), at(6)),
            "asked at 6 s, SPACED after the gibibyte was made up"
        );
        assert_eq!(asked(folder.as_path()), WHOLE, "and for a whole gibibyte");
        assert!(
            !reviver.step(&laptop(23_044, 1), at(15)),
            "not at 15 s, 9 s into a doubled 10 s wait"
        );
        assert!(
            reviver.step(&laptop(23_044, 1), at(16)),
            "asked at 16 s, once the doubled wait was out"
        );
        assert!(
            !reviver.step(&laptop(461_199, 0), at(18)),
            "the give-up cleared at 18 s: no ask"
        );
        assert_eq!(
            reviver.said,
            [
                "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
                 gave back 570 MiB to bring it back.",
                "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
                 570 MiB, so the jobs slice gave back 453 MiB to bring it back.",
                "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
                 453 MiB, so the jobs slice gave back 1024 MiB to bring it back.",
                "kswapd gave up reclaiming and stayed so 10 s after the jobs slice was asked for \
                 1024 MiB, so the jobs slice gave back 1024 MiB to bring it back.",
                "kswapd came back 18 s after giving up, 285 MiB short of its high marks: the jobs \
                 slice was asked 4 times, for 3072 MiB in all, last 2 s before.",
            ]
        );
    }

    #[test]
    fn a_give_up_the_sized_ask_clears_is_asked_of_no_more() {
        let folder = folder("cleared");
        let mut reviver = reviver(folder.as_path());
        let began = Instant::now();
        let at = |seconds| began + Duration::from_secs(seconds);
        assert!(
            reviver.step(&laptop(62_220, 1), at(0)),
            "asked at 0 s, sized"
        );
        assert!(
            !reviver.step(&laptop(461_199, 0), at(1)),
            "the give-up cleared at 1 s: no ask"
        );
        assert!(
            !reviver.step(&laptop(461_199, 0), at(2)),
            "still clear at 2 s: nothing follows a give-up that cleared"
        );
        assert_eq!(
            asked(folder.as_path()),
            (96_055 - 62_220) * 4096 * 2,
            "the one ask was the sized one, 264 MiB"
        );
        assert!(
            reviver.step(&laptop(494_674, 1), at(3)),
            "a new give-up at 3 s is asked of at once"
        );
        assert_eq!(
            asked(folder.as_path()),
            LEAST,
            "and sized afresh, not what was left of the last one's gibibyte"
        );
        assert_eq!(
            reviver.said,
            [
                "kswapd gave up reclaiming, 132 MiB short of its high marks, so the jobs slice \
                 gave back 264 MiB to bring it back.",
                "kswapd came back 1 s after giving up, 132 MiB short of its high marks: the jobs \
                 slice was asked once, for 264 MiB in all, last 1 s before.",
                "kswapd gave up reclaiming, 0 MiB short of its high marks, so the jobs slice \
                 gave back 64 MiB to bring it back.",
            ]
        );
    }

    #[test]
    fn an_ask_the_kernel_refuses_says_so() {
        // A folder where the file should be refuses the write, as the
        // kernel does a reclaim that fell short.
        let folder = folder("refused");
        fs::create_dir_all(folder.as_path().join("memory.reclaim")).unwrap();
        let mut reviver = reviver(folder.as_path());
        assert!(
            reviver.step(&laptop(494_674, 1), Instant::now()),
            "an ask that fell short was still made"
        );
        let [line] = reviver.said.as_slice() else {
            panic!("one line is said, not {:?}", reviver.said);
        };
        assert!(
            line.starts_with(
                "kswapd gave up reclaiming, 0 MiB short of its high marks, and the jobs slice \
                 gave back less than 64 MiB: "
            ),
            "the line says the ask fell short, not that it was met: {line}"
        );
    }

    #[test]
    fn nothing_is_asked_while_reclaim_goes_on() {
        let folder = folder("quiet");
        let mut reviver = reviver(folder.as_path());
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
        let mut reviver = reviver(folder.as_path());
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
        let mut reviver = reviver(folder.as_path());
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
        let mut reviver = reviver(folder.as_path());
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
