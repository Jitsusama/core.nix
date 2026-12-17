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
//! Only a bar the service's program says is the summarizer's is lifted,
//! by `BARRED` in what it runs: a summary asked for by hand runs in
//! whatever group its shell does, whose bar is somebody else's.
//!
//! The bar is lifted in the kernel's own file, one write that needs
//! nothing loaded while the group stands at its bar, where asking the
//! manager that set it would run a program there. The manager still
//! holds the bar as set and puts it back when it's reloaded, as at a
//! switch, so the bar is looked at again each `HELD_FOR` while the load
//! goes on, and lifted again where it's back.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use crate::freed::GROUPS;

/// How long a load runs under its group's bar before the bar is lifted:
/// four times the 7.2 s the load measured under it took, so a load from
/// the compiled model kept ends well inside it, and a load that
/// compiles, which takes minutes, spends little of them held.
pub const HELD_FOR: Duration = Duration::from_secs(30);

/// What the service's program sets in the model's process to say the
/// group it runs in is the summarizer's own, its bar the one to lift.
const BARRED: &str = "SUMMARIZER_BARRED";

/// What `load` gives, `lift` having run beside it each `every` that
/// `load` was still going, with how long it had been, until `lift` said
/// there's no more to look for.
pub fn within<T>(
    every: Duration,
    lift: impl Fn(Duration) -> bool + Send,
    load: impl FnOnce() -> T,
) -> T {
    let (ended, waits) = mpsc::channel::<()>();
    thread::scope(|beside| {
        beside.spawn(move || {
            let began = Instant::now();
            // Only the time running out lifts the bar: a load that ends,
            // or fails, lets go of its end first.
            while waits.recv_timeout(every) == Err(RecvTimeoutError::Timeout) {
                if !lift(began.elapsed()) {
                    break;
                }
            }
        });
        let loaded = load();
        drop(ended);
        loaded
    })
}

/// Lifts the bar of the group this process runs in, where the service's
/// program said it's the summarizer's, after a load has `taken` so
/// long, saying in the journal that it did, or why it couldn't. Says
/// whether the bar is worth another look: not where it's nobody's to
/// lift, or couldn't be.
pub fn lift_here(taken: Duration) -> bool {
    let own = std::env::var_os(BARRED).is_some();
    let cgroup = fs::read_to_string("/proc/self/cgroup")
        .map_err(|why| format!("reading /proc/self/cgroup: {why}"));
    let Some(lifted) = lift_own(own, Path::new(GROUPS), cgroup) else {
        return false;
    };
    if let Some(line) = said(taken, &lifted) {
        eprintln!("call-transcripts: {line}");
    }
    lifted.is_ok()
}

/// What `lift` gives of the group a process runs in whose
/// `/proc/PID/cgroup` is `cgroup`, or why that wasn't read, where the
/// bar is its `own`; nothing where it isn't, the bar left as it is.
fn lift_own(
    own: bool,
    groups: &Path,
    cgroup: Result<String, String>,
) -> Option<Result<Option<u64>, String>> {
    own.then(|| cgroup.and_then(|cgroup| lift(groups, &cgroup)))
}

/// Lifts the bar of the group under `groups` that `cgroup` names, a
/// process's `/proc/PID/cgroup`, giving the bar it was held to in bytes,
/// or none where it was held to none.
fn lift(groups: &Path, cgroup: &str) -> Result<Option<u64>, String> {
    let high = group_of(groups, cgroup)?.join("memory.high");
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

/// The folder under `groups` of the group `cgroup` names, a process's
/// `/proc/PID/cgroup`, where the kernel keeps what it says of it.
///
/// # Errors
///
/// When `cgroup` names no group of the one tree every controller is
/// in, said with what it does name.
pub fn group_of(groups: &Path, cgroup: &str) -> Result<PathBuf, String> {
    cgroup
        .lines()
        .find_map(|line| line.strip_prefix("0::/"))
        .map(|group| groups.join(group))
        .ok_or_else(|| format!("this runs in no group of the one tree ({})", cgroup.trim()))
}

/// The journal's line for a bar's lifting after a load has `taken` so
/// long, or none where there was no bar to lift.
fn said(taken: Duration, lifted: &Result<Option<u64>, String>) -> Option<String> {
    let taken = taken.as_secs();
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

    /// A load that goes on until `looks` have been taken at its bar, or
    /// a minute has passed, and then a little longer, so a look too
    /// many would show.
    fn going_until(looked: &AtomicU32, looks: u32) -> &'static str {
        let began = Instant::now();
        while looked.load(Ordering::SeqCst) < looks && began.elapsed() < Duration::from_secs(60) {
            thread::sleep(Duration::from_millis(1));
        }
        thread::sleep(Duration::from_millis(50));
        "loaded late"
    }

    #[test]
    fn a_load_that_ends_in_time_keeps_its_bar() {
        let looked = AtomicU32::new(0);
        let began = Instant::now();
        let loaded = within(
            Duration::from_secs(600),
            |_| looked.fetch_add(1, Ordering::SeqCst) > 0,
            || "loaded",
        );
        assert_eq!(loaded, "loaded");
        assert_eq!(looked.load(Ordering::SeqCst), 0);
        assert!(
            began.elapsed() < Duration::from_secs(300),
            "the load's end waited out the time its bar is held for"
        );
    }

    #[test]
    fn a_load_still_going_has_its_bar_looked_at_again_each_time_and_told_how_long() {
        let looked = AtomicU32::new(0);
        let every = Duration::from_millis(10);
        let loaded = within(
            every,
            |taken| {
                assert!(taken >= every, "a look after {taken:?}");
                looked.fetch_add(1, Ordering::SeqCst);
                true
            },
            || going_until(&looked, 3),
        );
        assert_eq!(loaded, "loaded late");
        assert!(
            looked.load(Ordering::SeqCst) >= 3,
            "a bar put back went unlooked at"
        );
    }

    #[test]
    fn a_bar_thats_not_to_be_lifted_is_looked_at_once() {
        let looked = AtomicU32::new(0);
        let loaded = within(
            Duration::from_millis(10),
            |_| {
                looked.fetch_add(1, Ordering::SeqCst);
                false
            },
            || going_until(&looked, 1),
        );
        assert_eq!(loaded, "loaded late");
        assert_eq!(looked.load(Ordering::SeqCst), 1);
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
        let taken = Duration::from_millis(60_400);
        assert_eq!(
            said(taken, &Ok(Some(2 << 30))).as_deref(),
            Some("the summarizer's load has taken 60 s, so its group's bar of 2048 MiB is lifted")
        );
        assert_eq!(said(taken, &Ok(None)), None);
        assert_eq!(
            said(taken, &Err("writing it: refused".to_owned())).as_deref(),
            Some(
                "the summarizer's load has taken 60 s, and its group's bar stays: writing it: \
                 refused"
            )
        );
    }

    #[test]
    fn a_bar_nobody_said_is_the_summarizers_is_left_and_its_own_is_lifted() {
        let (groups, cgroup) = held_to("12884901888\n");
        assert_eq!(lift_own(false, groups.path(), Ok(cgroup.clone())), None);
        assert_eq!(bar_of(groups.path()), "12884901888\n");

        assert_eq!(
            lift_own(true, groups.path(), Ok(cgroup)),
            Some(Ok(Some(12 << 30)))
        );
        assert_eq!(bar_of(groups.path()), "max");
        assert_eq!(
            lift_own(true, groups.path(), Err("reading it: gone".to_owned())),
            Some(Err("reading it: gone".to_owned()))
        );
    }
}
