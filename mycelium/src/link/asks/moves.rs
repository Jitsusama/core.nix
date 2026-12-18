//! The moves a machine holds, both halves. A worker's node asks them
//! of the machine that made it over the link that reaches it now;
//! and that machine's end hands the ask to its own node.
//!
//! `mycelium timings --moves` reads the folders of the account that
//! runs it, and a session on a worker runs as an account whose
//! folders hold none. The machine that made the workers holds every
//! machine's lines, so a worker's node asks it ([`Frame::Moves`]),
//! only when a session asks, and this end hands the ask to its own
//! node ([`Request::MovesFor`]), which reads at the ask and keeps
//! nothing for it.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::client::Client;
use crate::link::starts::{self, Asks, Unsent};
use crate::link::{End, Frame};
use crate::moves::asked;
use crate::store::Store;
use crate::wire::{Reply, Request, Response};

/// What marks, in [`super::older::cannot_carry`], an end that never
/// said it hands the ask on: its asker is told in words of this
/// ask's own ([`asked::from_before`]).
pub(in crate::link) const CANNOT: &str = "say the moves it holds";

/// How a node from before the ask refuses it at its socket, by the
/// ask's name.
const UNREAD: &str = "unknown variant `MovesFor`";

/// How long an ask of the moves a machine holds waits on its answer,
/// and how long its end gives its node: the read is a few files and
/// a listing, hundredths of a second where it was measured.
const ANSWERED_WITHIN: Duration = Duration::from_secs(30);

/// The most bytes an answer is written in, so a line of a link's is
/// bounded where it is made: [`asked::Said::MOST`] moves of five hundred
/// bytes each, twice what a move's line usually is. A link carries
/// lines one at a time, and one of this length crosses the slowest
/// in about five seconds of the thirty its asker waits.
const MOST_WRITTEN: usize = 128 * 1024;

/// What an end keeps, while its link stands, of the other end's asks
/// of the moves this machine holds.
#[derive(Debug, Default)]
pub(in crate::link) struct Asked {
    /// Whether one is with this machine's node now.
    out: Arc<AtomicBool>,
    /// Why it refused one, each reason a bit, kept so the log says
    /// each once: the other end chooses how often it asks.
    refused: u8,
}

/// Why an end refuses the other end's ask of the moves this machine
/// holds, each a bit of those it has said in its log while its link
/// stands ([`Asked`]): the other end is no worker this machine
/// dialled.
const NOT_ITS_WORKER: u8 = 1;

/// Nothing proved the other end.
const UNPROVED: u8 = 2;

/// The ask's hours are none from 1 to the most
/// ([`asked::Asked::within`]).
const HOURS_PAST: u8 = 4;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 8;

/// An ask the other end made before is with this machine's node yet.
const IN_HAND: u8 = 16;

/// The most characters of an error of the node's socket that an
/// answer says, so a refusal stays one line a reader takes in.
const ERROR_MOST: usize = 80;

/// `error` as an answer says it, [`ERROR_MOST`] characters of it.
fn short(error: &impl std::fmt::Display) -> String {
    error.to_string().chars().take(ERROR_MOST).collect()
}

/// The frame that asks the other end, as its ask numbered `ask`, of
/// the moves its machine holds over the last `hours`.
pub(in crate::link) const fn asks(ask: u64, hours: u16) -> Frame {
    Frame::Moves { ask, hours }
}

impl Asks {
    /// How long [`Self::moves_of`] waits on its answer.
    pub const MOVES_ANSWERED_WITHIN: Duration = ANSWERED_WITHIN;

    /// Asks `machine`, through the link reaching it, of the moves it
    /// holds over the last `hours` ([`Frame::Moves`]), waiting
    /// [`ANSWERED_WITHIN`] for its answer: [`Response::Moves`], its
    /// node's own reading, or why that can't be said. Asked once: it
    /// is made of no second link where the first dropped it, since
    /// its asker reads a silence as nothing read and says what its
    /// own machine holds.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first.
    pub async fn moves_of(&self, machine: &str, hours: u16) -> Result<Reply, Unsent> {
        let asked = starts::Asked::Moves { hours };
        self.send(machine, asked, Some(ANSWERED_WITHIN)).await
    }
}

