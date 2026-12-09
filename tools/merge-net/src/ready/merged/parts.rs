//! A wide change's checks are built by several nix at once.
//!
//! `ready` gave one nix every check it builds at what a head lands as,
//! and nix evaluates them one after another. A change nearly every
//! crate reads names hundreds: on 8 December one nix took 21 min 21 s
//! to evaluate 389 checks' derivations, building none, on a machine
//! whose load ran from 31 to 46. Main merged twenty times in ninety
//! minutes that night, so it moved under each weighing of a change to
//! the terminal kit, each of ten to eighteen minutes, and the change
//! lost three hours to weighings that ended in no answer.
//!
//! So the checks are cut in parts of `EACH`, a nix to each, as many at
//! once as `at_once` says, each thread taking the next part as its
//! own ends. What a check costs to evaluate is uneven: the same 389
//! cut in eight, a nix to each at once, took 6 min 55 s, the quickest
//! eighth 2 min 16 s and the slowest alone for its last two minutes.
//! In parts of 24, eight nix at once, they took 4 min 13 s, one part
//! 253 s of it, against the 21 min 21 s of one nix, the machine's load
//! from 24 to 45.
//!
//! A derivation two parts share is built once, as nix holds its lock.
//! Where a part fails, no further part begins, those under way run to
//! their end, so nothing builds on behind the answer, and every part
//! that failed is given back in the order the checks were named, for
//! `merged.rs` to choose what the build fails as. The build has one
//! limit however many nix build it, which is `merged.rs`'s too.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

/// How many checks one nix is given. A nix reads the flake before its
/// first check, which each part pays again, so a part of a few checks
/// would spend most of its time there; and a part of a hundred holds
/// its thread on the slowest of them while others stand idle.
pub const EACH: usize = 24;

/// How many nix run at once at the most, on a machine of 32 cores or
/// more: eight, as changed-checks evaluates on a builder.
const MOST: usize = 8;

/// How many of a machine's cores there are to each nix run at once:
/// an evaluation keeps one busy, and the builds that follow it want
/// the rest.
const CORES_TO_EACH: usize = 4;

/// How many bytes of free memory there are to each nix run at once:
/// 4 GB. Eight held 16.8 GB together at their most over the 389
/// checks above when cut in eight, and 14.6 GB in parts of 24, so
/// about 2 GB each, and what they build wants as much again. On 7
/// December a changed-checks run that went eight at once beside two
/// gates took a room to its memory limit.
const MEMORY_TO_EACH: u64 = 4 << 30;

/// How many parts `checks` checks are cut in.
pub fn count(checks: usize) -> usize {
    checks.div_ceil(EACH)
}

/// What is said as a part of a build passes: `done` of `of` have,
/// `spent` seconds into the build. On 8 December a build of 168
/// checks said nothing for 25 minutes and more, and its asker
/// couldn't tell a build under way from a nix that hung.
pub fn passed(done: usize, of: usize, spent: u64) -> String {
    format!("{done} of their {of} parts have passed, {spent} seconds in")
}

/// How many nix run at once here, and how many this machine's cores
/// alone would allow.
pub fn at_once() -> (usize, usize) {
    at_once_with(MEMORY_TO_EACH)
}

/// As [`at_once`], of nix that each want `each` bytes of free memory.
pub fn at_once_with(each: u64) -> (usize, usize) {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let by_cores = at_once_on(cores, None, each);
    (at_once_on(cores, available(), each), by_cores)
}

/// What each of `nixes` nix run at once is told of builds at once and
/// of cores to a build, on a machine whose nix is set to `jobs` builds
/// of `cores` cores each: its share, so that together they build no
/// more at once than one nix would. Each nix is a caller of its own
/// to nix's daemon, which gives each the machine's whole setting: on
/// a machine set to 32 builds of 16 cores, eight nix would be allowed
/// 256 builds.
pub fn share(jobs: u64, cores: u64, nixes: u64) -> (u64, u64) {
    let nixes = nixes.max(1);
    let each = (jobs / nixes).max(1);
    let threads = jobs.saturating_mul(cores);
    (each, (threads / nixes.saturating_mul(each)).max(1))
}

