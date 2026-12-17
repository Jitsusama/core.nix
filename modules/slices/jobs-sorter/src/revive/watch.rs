//! The reviver as the sorter runs it: made for the cgroup the sorter is
//! told and the running kernel's pages, and given a look every [`EVERY`]
//! on a thread of its own, before each of which it takes the lists the
//! kernel ranks pages by now (`src/lists.rs`). What a look does is in
//! `src/revive.rs`, and this is apart from it so that file stays one a
//! reader takes in whole.
//!
//! A give-up is also said into the machine's count of its pains
//! (`src/pain.rs`), as the kernel's and under one name whichever program
//! reads the flag, since the sorter only reads it: [`NAME`] and
//! [`WORDS`], which the count's keeper fixed. It is one event to the
//! reviver, the look at which no give-up stood and one now does, which
//! is the look whose line begins «kswapd gave up reclaiming,» or «kswapd
//! gave up reclaiming again»; a line that says it «stayed so» is a later
//! ask of the same give-up and is no second one.
//!
//! It is said late, not at that look: saying it starts a node, which
//! wants pages of its own at the second the machine has fewest. So it
//! is said at the look where the give-up is over, or [`LATE`] after its
//! first look where it still stands, whichever comes first: the count
//! wants the event, not its second. And a give-up that begins within
//! [`APART`] of the last one said is left unsaid, whole: one come
//! straight back is the same trouble, and on 10 December give-ups came
//! 9 to 29 times an hour, where the count keeps thirty lines an hour of
//! all the machine's programs together.

use super::{EVERY, Reviver, page};
use crate::lists::{Followed, Lists};
use crate::pain::Pain;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

/// The name the kernel's give-up is counted under.
const NAME: &str = "kernel-reclaim";

/// What the count tells a session of it, its first six words being all
/// the count keeps.
const WORDS: &str = "The kernel's reclaim gave up";

/// How long after its first look a give-up that still stands is said.
pub(super) const LATE: Duration = Duration::from_mins(1);

/// The least time between two sayings: a give-up that begins sooner
/// after the last was said is left unsaid.
pub(super) const APART: Duration = Duration::from_mins(1);

/// Which give-ups are said into the count, and when.
#[derive(Default)]
pub(super) struct Telling {
    /// The first look of a give-up still to be said.
    owed: Option<Instant>,
    /// When the last one was said.
    said: Option<Instant>,
}

impl Telling {
    /// What a look at `now` makes of it, given whether a give-up `began`
    /// at that look and whether one `stands` after it: whether a give-up
    /// is to be said now.
    fn due(&mut self, began: bool, stands: bool, now: Instant) -> bool {
        let apart = self
            .said
            .is_none_or(|said| now.duration_since(said) >= APART);
        if began && apart {
            self.owed = Some(now);
        }
        let due = self
            .owed
            .is_some_and(|since| !stands || now.duration_since(since) >= LATE);
        if due {
            self.owed = None;
            self.said = Some(now);
        }
        due
    }
}

/// The reviver the sorter runs for the cgroup at `jobs`: one that asks
/// the groups beside it for idle cache, but those named `never`, on
/// the running kernel's pages.
pub fn watching(jobs: &Path, never: &[String]) -> Reviver {
    Reviver::new(jobs, page()).wide().never(never)
}

/// One look of [`watch`] at `now`: `reviver`, which last counted idle
/// cache by `counted`, counts it by the lists `ranked` reads now, and
/// then takes its turn at the text at `zoneinfo` ([`looked`]), which
/// says whether a give-up is to be said into the count at this look. A
/// turn of the kernel's ranking no other asker has said is written to
/// `journal` before the turn's own lines.
fn look(
    reviver: Reviver,
    counted: &mut Lists,
    ranked: &Followed,
    telling: &mut Telling,
    zoneinfo: &Path,
    now: Instant,
    journal: &mut impl Write,
) -> (Reviver, bool) {
    let (turned, said) = ranked.turned(counted);
    if let Some(line) = said {
        // A journal that takes no line stops no ask.
        let _ = writeln!(journal, "{line}");
    }
    let mut reviver = match turned {
        Some(lists) => reviver.counting(lists),
        None => reviver,
    };
    let due = looked(&mut reviver, telling, zoneinfo, now, journal);
    (reviver, due)
}

/// The turn `reviver` takes at `now` ([`Reviver::turn`]), which says
/// whether a give-up is to be said into the count at it, as `telling`
/// has it.
pub(super) fn looked(
    reviver: &mut Reviver,
    telling: &mut Telling,
    zoneinfo: &Path,
    now: Instant,
    journal: &mut impl Write,
) -> bool {
    let stood = reviver.gave_up.is_some();
    reviver.turn(zoneinfo, now, journal);
    let stands = reviver.gave_up.is_some();
    telling.due(!stood && stands, stands, now)
}

/// The command `pain` says the kernel's give-up by, where it has one.
pub(super) fn said_by(pain: &Pain) -> Option<Command> {
    pain.command(NAME, WORDS)
}

