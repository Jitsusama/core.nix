//! The soft bar the group a model loads in is held to, which the
//! service's program sets (modules/call-transcripts/barred.nix), lifted
//! when a load outlasts what the bar was measured over.
//!
//! The bar is there for a load from the compiled model kept, which reads
//! the kept files through in some seven seconds and holds under a
//! gibibyte of its own. A load that compiles first, as after the
//! graphics driver or the model changes, was never measured under it,
//! and may need more memory of its own than the bar leaves, which the
//! kernel would then take to swap as fast as the load touched it. So a
//! load still going after `HELD_FOR` has its group's bar lifted, and the
//! journal says so: that load runs on as every load did before the bar,
//! and the line is the sign to measure one like it.
//!
//! A group with no bar, as when a summary is asked for by hand, is left
//! as it is and nothing is said.

use std::fs;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use crate::freed::GROUPS;

/// How long a load runs under its group's bar before the bar is lifted:
/// four times the 7.2 s the load measured under it took, so a load from
/// the compiled model kept ends well inside it, and a load that
/// compiles, which takes minutes, spends little of them held.
pub const HELD_FOR: Duration = Duration::from_secs(30);

/// What `load` gives, `lift` having run once, beside it, if `load` was
/// still going after `held_for`.
pub fn within<T>(held_for: Duration, lift: impl FnOnce() + Send, load: impl FnOnce() -> T) -> T {
    let (ended, waits) = mpsc::channel::<()>();
    thread::scope(|beside| {
        beside.spawn(move || {
            // Only the time running out lifts the bar: a load that ends,
            // or fails, lets go of its end first.
            if waits.recv_timeout(held_for) == Err(RecvTimeoutError::Timeout) {
                lift();
            }
        });
        let loaded = load();
        drop(ended);
        loaded
    })
}

/// Lifts the bar of the group this process runs in, saying in the
/// journal that it did, or why it couldn't.
pub fn lift_here() {
    let lifted = fs::read_to_string("/proc/self/cgroup")
        .map_err(|why| format!("reading /proc/self/cgroup: {why}"))
        .and_then(|cgroup| lift(Path::new(GROUPS), &cgroup));
    if let Some(line) = said(HELD_FOR, lifted) {
        eprintln!("call-transcripts: {line}");
    }
}

/// Lifts the bar of the group under `groups` that `cgroup` names, a
/// process's `/proc/PID/cgroup`, giving the bar it was held to in bytes,
/// or none where it was held to none.
fn lift(groups: &Path, cgroup: &str) -> Result<Option<u64>, String> {
    let group = cgroup
        .lines()
        .find_map(|line| line.strip_prefix("0::/"))
        .ok_or_else(|| format!("this runs in no group of the one tree ({})", cgroup.trim()))?;
    let high = groups.join(group).join("memory.high");
    let held =
        fs::read_to_string(&high).map_err(|why| format!("reading {}: {why}", high.display()))?;
    let held = held.trim();
    if held == "max" {
        return Ok(None);
    }
    let bar = held
        .parse()
        .map_err(|why| format!("reading {} ({held:?}): {why}", high.display()))?;
    fs::write(&high, "max").map_err(|why| format!("writing {}: {why}", high.display()))?;
    Ok(Some(bar))
}

