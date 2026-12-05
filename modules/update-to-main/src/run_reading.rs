//! Starting each command an update runs in a process group a stop of the
//! update ends, and running one whose output is read as it comes: a git
//! walk that holds an update for as long as it takes must still end when
//! the update is stopped.

use super::{Failure, running};
use std::os::unix::process::CommandExt;
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::thread;

/// Whether a command whose output is read as it comes has said all that
/// was wanted of it, and is ended at once, or should run to its end. A
/// command left to run to its end whose output `read` didn't read to the
/// end ends at its next write to the closed pipe, so `All` suits only one
/// that `read` reads whole or that says nothing on its output, as
/// `merge-base --is-ancestor` says nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hearing {
    Enough,
    All,
}

fn stopped(what: &str) -> Failure {
    Failure::new(format!("{what}: the update was stopped"))
}

/// Starts `command`, in the process group the caller gave it, as one of
/// this thread's update, so a stop ends its group; unless the update is
/// being stopped, when it starts nothing.
pub(super) fn started(command: &mut Command, what: &str) -> Result<Child, Failure> {
    let mut running = running();
    let update = running.entry(thread::current().id()).or_default();
    if update.stopping {
        return Err(stopped(what));
    }
    let child = command
        .spawn()
        .map_err(|e| Failure::new(format!("{what}: {e}")))?;
    update.groups.push(child.id().cast_signed());
    Ok(child)
}

/// Forgets `group`, a command `started` ran in, once it has ended, and
/// fails if the update was stopped meanwhile.
pub(super) fn reaped(group: libc::pid_t, what: &str) -> Result<(), Failure> {
    let mut running = running();
    let update = running.entry(thread::current().id()).or_default();
    update.groups.retain(|g| *g != group);
    if update.stopping {
        return Err(stopped(what));
    }
    Ok(())
}

/// Runs `command` in a process group of its own, as `ran` does, so a stop
/// of the update ends it, and gives its output to `read` as it comes. Once
/// `read` has heard `Enough`, the group is ended rather than left to run
/// out. Says what `read` made and how the command ended, its exit code
/// left to the caller, since some commands answer no with one; or that
/// the update was stopped. Its errors go where the caller put them: piped
/// and left unread, they'd hold a command that says much there.
pub fn reading<T>(
    mut command: Command,
    what: &str,
    read: impl FnOnce(ChildStdout) -> (T, Hearing),
) -> Result<(T, ExitStatus), Failure> {
    command.stdout(Stdio::piped()).process_group(0);
    let mut child = started(&mut command, what)?;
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
    reaped(group, what)?;
    let status = ended.map_err(|e| Failure::new(format!("{what}: {e}")))?;
    let Some((made, _)) = made else {
        return Err(Failure::new(format!("{what}: its output couldn't be read")));
    };
    Ok((made, status))
}
