//! A window joined back: the ask a machine's node makes of the
//! machine that dialled their link, and that ask as the dialler's
//! end hands it to its own node. It stands in until it is written:
//! an end refuses each such ask, and a node's is never sent.

use serde::{Deserialize, Serialize};

use crate::link::starts::{Asks, Unsent};
use crate::link::{End, Frame};
use crate::store::Store;
use crate::wire::{self, Reply};

/// What one end asks the other, which dialled their link: to join
/// back the window that waits on its machine by `token` to the
/// session held as `held` on `machine`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinBack {
    /// Which ask, so its answer finds it.
    pub ask: u64,
    /// The machine that holds the session, by its name.
    pub machine: String,
    /// The id its holder keeps it by there.
    pub held: String,
    /// The token the window waits by.
    pub token: String,
}

/// The frame that asks the other end, as its ask numbered `ask`, to
/// join back the window `join` names.
pub(in crate::link) fn asks(ask: u64, join: wire::JoinBack) -> Frame {
    Frame::JoinBack(JoinBack {
        ask,
        machine: join.machine,
        held: join.held,
        token: join.token,
    })
}

impl Asks {
    /// Asks `machine`, through the link that reaches it now, to join
    /// back the window `join` names ([`Frame::JoinBack`]).
    ///
    /// # Errors
    ///
    /// Where no link reaches `machine` now, or the one that did let
    /// the ask go unanswered.
    pub async fn join_back(&self, machine: &str, join: wire::JoinBack) -> Result<Reply, Unsent> {
        let _ = (self, join);
        Err(Unsent {
            why: format!("an ask of {machine} to join a window back isn't written yet"),
            sent: false,
        })
    }
}

impl<S: Store> End<S> {
    /// Takes `frame`, an ask of what is this machine's own to say or
    /// do: which sessions run here ([`Self::sessions_here`]) or a
    /// window to join back ([`Self::join_back`]).
    pub(in crate::link) fn of_its_own(&mut self, frame: Frame) {
        match frame {
            Frame::Sessions { ask } => self.sessions_here(ask),
            Frame::JoinBack(join) => self.join_back(join),
            _ => {}
        }
    }

    /// Answers the other end's ask to join back a window that waits
    /// on its machine.
    fn join_back(&mut self, join: JoinBack) {
        let why = "an ask to join a window back isn't weighed yet".to_owned();
        // The link outlives this call, so its loop is there to send it.
        let _ = self.answering.send((join.ask, Err(why)));
    }
}
