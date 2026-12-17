//! A regrow one machine's node asks of another's: a session whose
//! line the other machine keeps, begun again there as that machine's
//! own node begins one ([`crate::wire::RegrowFor`]).
//!
//! A node regrows only the sessions it keeps a line of, so a cell
//! that found a session of another machine gone could only be told
//! to ask there, where it has no hands. The node it asks carries
//! the ask over the link between the two machines and by no third
//! ([`Asks::regrow`]), and the end that hears it hands it to its own
//! node ([`End::regrow`]), which regrows by its own line, judge and
//! counts and answers as it answers an ask made there. One ask, one
//! answer, found by the ask's number: nothing is asked twice, since
//! a regrow asked twice may end a hold twice.

use std::path::PathBuf;
use std::time::Duration;

use crate::client::Client;
use crate::link::starts::{Asked, Asks, Unsent};
use crate::link::{End, Frame, Refused};
use crate::store::Store;
use crate::wire::{By, Regrow, RegrowFor, Reply, Request};

/// What an end that never said `regrows` in its hello can't do
/// ([`crate::link::asks::older::cannot_carry`]). Its asker is told
/// in words of its own ([`from_before`]).
pub(in crate::link) const CANNOT: &str = "regrow a session asked of it over a link";

/// Why an end refuses the other end's regrow before its node is
/// asked, each a bit of those it has said in its log while its link
/// stands (`End::said_refused`), beside those of an ask after an
/// arrival: nothing proved the other end.
const UNPROVED: u8 = 8;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 16;

/// The ask names a session past its bound, or an asker that is no
/// address ([`named_within`]).
const NAMED_AMISS: u8 = 32;

/// What the asker of a regrow is told where the end of `other`
/// never said `regrows`: nothing crossed, and the way that stands
/// is to ask that machine's own node.
pub(in crate::link) fn from_before(other: &str) -> String {
    format!(
        "{other}'s node is from before a regrow could be asked of it over a link, so it was \
         asked nothing: ask it there"
    )
}

/// The frame that asks the other end, as its ask numbered `ask`, to
/// have its node regrow `session`, for `by`, who asked this
/// machine's node, and `asker`, the cell that node proved asks.
pub(in crate::link) fn asks(ask: u64, session: String, by: By, asker: Option<String>) -> Frame {
    Frame::Regrow {
        ask,
        session,
        by,
        asker,
    }
}

/// Whether a regrow that names `session` for the cell `asker` names
/// no more than its bounds: a session of [`Regrow::SESSION_MOST`]
/// bytes at the most, and an asker in an address's shape.
fn named_within(session: &str, asker: Option<&str>) -> bool {
    session.len() <= Regrow::SESSION_MOST && asker.is_none_or(crate::forage::is_address)
}

impl Asks {
    /// Asks `machine`, through the link reaching it, to regrow
    /// `session`, which its node keeps the line of, for `by` and
    /// the cell `asker` as this machine's node judged who asks,
    /// waiting `within` for the one answer: [`Response::Regrew`]
    /// once the session is present there, or why none was regrown,
    /// in that machine's node's words. Asked once: it is made of no
    /// second link where the first dropped it, since the first may
    /// have ended a hold and begun another already.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first: where it was, the session may have been regrown.
    ///
    /// [`Response::Regrew`]: crate::wire::Response::Regrew
    pub async fn regrow(
        &self,
        machine: &str,
        session: &str,
        (by, asker): (By, Option<String>),
        within: Duration,
    ) -> Result<Reply, Unsent> {
        let regrow = Asked::Regrow {
            session: session.to_owned(),
            by,
            asker,
        };
        self.send(machine, regrow, Some(within)).await
    }
}