/// How many nix run at once on a machine of `cores` cores with
/// `available` bytes of memory free, where it says: two at the least
/// by its cores, as two halve a wide change's wait on any machine, and
/// no more than its free memory has room for at `each` bytes to a
/// nix, though one at the least.
fn at_once_on(cores: usize, available: Option<u64>, each: u64) -> usize {
    let by_cores = (cores / CORES_TO_EACH).clamp(2, MOST);
    let Some(available) = available else {
        return by_cores;
    };
    let by_memory = usize::try_from(available / each.max(1)).unwrap_or(usize::MAX);
    by_cores.min(by_memory).max(1)
}

/// The bytes of memory free for new work here, as Linux says them:
/// the lesser of what the machine has available and what the groups
/// this process runs in have left. Another `ready` weighing beside
/// this one is seen only by what it holds already.
fn available() -> Option<u64> {
    // A machine with no such file, as a Mac, says nothing of its
    // memory: the count goes by its cores.
    let said = std::fs::read_to_string("/proc/meminfo").ok();
    let machine = said.and_then(|said| available_in(&said));
    match (machine, left_in_groups()) {
        (Some(machine), Some(groups)) => Some(machine.min(groups)),
        (machine, groups) => machine.or(groups),
    }
}

/// The bytes of memory the control group this process runs in, and
/// each group above it, has left under the bound put on it: none
/// where none is bounded. A session's own unit is slowed past 12 GB
/// by default and a room bounds all its seats together, neither of
/// which the machine's free memory shows: eight nix held 15 GB.
fn left_in_groups() -> Option<u64> {
    // A machine with no such file has no groups to read.
    let own = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let own = own.lines().find_map(|line| line.strip_prefix("0::"))?;
    let top = std::path::Path::new("/sys/fs/cgroup");
    let mut group = top.join(own.trim_start_matches('/'));
    let mut groups = Vec::new();
    while group.starts_with(top) {
        let said = |file: &str| {
            // A group without the file, as the topmost, or one that
            // says `max`, isn't bounded by it.
            let said = std::fs::read_to_string(group.join(file)).ok()?;
            said.trim().parse::<u64>().ok()
        };
        groups.push(Group {
            high: said("memory.high"),
            max: said("memory.max"),
            holds: said("memory.current"),
        });
        if !group.pop() {
            break;
        }
    }
    left_in(&groups)
}

/// What a control group says of its memory, where it says it.
struct Group {
    /// The bytes past which it is slowed.
    high: Option<u64>,
    /// The bytes past which what runs in it is killed.
    max: Option<u64>,
    /// The bytes it holds.
    holds: Option<u64>,
}

/// The least any of `groups` has left under the lower of its bounds.
fn left_in(groups: &[Group]) -> Option<u64> {
    let left = |group: &Group| {
        let bound = match (group.high, group.max) {
            (Some(high), Some(max)) => high.min(max),
            (high, max) => high.or(max)?,
        };
        Some(bound.saturating_sub(group.holds?))
    };
    groups.iter().filter_map(left).min()
}

/// The bytes `meminfo`, the text of Linux's `/proc/meminfo`, says are
/// available: none where it doesn't say.
fn available_in(meminfo: &str) -> Option<u64> {
    let said = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemAvailable:"))?;
    let kilobytes: u64 = said.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kilobytes.saturating_mul(1024))
}

