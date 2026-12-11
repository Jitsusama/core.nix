//! Whether the client that asked the node for a start still holds
//! its end of the connection it asked on.
//!
//! An asker waits only so long for a start's answer: the shell ends
//! its own after half a minute, reads the holds and starts a holder
//! itself. A node that answered late, as one did in the first minute
//! after a boot, still began the start, and two programs then wrote
//! one session's log (a lead's row of 10 December 2026). So the node
//! looks at the asker's end last of all before it begins a holder
//! here or asks the start of another machine ([`hung_up`]), and
//! begins nothing for one that is gone.
//!
//! Only a client's own start is looked at so: what answers it runs
//! inside [`while_asked_on`], which keeps a copy of the node's end
//! of the connection ([`end_of`]) for that answer alone, and every other start, the node's own, a relay's
//! and a sprout's among them, runs outside it and is begun as it
//! was.
//!
//! A hang-up is the asker's end closed whole. One that only ended
//! its own saying still reads its answer, so it is no hang-up. Off
//! Linux nothing is told: a Mac's `poll` answers a hang-up only where
//! reading is asked for (a keeper's read of 10 December 2026), which
//! an asker's own words answer as well, so a start there is begun as
//! it was until its asker's hang-up is told another way.
//!
//! An ask that waits for a node's read of its store as it starts is
//! let go by the same word of the socket (`before_read`), which
//! waits for it where a start looks once: so it also asks whether
//! anything is to be read at all ([`to_be_read`]), to tell a word
//! of the socket's that an earlier read left standing from one that
//! says something now.

use std::future::Future;
use std::os::fd::{AsFd, OwnedFd};

use rustix::event::{PollFd, PollFlags, Timespec, poll};

tokio::task_local! {
    /// The node's end of the connection a client asked for the start
    /// being answered on, a copy of it kept for that answer alone.
    static ASKED_ON: OwnedFd;
}

/// How the refusal of a start whose asker hung up goes on after the
/// name of the machine that was asked for it: one clause with no
/// colon, since the book of starts keeps a refusal up to its first.
pub(super) const BEGAN_NOTHING: &str =
    " began nothing for a start, since its asker hung up before anything began it";

/// The node's end of `connection`, kept apart from what reads and
/// writes it, for [`while_asked_on`]; or none where it can't be
/// kept, as at the most files a process may hold open.
pub(super) fn end_of(connection: impl AsFd) -> Option<OwnedFd> {
    connection.as_fd().try_clone_to_owned().ok()
}

/// Answers by `answering`, a client's own start where `asked_on` is
/// its connection ([`end_of`]), so that what it runs can ask whether
/// its asker has hung up ([`hung_up`]). With none it is answered as
/// every other ask is, and a start begun whatever became of its
/// asker.
pub(super) async fn while_asked_on<F: Future>(
    asked_on: Option<OwnedFd>,
    answering: F,
) -> F::Output {
    match asked_on {
        Some(end) => ASKED_ON.scope(end, answering).await,
        None => answering.await,
    }
}

/// Whether the start being answered is a client's own whose asker
/// has hung up: looked at now, waiting for nothing. False for every
/// start no client's connection is kept for.
pub(super) fn hung_up() -> bool {
    ASKED_ON.try_with(closed_whole).unwrap_or(false)
}

/// Whether `why`, a start's refusal on `machine`, alone or after one
/// elsewhere that began nothing (`and_here` between them), is that
/// its asker hung up: matched whole, so words a refusal only quotes
/// never match.
pub(super) fn refused(why: &str, machine: &str, and_here: &str) -> bool {
    let own = why.rsplit_once(and_here).map_or(why, |(_, here)| here);
    own.strip_prefix(machine) == Some(BEGAN_NOTHING)
}

/// Whether the other end of the socket `end` is closed whole, asked
/// for nothing that can be read or written there, so only a hang-up
/// answers.
pub(super) fn closed_whole(end: &impl AsFd) -> bool {
    cfg!(target_os = "linux") && told(end, PollFlags::empty()).contains(PollFlags::HUP)
}

/// Whether anything is to be read at the socket `end` now: more of
/// what its other end says, the end of its saying, or its hang-up.
pub(super) fn to_be_read(end: &impl AsFd) -> bool {
    !told(end, PollFlags::IN).is_empty()
}

/// What the socket `end` says now of `asked`, and of a hang-up and a
/// fault, which it says unasked: waiting for nothing, and nothing
/// where it can't be asked.
fn told(end: &impl AsFd, asked: PollFlags) -> PollFlags {
    let at_once = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    let mut asked = [PollFd::new(end, asked)];
    match poll(&mut asked, Some(&at_once)) {
        Ok(_) => {
            let [answered] = &asked;
            answered.revents()
        }
        Err(_) => PollFlags::empty(),
    }
}
