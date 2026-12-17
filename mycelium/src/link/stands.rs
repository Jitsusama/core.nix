//! How sessions stand on this machine: the other end's ask, handed
//! to this machine's node.
//!
//! On 10 December 2026 a node told a lane as ended whose session ran
//! yet on the room it was held on, at a prompt that wrote no
//! presence, and a second of it was started beside the first. A node
//! answers how a session stands to whoever asks at its socket
//! ([`crate::wire::Request::Stands`]), and nothing carried that ask
//! between machines, so the node that would tell of a lane couldn't
//! read it first. It asks over its link
//! ([`super::Frame::Stands`]), and this end hands the ask to its own
//! node, which answers from what it holds. And that ask as this
//! machine's node makes it of another ([`Asks::stands`]).

use std::path::PathBuf;

use super::starts::{ANSWERED_WITHIN, Asked, Asks, Unsent};
use super::{End, Frame};
use crate::client::Client;
use crate::store::Store;
use crate::wire::{Reply, Request, Stands};

pub(crate) mod sessions_here;

/// What a link whose other end never said it hands the ask on can't
/// do, in the words that follow "too old to".
pub(super) const CANNOT: &str = "say how a session stands there";

/// What a link here that never said it carries the ask is handed
/// none of, in the words that follow "too old to carry".
pub(super) const AN_OLDER_LINK_CARRIES_NO: &str = "an ask how sessions stand";

/// Whether `why`, what came back for an ask of `machine` how
/// sessions stand, is what this machine says of a build from before
/// the ask: its node, of a link here that never said it carries one,
/// or its end of the link, of an end there that never said it hands
/// one on. Either way the node of `machine` was asked nothing, which
/// its asker says apart from an ask that node left unanswered.
#[must_use]
pub(crate) fn from_before(machine: &str, why: &str) -> bool {
    why == format!("{machine}'s link here is too old to carry {AN_OLDER_LINK_CARRIES_NO}")
        || why == format!("{machine}'s mycelium is too old to {CANNOT}")
}

/// Hands the other end's ask how each of `sessions` stands here to
/// this machine's node at `node`, as any asker at its socket asks
/// it, and answers what the node says. A node that couldn't be
/// reached, or went before it answered, is said so: neither says
/// how a session stands.
async fn said_here(node: PathBuf, sessions: Vec<String>) -> Reply {
    let asked = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect(&node)?;
        client.ask(&Request::Stands(sessions))
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!(
            "its node couldn't be asked, or went before it answered, so nothing is known of \
             how the sessions stand: {error}"
        )),
        Err(error) => Err(format!(
            "the ask of its node stopped, so nothing is known of how the sessions stand: \
             {error}"
        )),
    }
}

/// Why an end refuses the other end's ask how sessions stand, each a
/// bit of those it has said in its log while its link stands
/// (`End::said_refused`): nothing proved the other end.
const UNPROVED: u8 = 1;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 2;

/// The ask names more sessions than a node answers of, or one past
/// its bound ([`Stands::named_within`]).
const NAMED_PAST: u8 = 4;

/// The frame that asks the other end, as its ask numbered `ask`, how
/// each of `sessions` stands there, by its id.
pub(super) fn asks(ask: u64, sessions: Vec<String>) -> Frame {
    Frame::Stands { ask, sessions }
}

impl Asks {
    /// Asks `machine`, through the link reaching it, how each of
    /// `sessions` stands there, by its id ([`Frame::Stands`]),
    /// waiting [`ANSWERED_WITHIN`] for its answer:
    /// [`crate::wire::Response::Stands`], its node's own reading, or
    /// why that can't be said. Asked once: it is made of no second
    /// link where the first dropped it, since its asker tells a
    /// silence as one and asks of a lane no second time.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first.
    pub async fn stands(&self, machine: &str, sessions: Vec<String>) -> Result<Reply, Unsent> {
        let asked = Asked::Stands { sessions };
        self.send(machine, asked, Some(ANSWERED_WITHIN)).await
    }
}

impl<S: Store> End<S> {
    /// Takes `frame`, an ask this end judges as it answers it:
    /// whether an arrival began no session ([`Self::unbegun`]) or an
    /// arrival to weigh ([`Self::weigh`]).
    pub(super) fn answered_as_judged(&mut self, frame: Frame) {
        match frame {
            Frame::Unbegun { ask, session, held } => self.unbegun(ask, session, held),
            Frame::Weigh { ask, start } => self.weigh(ask, &start),
            _ => {}
        }
    }

    /// Takes `frame`, an ask of this machine's sessions by their ids:
    /// how they stand here ([`Self::stands`]) or what they use
    /// ([`Self::uses`]).
    pub(super) fn of_its_sessions(&mut self, frame: Frame) {
        match frame {
            Frame::Stands { ask, sessions } => self.stands(ask, sessions),
            Frame::Uses { ask, sessions } => self.uses(ask, sessions),
            _ => {}
        }
    }

    /// Hands the other end's ask, numbered `ask`, how each of
    /// `sessions` stands here, to this machine's node, and answers
    /// what the node says.
    ///
    /// It is handed on only where something proved which machine the
    /// other end is ([`Self::proved`]): the key its link came in by,
    /// or this node's own dial of a line of its SSH file. What it
    /// gives: how a session stands here is said only to a machine
    /// that is the one it says, never to an end that only says a
    /// name. Nor is one handed on that names more sessions than a
    /// node answers of, or one past its bound
    /// ([`Stands::named_within`]): the other end chooses what it
    /// names, and the node says what it is handed. A refusal is said
    /// in this end's own words and names nothing the asker chose but
    /// its machine, and the log says each reason once while the link
    /// stands, since the other end chooses how often it asks.
    pub(super) fn stands(&mut self, ask: u64, sessions: Vec<String>) {
        let here = &self.here;
        let node = if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} says how sessions stand here only over a link something proved \
                     the other end of, which this one isn't"
                )),
            ))
        } else if !Stands::named_within(&sessions) {
            Err((
                NAMED_PAST,
                format!(
                    "{here} takes no ask how sessions stand that names more than {} of them \
                     or one past {} bytes",
                    Stands::MOST,
                    Stands::ID_MOST
                ),
            ))
        } else {
            (self.node.clone()).ok_or_else(|| {
                (
                    NO_NODE,
                    format!("{here} runs beside no node to ask how sessions stand"),
                )
            })
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.said_refused.stands & reason == 0 {
                    self.said_refused.stands |= reason;
                    said!(
                        "{} asked how sessions stand here, refused: {why}; said once a reason \
                         while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let answering = self.answering.clone();
        tokio::spawn(async move {
            let reply = said_here(node, sessions).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
