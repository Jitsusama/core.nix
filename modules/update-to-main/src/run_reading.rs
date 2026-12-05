//! Running a command whose output is read as it comes, in a process group
//! a stop of the update ends, as every other command an update runs is:
//! a git walk that holds an update for as long as it takes must still end
//! when the update is stopped.

use super::{Failure, running};
use std::os::unix::process::CommandExt;
use std::process::{ChildStdout, Command, ExitStatus, Stdio};
use std::thread;

/// Whether a command whose output is read as it comes has said all that
/// was wanted of it, or should run to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hearing {
    Enough,
    All,
}

/// Runs `command` in a process group of its own, as `ran` does, so a stop
/// of the update ends it, and gives its output to `read` as it comes. Once
/// `read` has heard `Enough`, the group is ended rather than left to run
/// out. Says what `read` made and how the command ended, its exit code
/// left to the caller, since some commands answer no with one; or that
/// the update was stopped.
pub fn reading<T>(
    mut command: Command,
    what: &str,
    read: impl FnOnce(ChildStdout) -> (T, Hearing),
) -> Result<(T, ExitStatus), Failure> {
    command.stdout(Stdio::piped()).process_group(0);
    let me = thread::current().id();
    let stopped = || Failure::new(format!("{what}: the update was stopped"));
    let mut child = {
        let mut running = running();
        let update = running.entry(me).or_default();
        if update.stopping {
            return Err(stopped());
        }
        let child = command
            .spawn()
            .map_err(|e| Failure::new(format!("{what}: {e}")))?;
        update.groups.push(child.id().cast_signed());
        child
    };
    let group = child.id().cast_signed();
    let made = child.stdout.take().map(read);
    if made
        .as_ref()
        .is_none_or(|(_, heard)| *heard == Hearing::Enough)
    {
        // SAFETY: kill only sends a signal; a group already gone is ESRCH.
        unsafe { libc::kill(-group, libc::SIGTERM) };
    }
    let ended = child.wait();
    {
        let mut running = running();
        let update = running.entry(me).or_default();
        update.groups.retain(|g| *g != group);
        if update.stopping {
            return Err(stopped());
        }
    }
    let status = ended.map_err(|e| Failure::new(format!("{what}: {e}")))?;
    let Some((made, _)) = made else {
        return Err(Failure::new(format!("{what}: its output couldn't be read")));
    };
    Ok((made, status))
}