impl<S: Store> End<S> {
    /// How a regrow numbered `ask` is refused an end weighed as a
    /// worker is, if it is. A worker machine beside this one is
    /// let by, and judged by what proved it as its ask is handed on
    /// ([`Self::regrow`]). A worker of this machine's own, or one
    /// only declared, is refused in words that end on the way that
    /// stands, so no machine a person's machine made regrows a
    /// session there; and an end yet to say what it declares is
    /// refused as each of its asks is.
    pub(in crate::link) fn regrow_refused(&self, ask: u64) -> Option<Refused> {
        if !self.worker && self.homed.siblings() {
            return None;
        }
        if !self.hears_a_worker() {
            return Some(self.refused(ask, "regrows nothing for"));
        }
        let why = format!(
            "{} regrows nothing for a worker of its own: ask it there",
            self.here
        );
        Some(Refused::Answered(Box::new(Frame::Started {
            ask,
            reply: Err(why),
        })))
    }

    /// Hands `asked`, the other end's ask that this machine's node
    /// regrow a session for whoever asked there, to that node, and
    /// answers what it says. A frame that is no regrow is let go.
    ///
    /// It is handed on only where something proved which machine
    /// the other end is ([`Self::proved`]): the key its link came
    /// in by, or this node's own dial of a line of its SSH file.
    /// What it gives: a hold here is ended and a session begun only
    /// at the word of a machine that is the one it says, never of
    /// an end that only says a name. The node judges again who
    /// hands it the ask, and who asked is the other machine's word
    /// alone. Nor is one handed on that names a session past its
    /// bound or an asker that is no address ([`named_within`]):
    /// the other end chooses both, and the node says and keeps what
    /// it is handed. A refusal is said in this end's own words and
    /// names nothing the asker chose but its machine, and the log
    /// says each reason once while the link stands, since the other
    /// end chooses how often it asks.
    ///
    /// Each ask handed on holds a thread of this end's until the
    /// node answers, and nothing here counts them. The node bounds
    /// them: it answers at once every ask but one that regrows, and
    /// lets one such stand a session, so as many stand at once as
    /// it keeps sessions whose programs aren't presenting.
    pub(in crate::link) fn regrow(&mut self, asked: Frame) {
        let Frame::Regrow {
            ask,
            session,
            by,
            asker,
        } = asked
        else {
            return;
        };
        let here = &self.here;
        let node = if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} regrows a session for another machine only over a link something \
                     proved the other end of, which this one isn't"
                )),
            ))
        } else if !named_within(&session, asker.as_deref()) {
            Err((
                NAMED_AMISS,
                format!(
                    "{here} takes no regrow that names a session past {} bytes or an asker \
                     that is no address",
                    Regrow::SESSION_MOST
                ),
            ))
        } else {
            (self.node.clone()).ok_or_else(|| {
                (
                    NO_NODE,
                    format!("{here}'s end of this link runs beside no node to regrow a session"),
                )
            })
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.said_refused.once & reason == 0 {
                    self.said_refused.once |= reason;
                    said!(
                        "{} asked a regrow of a session here, refused: {why}; said once a \
                         reason while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let (answering, here) = (self.answering.clone(), self.here.clone());
        let asked = RegrowFor {
            from: self.other.clone(),
            session,
            by,
            asker,
        };
        tokio::spawn(async move {
            let reply = hand(node, asked, &here).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}

/// Hands `asked`, the regrow the machine it names asks, to the node
/// of this machine, `here`, at `node`, which judges for itself who
/// hands it and answers once the session is present or says why
/// none was regrown. A node that couldn't be reached, or went
/// before it answered, is said so: it may have regrown the session
/// all the same, and nothing here asks it twice.
async fn hand(node: PathBuf, asked: RegrowFor, here: &str) -> Reply {
    let handed = tokio::task::spawn_blocking(move || {
        Client::connect(&node)?.ask(&Request::RegrowFor(asked))
    })
    .await;
    match handed {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!(
            "{here}'s node couldn't be asked, or went before it answered, so whether it \
             regrew the session isn't known: {error}. `mycelium sessions` says whether it \
             is present"
        )),
        Err(error) => Err(format!(
            "{here}'s ask of its node stopped, so whether it regrew the session isn't \
             known: {error}. `mycelium sessions` says whether it is present"
        )),
    }
}