/// Has `reviver`, which counts idle cache by `lists`, revive kswapd for
/// as long as the program runs, on a thread of its own, since an ask
/// can take a second, counting by what `ranked` reads at each look, and
/// says each give-up that is to be said through `pain`.
pub fn watch(mut reviver: Reviver, lists: Lists, ranked: Followed, pain: Pain) {
    thread::spawn(move || {
        let mut counted = lists;
        let mut telling = Telling::default();
        loop {
            let due;
            (reviver, due) = look(
                reviver,
                &mut counted,
                &ranked,
                &mut telling,
                Path::new("/proc/zoneinfo"),
                Instant::now(),
                &mut std::io::stderr(),
            );
            if let Some(command) = due.then(|| said_by(&pain)).flatten() {
                // The thread that says it is forgotten: no look waits on it.
                drop(pain.run(command));
            }
            thread::sleep(EVERY);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;
    use std::fs;

    /// A node that gave up, 99 pages short of its high watermark, so
    /// the ask is the least, 64 MiB.
    const GAVE_UP: &str = "Node 0, zone Normal\n  pages free 1\n        high 100\n  \
                           node_unreclaimable: 1\n";

    /// The same node balanced again.
    const BALANCED: &str = "Node 0, zone Normal\n  pages free 100\n        high 100\n  \
                            node_unreclaimable: 0\n";

    /// 200 MiB of cache read twice, none of it on the inactive list.
    const READ_TWICE: &str = "file 209715200\nfile_mapped 0\nfile_dirty 0\nfile_writeback 0\n\
                              inactive_file 0\nactive_file 209715200\n";

    #[test]
    fn a_look_counts_idle_cache_by_the_lists_the_kernel_ranks_by_then() {
        for (name, reads, asked, said) in [
            ("as-it-was", "0x0007\n", "67108864", false),
            ("turned", "0x0000\n", "67108864 swappiness=0", true),
        ] {
            let own = own_dir(&format!("revive-look-{name}"));
            let jobs = own.0.join("jobs.slice");
            fs::create_dir(&jobs).unwrap();
            fs::write(jobs.join("memory.stat"), READ_TWICE).unwrap();
            let zoneinfo = own.0.join("zoneinfo");
            fs::write(&zoneinfo, GAVE_UP).unwrap();
            let switch = own.0.join("enabled");
            fs::write(&switch, reads).unwrap();
            // Started under the generations, as the sorter read at its start.
            let reviver = watching(&jobs, &[]).counting(Lists::Generations);
            let ranked = Followed::from(&switch, Lists::Generations);
            let mut counted = Lists::Generations;
            let mut journal = Vec::new();
            let (_reviver, _due) = look(
                reviver,
                &mut counted,
                &ranked,
                &mut Telling::default(),
                &zoneinfo,
                Instant::now(),
                &mut journal,
            );
            let journal = String::from_utf8_lossy(&journal);
            assert_eq!(
                fs::read_to_string(jobs.join("memory.reclaim"))
                    .ok()
                    .as_deref(),
                Some(asked),
                "a look with the switch reading {reads:?} asked as if the kernel ranked by \
                 other lists: {journal}"
            );
            assert_eq!(
                journal.starts_with("The kernel's ranking of pages turned under the sorter. "),
                said,
                "a look with the switch reading {reads:?} said this first: {journal}"
            );
        }
    }

    #[test]
    fn a_look_that_counts_by_the_lists_ranked_by_then_says_when_a_give_up_is_due() {
        let own = own_dir("revive-look-due");
        let jobs = own.0.join("jobs.slice");
        fs::create_dir(&jobs).unwrap();
        fs::write(jobs.join("memory.stat"), READ_TWICE).unwrap();
        let zoneinfo = own.0.join("zoneinfo");
        let switch = own.0.join("enabled");
        fs::write(&switch, "0x0000\n").unwrap();
        let mut reviver = watching(&jobs, &[]).counting(Lists::Generations);
        let ranked = Followed::from(&switch, Lists::Generations);
        let mut counted = Lists::Generations;
        let mut telling = Telling::default();
        let began = Instant::now();
        for (seconds, zones, said) in [(0, GAVE_UP, false), (1, BALANCED, true)] {
            fs::write(&zoneinfo, zones).unwrap();
            let due;
            (reviver, due) = look(
                reviver,
                &mut counted,
                &ranked,
                &mut telling,
                &zoneinfo,
                began + Duration::from_secs(seconds),
                &mut Vec::new(),
            );
            assert_eq!(
                due, said,
                "a give-up is said at the look it is over at, a turn of the ranking or none: \
                 the look {seconds} s in"
            );
        }
        assert_eq!(
            fs::read_to_string(jobs.join("memory.reclaim"))
                .ok()
                .as_deref(),
            Some("67108864 swappiness=0"),
            "the look whose give-up is to be said asked by the lists the kernel ranks by"
        );
    }
}