/// Hands the ask of the machine `from`, of the moves `here` holds
/// over the last `hours`, to this machine's node at `node`, which
/// judges for itself who hands it, and answers what the node says,
/// held to one line of a link. A node from before the ask is said in
/// the words an end from before it is ([`asked::from_before`]), so
/// whoever asked reads the two alike; one that couldn't be reached,
/// or went before it answered, is said so.
///
/// The node has [`ANSWERED_WITHIN`] to answer, the wait its asker
/// keeps: one that takes the ask and says nothing would else hold
/// the link's one ask in hand for as long as the link stands.
async fn said_here(node: PathBuf, here: String, from: String, hours: u16) -> Reply {
    let asking = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect_within(&node, ANSWERED_WITHIN)?;
        client.ask(&Request::MovesFor(asked::Asked {
            hours,
            from: Some(from),
        }))
    });
    let Ok(asked) = tokio::time::timeout(ANSWERED_WITHIN, asking).await else {
        return Err(format!(
            "{here}'s node took an ask of the moves it holds and answered nothing in {} s, \
             so none is said; ask again",
            ANSWERED_WITHIN.as_secs()
        ));
    };
    match asked {
        Ok(Ok(Ok(Response::Moves(said)))) => {
            let written = serde_json::to_string(&said).map_or(usize::MAX, |said| said.len());
            if written > MOST_WRITTEN {
                return Err(format!(
                    "{here}'s answer of the moves it holds is past what a link answers in \
                     one line, so none of it is said; ask of fewer hours"
                ));
            }
            Ok(Response::Moves(said))
        }
        Ok(Ok(Ok(_))) => Err(format!(
            "{here}'s node answered an ask of the moves it holds with an answer to \
             something else, so none of it is said; ask again"
        )),
        Ok(Ok(Err(why))) if why.contains(UNREAD) => Err(asked::from_before(&here)),
        Ok(Ok(Err(why))) => Err(why),
        Ok(Err(error)) => Err(format!(
            "{here}'s node couldn't be asked, or went before it answered, so nothing is said \
             of the moves it holds; ask again: {}",
            short(&error)
        )),
        Err(error) => Err(format!(
            "{here}'s node was asked and the ask stopped, so nothing is said of the moves it \
             holds; ask again: {}",
            short(&error)
        )),
    }
}

impl<S: Store> End<S> {
    /// Takes `frame`, an ask this end hands to its machine's node:
    /// of the moves this machine holds ([`Self::moves_here`]) or to
    /// regrow a session there ([`Self::regrow`]), which passes over
    /// any other frame.
    pub(in crate::link) fn of_its_node(&mut self, frame: Frame) {
        match frame {
            Frame::Moves { ask, hours } => self.moves_here(ask, hours),
            regrow => self.regrow(regrow),
        }
    }

    /// Hands the other end's ask, numbered `ask`, of the moves this
    /// machine holds over the last `hours` to this machine's node,
    /// and answers what the node says.
    ///
    /// It is handed on only for a worker this machine dialled
    /// ([`Self::lent`]), as a worker's run is: the lines name every
    /// machine of the realm and each session moved, which a machine
    /// says to those it made and to no machine beside it. Only where
    /// something proved which machine that end is
    /// ([`Self::proved`]), since the node is told its name; only for
    /// hours within an ask's bounds, which the other end chooses;
    /// and one ask is with the node at a time over a link, since
    /// that end chooses how often it asks. The node judges again who
    /// hands it the ask, and that its book says it made that
    /// machine. A refusal is said in this end's own words, and the
    /// log says each reason once while the link stands.
    fn moves_here(&mut self, ask: u64, hours: u16) {
        let here = self.here.clone();
        let wanted = asked::Asked { hours, from: None };
        let node = if !self.lent() {
            Err((
                NOT_ITS_WORKER,
                format!(
                    "{here} says the moves it holds only to a machine it made, over the \
                     link it dialled to it, which this one isn't; ask on {here} itself"
                ),
            ))
        } else if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} says the moves it holds only over a link something proved the \
                     other end of, which this one isn't; ask on {here} itself"
                )),
            ))
        } else if !wanted.within() {
            Err((HOURS_PAST, wanted.past(&here)))
        } else if let Some(node) = self.node.clone() {
            if self.said_refused.moves.out.swap(true, Ordering::AcqRel) {
                Err((
                    IN_HAND,
                    format!(
                        "{here} answers one ask of the moves it holds at a time over a link, \
                         and one is with its node; ask again"
                    ),
                ))
            } else {
                Ok(node)
            }
        } else {
            Err((
                NO_NODE,
                format!("{here} runs beside no node to ask of the moves it holds"),
            ))
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.said_refused.moves.refused & reason == 0 {
                    self.said_refused.moves.refused |= reason;
                    said!(
                        "{} asked of the moves this machine holds, refused: {why}; said once \
                         a reason while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let (answering, out) = (self.answering.clone(), self.said_refused.moves.out.clone());
        let from = self.other.clone();
        tokio::spawn(async move {
            let reply = said_here(node, here, from, hours).await;
            out.store(false, Ordering::Release);
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
