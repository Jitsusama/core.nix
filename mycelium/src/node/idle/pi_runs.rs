//! Whether a pi's process runs still, as the harness judges its own
//! notes.

use super::{STEP_MOST, started_second};

/// Whether process `pid` runs, as started at `started`, in seconds since
/// the epoch, as the harness judges its own notes. Only the kernel's "no
/// such process" says it's gone, since a pi of another account, which a
/// signal may not reach, still runs. A start unread now, as another
/// account's on macOS or under `hidepid`, can't show the pid reused, and
/// one within [`STEP_MOST`] of the note's is the same, as the wall clock
/// may have stepped between the two reads of the boot's second.
pub fn pi_runs(pid: i64, started: Option<i64>) -> bool {
    let Some(id) = i32::try_from(pid)
        .ok()
        .and_then(rustix::process::Pid::from_raw)
    else {
        return false;
    };
    if rustix::process::test_kill_process(id) == Err(rustix::io::Errno::SRCH) {
        return false;
    }
    started
        .zip(started_second(pid))
        .is_none_or(|(said, is)| said.abs_diff(is) <= STEP_MOST)
}
