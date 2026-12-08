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
//! their end, so nothing builds on behind the answer, and the build
//! fails as the first part that failed, in the order the checks were
//! named: what a refusal says is then the same from one ask to the
//! next.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

/// How many checks one nix is given. A nix reads the flake before its
/// first check, which each part pays again, so a part of a few checks
/// would spend most of its time there; and a part of a hundred holds
/// its thread on the slowest of them while others stand idle.
pub const EACH: usize = 24;

/// How many nix run at once at the most, on a machine of 32 cores or
/// more: eight, as changed-checks evaluates on a builder. Eight held
/// 16.8 GB together at their most over the 389 checks above.
const MOST: usize = 8;

/// How many of a machine's cores there are to each nix run at once:
/// an evaluation keeps one busy, and the builds that follow it want
/// the rest.
const CORES_TO_EACH: usize = 4;

/// How many nix run at once here.
pub fn at_once() -> usize {
    at_once_on(std::thread::available_parallelism().map_or(1, std::num::NonZero::get))
}

/// How many nix run at once on a machine of `cores` cores: two at the
/// least, as two halve a wide change's wait on any machine.
fn at_once_on(cores: usize) -> usize {
    (cores / CORES_TO_EACH).clamp(2, MOST)
}

/// Build `checks` by `build`, a part at a time to each of `at_once`
/// threads, or of as many as there are parts: what the first part that
/// failed, in the checks' order, came to. A build of one part is made
/// here, by the thread that asked.
pub fn each<E: Send>(
    checks: &[&str],
    at_once: usize,
    build: &(dyn Fn(&[&str]) -> Result<(), E> + Sync),
) -> Result<(), E> {
    let parts: Vec<&[&str]> = checks.chunks(EACH).collect();
    if parts.len() < 2 {
        return build(checks);
    }
    let (next, failed) = (AtomicUsize::new(0), AtomicBool::new(false));
    let came: Mutex<Vec<(usize, E)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..parts.len().min(at_once.max(1)) {
            scope.spawn(|| {
                while !failed.load(Ordering::Relaxed) {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(part) = parts.get(at) else {
                        break;
                    };
                    if let Err(error) = build(part) {
                        failed.store(true, Ordering::Relaxed);
                        came.lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .push((at, error));
                    }
                }
            });
        }
    });
    let mut came = came.into_inner().unwrap_or_else(PoisonError::into_inner);
    came.sort_by_key(|(at, _)| *at);
    came.into_iter()
        .next()
        .map_or(Ok(()), |(_, error)| Err(error))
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

    /// What `each` came to over `count` checks, each part answered by
    /// `build`, which is told which part it is, and the parts built,
    /// in the checks' order.
    fn built(
        count: usize,
        build: &(dyn Fn(usize) -> Result<(), String> + Sync),
    ) -> (Result<(), String>, Vec<Vec<String>>) {
        let checks = named(count);
        let checks: Vec<&str> = checks.iter().map(String::as_str).collect();
        let parts = Mutex::new(Vec::new());
        let came = each(&checks, AT_ONCE, &|part| {
            let named: Vec<String> = part.iter().map(|check| (*check).to_owned()).collect();
            parts.lock().unwrap().push((place(part), named));
            build(place(part))
        });
        let mut parts = parts.into_inner().unwrap();
        parts.sort();
        (came, parts.into_iter().map(|(_, named)| named).collect())
    }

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
            .map(at_once_on)
            .collect();
        assert_eq!(
            on,
            [2, 2, 2, 3, 4, 7, 8, 8],
            "how many nix run at once isn't a machine's cores by four, held to two and eight"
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
            (Ok(()), vec![named(EACH)], vec![asked]),
            "a build of as many checks as one nix is given was cut in parts, or handed \
             to another thread"
        );
        let (came, parts) = built(EACH + 1, &|_| Ok(()));
        let sizes: Vec<usize> = parts.iter().map(Vec::len).collect();
        assert_eq!(
            (came, sizes),
            (Ok(()), vec![EACH, 1]),
            "a build of one check more than a nix is given wasn't cut in two"
        );
    }

    #[test]
    fn every_check_is_built_once_in_parts_of_as_many_as_a_nix_is_given() {
        let count = EACH * 3 + 1;
        let (came, parts) = built(count, &|_| Ok(()));
        let sizes: Vec<usize> = parts.iter().map(Vec::len).collect();
        assert_eq!(
            (came, sizes, parts.concat()),
            (Ok(()), vec![EACH, EACH, EACH, 1], named(count)),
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
            (Ok(()), AT_ONCE + 2, AT_ONCE),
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
    fn a_build_fails_as_its_first_part_that_failed_and_begins_no_part_after() {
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
            (Err("part 1".to_owned()), true),
            "a build with two parts failed didn't fail as the first of them in the \
             checks' order, or began a part after one had failed: {} begun",
            parts.len()
        );
    }
}