/// The journal's line for a bar's lifting after `held_for`, or none
/// where there was no bar to lift.
fn said(held_for: Duration, lifted: Result<Option<u64>, String>) -> Option<String> {
    let taken = held_for.as_secs();
    match lifted {
        Ok(None) => None,
        Ok(Some(bar)) => Some(format!(
            "the summarizer's load has taken {taken} s, so its group's bar of {} MiB is lifted",
            bar >> 20
        )),
        Err(why) => Some(format!(
            "the summarizer's load has taken {taken} s, and its group's bar stays: {why}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Instant;

    use super::*;

    /// A process's `/proc/PID/cgroup` in a scope of its own, as the
    /// service's program runs the model's.
    const SCOPE: &str =
        "user.slice/user-1000.slice/user@1000.service/background.slice/run-r1.scope";

    /// A tree of groups holding `SCOPE` with `high` as its bar, and what
    /// a process in it reads as its `/proc/PID/cgroup`.
    fn held_to(high: &str) -> (tempfile::TempDir, String) {
        let groups = tempfile::tempdir().unwrap();
        fs::create_dir_all(groups.path().join(SCOPE)).unwrap();
        fs::write(groups.path().join(SCOPE).join("memory.high"), high).unwrap();
        (groups, format!("0::/{SCOPE}\n"))
    }

    fn bar_of(groups: &Path) -> String {
        fs::read_to_string(groups.join(SCOPE).join("memory.high")).unwrap()
    }

    #[test]
    fn a_load_that_ends_in_time_keeps_its_bar() {
        let lifts = AtomicU32::new(0);
        let began = Instant::now();
        let loaded = within(
            Duration::from_secs(600),
            || {
                lifts.fetch_add(1, Ordering::SeqCst);
            },
            || "loaded",
        );
        assert_eq!(loaded, "loaded");
        assert_eq!(lifts.load(Ordering::SeqCst), 0);
        assert!(
            began.elapsed() < Duration::from_secs(300),
            "the load's end waited out the time its bar is held for"
        );
    }

    #[test]
    fn a_load_still_going_has_its_bar_lifted_once() {
        let lifts = AtomicU32::new(0);
        let loaded = within(
            Duration::from_millis(10),
            || {
                lifts.fetch_add(1, Ordering::SeqCst);
            },
            || {
                let began = Instant::now();
                while lifts.load(Ordering::SeqCst) == 0 && began.elapsed() < Duration::from_secs(60)
                {
                    thread::sleep(Duration::from_millis(1));
                }
                // Long enough past the lift that a second would show.
                thread::sleep(Duration::from_millis(50));
                "loaded late"
            },
        );
        assert_eq!(loaded, "loaded late");
        assert_eq!(lifts.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_groups_bar_is_lifted_and_what_it_was_given() {
        let (groups, cgroup) = held_to("2147483648\n");
        assert_eq!(lift(groups.path(), &cgroup), Ok(Some(2 << 30)));
        assert_eq!(bar_of(groups.path()), "max");
    }

    #[test]
    fn a_group_held_to_no_bar_is_left_as_it_is() {
        let (groups, cgroup) = held_to("max\n");
        assert_eq!(lift(groups.path(), &cgroup), Ok(None));
        assert_eq!(bar_of(groups.path()), "max\n");
    }

    #[test]
    fn a_bar_that_cant_be_read_says_why() {
        let (groups, cgroup) = held_to("a lot\n");
        let unread = lift(groups.path(), &cgroup).unwrap_err();
        assert!(
            unread.contains("memory.high (\"a lot\")"),
            "it says {unread}"
        );
        assert_eq!(bar_of(groups.path()), "a lot\n");

        fs::remove_file(groups.path().join(SCOPE).join("memory.high")).unwrap();
        let gone = lift(groups.path(), &cgroup).unwrap_err();
        assert!(gone.starts_with("reading "), "it says {gone}");

        assert_eq!(
            lift(groups.path(), "1:memory:/user.slice\n"),
            Err("this runs in no group of the one tree (1:memory:/user.slice)".to_owned())
        );
    }

    #[test]
    fn a_lifted_bar_is_said_with_what_it_was_and_none_is_not() {
        let held_for = Duration::from_secs(30);
        assert_eq!(
            said(held_for, Ok(Some(2 << 30))).as_deref(),
            Some("the summarizer's load has taken 30 s, so its group's bar of 2048 MiB is lifted")
        );
        assert_eq!(said(held_for, Ok(None)), None);
        assert_eq!(
            said(held_for, Err("writing it: refused".to_owned())).as_deref(),
            Some(
                "the summarizer's load has taken 30 s, and its group's bar stays: writing it: \
                 refused"
            )
        );
    }
}
