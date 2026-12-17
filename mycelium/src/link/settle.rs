//! The trees a carry left on this machine, asked let go now: the
//! other end's ask, handed to this machine's node.
//!
//! A machine lets the trees a carry left go a day after it sees the
//! session arrived, and where it never kept that it saw so, never.
//! The session, which runs on the machine it was carried to, knows
//! its carry is done, and only the node of the machine it left
//! reads the carries that machine kept and runs what lets their
//! trees go. So the session's node asks that node over their link
//! ([`super::Frame::Settle`]), and this end hands the ask to its own
//! node, which judges for itself who hands it and which carry is
//! meant.

use std::path::PathBuf;

use super::{End, Frame};
use crate::client::Client;
use crate::store::Store;
use crate::wire::{Reply, Request, SettleAsked};

/// What marks, in [`super::asks::older::cannot_carry`], an end that
/// never said it hands the ask on: its asker is told in words of
/// this ask's own ([`from_before`]).
pub(super) const CANNOT: &str = "let a carry's trees go as asked";

/// Why an end refuses the other end's ask to settle a carry, each a
/// bit of those it has said in its log while its link stands
/// (`End::said_refused`): nothing proved the other end.
const UNPROVED: u8 = 1;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 2;

/// The ask names no session, or a session or a tree past its bound
/// or by no whole path ([`SettleAsked::named_within`]).
const NAMED_LONG: u8 = 4;

/// The frame that asks the other end, as its ask numbered `ask`, to
/// let go the trees a carry of its machine left there of `session`,
/// or the one `tree` alone.
pub(super) fn asks(ask: u64, session: String, tree: Option<String>) -> Frame {
    Frame::Settle { ask, session, tree }
}

/// What the asker of a settling is told where the end of the link
/// reaching `other` never said it hands one on: its hello is from
/// before the ask, and it was asked nothing.
pub(super) fn from_before(other: &str) -> String {
    format!(
        "{other} runs a node from before this ask, so it was asked nothing and let no tree \
         go; ask again once its node starts on a build that holds the ask"
    )
}

/// What the asker of a settling is told where the link here that
/// reaches `machine` never said it carries one: it was started
/// before the ask, and it was handed nothing.
pub(super) fn link_from_before(machine: &str) -> String {
    format!(
        "{machine}'s link here is from before this ask, so {machine} was asked nothing and \
         let no tree go; ask again once that link is made afresh"
    )
}

/// Hands the ask of the machine `from`, that the trees a carry left
/// on `here` of `session` be let go now, or the one `tree` alone, to
/// this machine's node at `node`, which judges for itself who hands
/// it and answers what became of each tree. A node that couldn't be
/// reached, or went before it answered, is said so: what it let go
/// by then isn't known, and it may be asked again.
async fn handed(node: PathBuf, here: String, asked: SettleAsked) -> Reply {
    let asking = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node)?;
        client.ask(&Request::SettleAsked(asked))
    })
    .await;
    match asking {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!(
            "{here}'s node couldn't be asked, or went before it answered, so some trees may \
             be gone and others kept: {error}; ask again"
        )),
        Err(error) => Err(format!(
            "{here}'s ask of its node stopped, so some trees may be gone and others kept: \
             {error}; ask again"
        )),
    }
}

impl<S: Store> End<S> {
    /// Hands the other end's ask, numbered `ask`, that the trees a
    /// carry left here of `session` be let go now, or the one `tree`
    /// alone, to this machine's node, and answers what the node
    /// says.
    ///
    /// It is handed on only where something proved which machine the
    /// other end is ([`Self::proved`]): the key its link came in by,
    /// or this node's own dial of a line of its SSH file. What it
    /// gives: trees here are let go only for a machine that is the
    /// one it says, never for an end that only says a name. The node
    /// judges again who hands it the ask, and that the session runs
    /// on that machine. Nor is one handed on that names no session,
    /// or a session or a tree past its bound or by no whole path
    /// ([`SettleAsked::named_within`]): the other end chooses both,
    /// and the node hands a program what it is handed. A refusal is
    /// said in this end's own words and names nothing the asker
    /// chose but its machine, and the log says each reason once
    /// while the link stands, since the other end chooses how often
    /// it asks.
    pub(super) fn settle(&mut self, ask: u64, session: String, tree: Option<String>) {
        let here = &self.here;
        let node = if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} lets a carry's trees go as asked only over a link something \
                     proved the other end of, which this one isn't"
                )),
            ))
        } else if !SettleAsked::named_within(&session, tree.as_deref()) {
            Err((
                NAMED_LONG,
                format!(
                    "{here} takes no ask to settle that names no session or one past {} \
                     bytes, or a tree by no whole path or one past {}",
                    SettleAsked::SESSION_MOST,
                    SettleAsked::TREE_MOST
                ),
            ))
        } else {
            (self.node.clone()).ok_or_else(|| {
                (
                    NO_NODE,
                    format!("{here} runs beside no node to let a carry's trees go as asked"),
                )
            })
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.said_refused.settle & reason == 0 {
                    self.said_refused.settle |= reason;
                    said!(
                        "{} asked that a carry's trees be let go here, refused: {why}; said \
                         once a reason while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let answering = self.answering.clone();
        let asked = SettleAsked {
            session,
            tree,
            from: Some(self.other.clone()),
        };
        let here = self.here.clone();
        tokio::spawn(async move {
            let reply = handed(node, here, asked).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