/// Build `checks` by `build`, a part at a time to each of `at_once`
/// threads, or of as many as there are parts: what each part that
/// failed came to, in the checks' order, and nothing where every part
/// was built. A build of one part is made here, by the thread that
/// asked, as is whatever no thread took: where the machine starts
/// none, or `at_once` is nought, every part is still built. Where
/// there is more than one part, `passed` is told as each passes: how
/// many have, and of how many.
#[must_use]
pub fn each<E: Send>(
    checks: &[&str],
    at_once: usize,
    build: &(dyn Fn(&[&str]) -> Result<(), E> + Sync),
    passed: &(dyn Fn(usize, usize) + Sync),
) -> Vec<E> {
    let parts: Vec<&[&str]> = checks.chunks(EACH).collect();
    let (next, failed) = (AtomicUsize::new(0), AtomicBool::new(false));
    let done = AtomicUsize::new(0);
    let came: Mutex<Vec<(usize, E)>> = Mutex::new(Vec::new());
    // Builds the next part no thread has taken, until none is left or
    // one failed.
    let work = || {
        while !failed.load(Ordering::Relaxed) {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(part) = parts.get(at) else {
                break;
            };
            match build(part) {
                Ok(()) if parts.len() > 1 => {
                    passed(done.fetch_add(1, Ordering::Relaxed) + 1, parts.len());
                }
                Ok(()) => {}
                Err(error) => {
                    failed.store(true, Ordering::Relaxed);
                    came.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push((at, error));
                }
            }
        }
    };
    if parts.len() > 1 {
        std::thread::scope(|scope| {
            for _ in 0..parts.len().min(at_once) {
                // A thread the machine won't start builds nothing:
                // those begun build the parts, or the one that asked.
                let begun = std::thread::Builder::new().spawn_scoped(scope, work);
                if begun.is_err() {
                    break;
                }
            }
        });
    }
    work();
    let mut came = came.into_inner().unwrap_or_else(PoisonError::into_inner);
    came.sort_by_key(|(at, _)| *at);
    came.into_iter().map(|(_, error)| error).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::sync::Arc;
    use std::time::Duration;

    /// How many nix the cases run at once.
    const AT_ONCE: usize = 6;

    /// As many checks as `count`, named by their place.
    fn named(count: usize) -> Vec<String> {
        (0..count).map(|n| format!("check-{n}")).collect()
    }

    /// Which part of a build `part` is, by its first check's place.
    fn place(part: &[&str]) -> usize {
        let first: usize = part[0].trim_start_matches("check-").parse().unwrap();
        first / EACH
    }

    /// What failed where `each` built `count` checks, each part
    /// answered by `build`, which is told which part it is, and the
    /// parts built, in the checks' order.
    fn built(
        count: usize,
        build: &(dyn Fn(usize) -> Result<(), String> + Sync),
    ) -> (Vec<String>, Vec<Vec<String>>) {
        built_by(count, AT_ONCE, build)
    }

    /// As [`built`], by `at_once` threads.
    fn built_by(
        count: usize,
        at_once: usize,
        build: &(dyn Fn(usize) -> Result<(), String> + Sync),
    ) -> (Vec<String>, Vec<Vec<String>>) {
        let checks = named(count);
        let checks: Vec<&str> = checks.iter().map(String::as_str).collect();
        let parts = Mutex::new(Vec::new());
        let build = |part: &[&str]| {
            let named: Vec<String> = part.iter().map(|check| (*check).to_owned()).collect();
            parts.lock().unwrap().push((place(part), named));
            build(place(part))
        };
        let failed = each(&checks, at_once, &build, &|_, _| {});
        let mut parts = parts.into_inner().unwrap();
        parts.sort();
        (failed, parts.into_iter().map(|(_, named)| named).collect())
    }

    /// No part failed.
    const NONE: Vec<String> = Vec::new();

    /// Whether `came` within ten seconds, asked every five
    /// milliseconds; once it didn't, for `gave_up`, no later wait is
    /// made, so a case that fails does so in one such wait.
    fn soon(gave_up: &AtomicBool, came: &dyn Fn() -> bool) -> bool {
        for _ in 0..2000 {
            if came() || gave_up.load(Ordering::Relaxed) {
                return came();
            }
            // Polls: what a part waits for here has no event to wait on.
            std::thread::sleep(Duration::from_millis(5));
        }
        gave_up.store(true, Ordering::Relaxed);
        came()
    }

    #[test]
    fn a_machine_runs_a_nix_to_every_four_cores_two_at_the_least_and_eight_at_the_most() {
        let on: Vec<usize> = [1, 8, 11, 12, 16, 31, 32, 96]
            .into_iter()
            .map(|cores| at_once_on(cores, None, MEMORY_TO_EACH))
            .collect();
        assert_eq!(
            on,
            [2, 2, 2, 3, 4, 7, 8, 8],
            "how many nix run at once isn't a machine's cores by four, held to two and eight"
        );
    }

    #[test]
    fn no_more_nix_run_at_once_than_free_memory_has_room_for() {
        let gb = |count: u64| Some(count << 30);
        let on = |cores, available| at_once_on(cores, available, MEMORY_TO_EACH);
        let on = [
            on(96, gb(64)),
            on(96, gb(32)),
            on(96, Some((32 << 30) - 1)),
            on(96, gb(12)),
            on(96, gb(3)),
            on(8, gb(3)),
            on(8, gb(64)),
        ];
        assert_eq!(
            on,
            [8, 8, 7, 3, 1, 1, 2],
            "how many nix run at once isn't held to one for each 4 GB free, and one at \
             the least"
        );
        assert_eq!(
            [
                at_once_on(96, gb(64), 9 << 30),
                at_once_on(96, gb(64), 1 << 30),
                at_once_on(96, gb(64), 0)
            ],
            [7, 8, 8],
            "how many nix run at once isn't held by the memory each is said to want"
        );
        let said = [
            available_in("MemTotal:  415000000 kB\nMemAvailable:   12345678 kB\nCached: 1 kB\n"),
            available_in("MemTotal:  415000000 kB\nMemFree: 12 kB\n"),
            available_in("MemAvailable: lots kB\n"),
            available_in("MemAvailable: 12\n"),
        ];
        assert_eq!(
            said,
            [Some(12_345_678 * 1024), None, None, None],
            "the memory Linux says is available isn't read in bytes, or words that say \
             none were read as some"
        );
    }

    #[test]
    fn a_group_this_runs_in_leaves_no_more_than_is_under_its_bound() {
        let gb = |count: u64| Some(count << 30);
        let group = |high, max, holds| Group { high, max, holds };
        let left = [
            // A session slowed past 12 GB that holds 5.
            left_in(&[group(gb(12), None, gb(5))]),
            // The least of a session's and its room's.
            left_in(&[
                group(gb(12), gb(16), gb(4)),
                group(gb(134), gb(146), gb(130)),
            ]),
            left_in(&[group(gb(16), gb(12), gb(4))]),
            left_in(&[group(None, gb(12), gb(13))]),
            // Unbounded, or not saying what it holds.
            left_in(&[group(None, None, gb(5)), group(gb(12), None, None)]),
            left_in(&[]),
        ];
        assert_eq!(
            left,
            [gb(7), gb(4), gb(8), Some(0), None, None],
            "what a group has left isn't the lower of its bounds less what it holds, \
             the least of the groups', or none where none is bounded"
        );
    }

    #[test]
    fn each_nix_at_once_has_its_share_of_the_builds_one_nix_would_make() {
        let shares = [
            share(32, 16, 8),
            share(2, 8, 8),
            share(2, 8, 3),
            share(1, 1, 8),
            share(32, 16, 1),
            share(5, 8, 2),
            share(2, 8, 0),
        ];
        assert_eq!(
            shares,
            [(4, 16), (1, 2), (1, 5), (1, 1), (32, 16), (2, 10), (2, 8)],
            "the nix run at once aren't each told its share of the machine's builds at \
             once, and of cores where builds are fewer than nix, one of each at the least"
        );
    }

    #[test]
    fn a_build_of_as_many_checks_as_one_nix_takes_is_built_by_who_asked() {
        let asked = std::thread::current().id();
        let by = Mutex::new(Vec::new());
        let (came, parts) = built(EACH, &|_| {
            by.lock().unwrap().push(std::thread::current().id());
            Ok(())
        });
        assert_eq!(
            (came, parts, by.into_inner().unwrap()),
            (NONE, vec![named(EACH)], vec![asked]),
            "a build of as many checks as one nix is given was cut in parts, or handed \
             to another thread"
        );
        let (came, parts) = built(EACH + 1, &|_| Ok(()));
        let sizes: Vec<usize> = parts.iter().map(Vec::len).collect();
        assert_eq!(
            (came, sizes),
            (NONE, vec![EACH, 1]),
            "a build of one check more than a nix is given wasn't cut in two"
        );
    }

    #[test]
    fn a_build_given_no_thread_is_built_whole_by_who_asked() {
        // Nothing asks for none, and a machine may start none: a
        // build that built nothing would read as one that passed.
        let asked = std::thread::current().id();
        let by = Mutex::new(Vec::new());
        let count = EACH * 2 + 1;
        let (came, parts) = built_by(count, 0, &|_| {
            by.lock().unwrap().push(std::thread::current().id());
            Ok(())
        });
        assert_eq!(
            (came, parts.concat(), by.into_inner().unwrap()),
            (NONE, named(count), vec![asked; 3]),
            "a build given no thread left a part unbuilt, or built one elsewhere"
        );
    }

    /// What `each` told of the parts that passed, in order, where it
    /// built `count` checks and each part ended as `ends`.
    fn told(count: usize, ends: &Result<(), String>) -> Vec<(usize, usize)> {
        let checks = named(count);
        let checks: Vec<&str> = checks.iter().map(String::as_str).collect();
        let said = Mutex::new(Vec::new());
        let _ = each(&checks, AT_ONCE, &|_| ends.clone(), &|done, of| {
            said.lock().unwrap().push((done, of));
        });
        let mut said = said.into_inner().unwrap();
        said.sort_unstable();
        said
    }

    #[test]
    fn each_part_that_passes_is_told_with_how_many_have_of_how_many() {
        assert_eq!(
            (
                told(EACH * 3 + 1, &Ok(())),
                told(EACH * 3 + 1, &Err("no".to_owned())),
                told(EACH, &Ok(())),
                passed(3, 7, 412)
            ),
            (
                vec![(1, 4), (2, 4), (3, 4), (4, 4)],
                Vec::new(),
                Vec::new(),
                "3 of their 7 parts have passed, 412 seconds in".to_owned()
            ),
            "a part that passed wasn't told once with its count, a part that failed or a \
             build of one part was, or the line doesn't say how far the build is"
        );
    }

    #[test]
    fn every_check_is_built_once_in_parts_of_as_many_as_a_nix_is_given() {
        let count = EACH * 3 + 1;
        let (came, parts) = built(count, &|_| Ok(()));
        let sizes: Vec<usize> = parts.iter().map(Vec::len).collect();
        assert_eq!(
            (came, sizes, parts.concat()),
            (NONE, vec![EACH, EACH, EACH, 1], named(count)),
            "a build's parts aren't of as many checks as a nix is given and the rest, \
             or a check was built twice or never"
        );
    }

    #[test]
    fn as_many_parts_are_built_at_once_as_asked_and_no_more() {
        let (under_way, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let gave_up = AtomicBool::new(false);
        let (came, parts) = built(EACH * (AT_ONCE + 2), &|_| {
            let now = under_way.fetch_add(1, Ordering::Relaxed) + 1;
            most.fetch_max(now, Ordering::Relaxed);
            soon(&gave_up, &|| most.load(Ordering::Relaxed) >= AT_ONCE);
            // One part more would begin as these did, within moments:
            // it is looked for a twentieth of a second, which load can
            // only make too short to see it, never long enough to
            // fail the case.
            std::thread::sleep(Duration::from_millis(50));
            under_way.fetch_sub(1, Ordering::Relaxed);
            Ok(())
        });
        assert_eq!(
            (came, parts.len(), most.into_inner()),
            (NONE, AT_ONCE + 2, AT_ONCE),
            "a build's parts weren't all built, or not as many at once as asked"
        );
    }

    thread_local! {
        /// What says that this thread has ended, where a case set one.
        static LEAVING: RefCell<Option<Leaves>> = const { RefCell::new(None) };
    }

    /// Says that the thread holding it has ended.
    struct Leaves(Arc<AtomicBool>);

    impl Drop for Leaves {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    #[test]
    fn a_build_says_each_part_that_failed_in_the_checks_order_and_begins_none_after() {
        // The fourth part fails at once, and every other waits for the
        // thread that built it to end, so for the failure to be kept.
        // The second fails then: later in time, earlier in the checks.
        let gone = Arc::new(AtomicBool::new(false));
        let gave_up = AtomicBool::new(false);
        let (came, parts) = built(EACH * AT_ONCE * 3, &|part| {
            if part == 3 {
                LEAVING.set(Some(Leaves(Arc::clone(&gone))));
                return Err("part 3".to_owned());
            }
            soon(&gave_up, &|| gone.load(Ordering::Relaxed));
            if part == 1 {
                return Err("part 1".to_owned());
            }
            Ok(())
        });
        // A thread that starts after the failure was kept takes none,
        // so fewer than go at once may have begun.
        assert_eq!(
            (came, parts.len() <= AT_ONCE),
            (vec!["part 1".to_owned(), "part 3".to_owned()], true),
            "a build with two parts failed didn't say both in the checks' order, or \
             began a part after one had failed: {} begun",
            parts.len()
        );
    }
}
