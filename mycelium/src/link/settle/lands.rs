//! Whether a carry would land on this machine, asked before its
//! session quits: the other end's ask, handed to this machine's
//! node.
//!
//! A carry is refused where it lands, by what stands there, and
//! only that machine reads its own trees. So the node of the machine
//! a session runs on asks the node of the one its carry is bound for
//! over their link ([`Frame::Lands`]), and this end hands the
//! ask to its own node, which judges for itself who hands it and
//! asks its own `pi-carry`. Nothing is changed here by it.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::client::Client;
use crate::link::{End, Frame};
use crate::store::Store;
use crate::wire::{LandsAsked, Reply, Request, WouldLand};

/// What marks, in [`crate::link::asks::older::cannot_carry`], an end that
/// never said it hands the ask on: its asker is told in words of
/// this ask's own ([`from_before`]).
pub(in crate::link) const CANNOT: &str = "say whether a carry would land";

/// Why an end refuses the other end's ask whether a carry would
/// land, each a bit of those it has said in its log while its link
/// stands (`End::said_refused`): nothing proved the other end.
const UNPROVED: u8 = 1;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 2;

/// The ask names more than its bounds ([`LandsAsked::within`]).
const NAMED_LONG: u8 = 4;

/// What a line that is no answer says of `machine`, `why` last.
fn unsaid(machine: &str, why: &str) -> String {
    WouldLand::unsaid(machine, why)
}

/// What a link says to ask whether a carry would land on the other
/// end's machine ([`Frame::Lands`]). It says no machine that asks:
/// the end that hears it names the one its link proved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lands {
    /// Which ask, so its answer finds it.
    pub ask: u64,
    /// The carry asked of; the machine that asks is left out.
    #[serde(flatten)]
    pub asked: Box<LandsAsked>,
}

/// The frame that asks the other end, as its ask numbered `ask`,
/// whether the carry `asked` says would land there, whatever
/// machine that names as asking.
pub(in crate::link) fn asks(ask: u64, asked: LandsAsked) -> Frame {
    let asked = Box::new(LandsAsked {
        from: None,
        ..asked
    });
    Frame::Lands(Lands { ask, asked })
}

/// What the asker is told where the end of the link reaching
/// `other` never said it hands the ask on: its hello is from before
/// the ask, and it was asked nothing.
pub(in crate::link) fn from_before(other: &str) -> String {
    unsaid(other, "its node is from before this ask")
}

/// What the asker is told where the link here that reaches
/// `machine` never said it carries the ask: it was started before
/// the ask, and it was handed nothing.
pub(in crate::link) fn link_from_before(machine: &str) -> String {
    unsaid(machine, "the link that reaches it is from before this ask")
}

/// Hands the ask `asked` to this machine's node at `node`, which
/// judges for itself who hands it and answers what its `pi-carry`
/// says. A node that couldn't be reached, or went before it
/// answered, is said so, as no answer.
async fn handed(node: PathBuf, here: String, asked: LandsAsked) -> Reply {
    let asking = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node)?;
        client.ask(&Request::LandsAsked(asked))
    })
    .await;
    match asking {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(unsaid(
            &here,
            &format!("its node couldn't be asked, or went before it answered ({error})"),
        )),
        Err(error) => Err(unsaid(
            &here,
            &format!("its ask of its node stopped ({error})"),
        )),
    }
}

impl<S: Store> End<S> {
    /// Hands the other end's ask, numbered `ask`, whether the carry
    /// `asked` says would land here, to this machine's node, as the
    /// ask of the machine this link reaches whatever machine the
    /// frame said, and answers what the node says.
    ///
    /// It is handed on only where something proved which machine
    /// the other end is ([`Self::proved`]): the key its link came in
    /// by, or this node's own dial of a line of its SSH file. What
    /// it gives: a machine learns of trees here only where it is the
    /// one it says, never as an end that only says a name. The node
    /// judges again who hands it the ask, and that the session runs
    /// on that machine. Nor is one handed on that names more than
    /// its bounds ([`LandsAsked::within`]): the other end chooses
    /// each word, and the node hands a program what it is handed. A
    /// refusal is said in this end's own words, as no answer, and
    /// the log says each reason once while the link stands, since
    /// the other end chooses how often it asks.
    pub(in crate::link) fn lands(&mut self, Lands { ask, asked }: Lands) {
        let here = &self.here;
        let asked = LandsAsked {
            from: Some(self.other.clone()),
            ..*asked
        };
        let node = if !self.proved() {
            let why = unsaid(
                here,
                "it answers only over a link something proved the other end of, which this \
                 one isn't",
            );
            Err((UNPROVED, self.unproved(why)))
        } else if !asked.within() {
            let why = "the ask names no session or hypha, or names more than its bounds";
            Err((NAMED_LONG, unsaid(here, why)))
        } else {
            (self.node.clone())
                .ok_or_else(|| (NO_NODE, unsaid(here, "it runs beside no node to ask")))
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.said_refused.lands & reason == 0 {
                    self.said_refused.lands |= reason;
                    said!(
                        "{} asked whether a carry would land here, and wasn't answered: \
                         {why}; said once a reason while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let answering = self.answering.clone();
        let here = self.here.clone();
        tokio::spawn(async move {
            let reply = handed(node, here, asked).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
