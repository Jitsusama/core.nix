//! This machine's own sessions, said to the other end's ask: handed
//! to this machine's node, which says each cut to who it is, how it
//! stands, kinds and instants ([`crate::wire::SessionOn`]).
//!
//! A node is told another machine's sessions cut to what routing
//! reads, so what says whether one may be moved off its machine is
//! whole on that machine alone. Whatever would move one asks its own
//! node for it, over the link ([`Frame::Sessions`]), and this end
//! hands the ask to its own node and answers what the node says.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::client::Client;
use crate::link::declared_heard::Here;
use crate::link::starts::{self, Asks, Unsent};
use crate::link::{End, Frame};
use crate::store::Store;
use crate::wire::{OwnSessions, Reply, Request, Response, SessionsOn};

/// What a link whose other end never said it hands the ask on can't
/// do, in the words that follow "too old to".
pub(in crate::link) const CANNOT: &str = "answer of its own sessions";

/// What a link here that never said it carries the ask is handed
/// none of, in the words that follow "too old to carry".
pub(in crate::link) const AN_OLDER_LINK_CARRIES_NO: &str = "an ask of a machine's own sessions";

/// How a node from before the ask refuses it at its socket, by the
/// ask's name.
const UNREAD: &str = "unknown variant `SessionsOn`";

/// How long an ask of a machine's own sessions waits on its answer.
const ANSWERED_WITHIN: Duration = Duration::from_secs(30);

/// The most bytes an answer is written in, so a line of a link's is
/// bounded where it is made: [`SessionsOn::MOST`] records of the
/// longest a node says would pass it, and any a machine holds is far
/// under it.
const MOST_WRITTEN: usize = 512 * 1024;

/// What an end keeps, while its link stands, of the other end's asks
/// of this machine's own sessions.
#[derive(Debug, Default)]
pub(in crate::link) struct Asked {
    /// Whether one is with this machine's node now.
    out: Arc<AtomicBool>,
    /// Why it refused one, each reason a bit, kept so the log says
    /// each once: the other end chooses how often it asks.
    refused: u8,
}

/// Why an end refuses the other end's ask of its machine's own
/// sessions, each a bit of those it has said in its log while its
/// link stands ([`Asked`]): nothing proved the other end.
const UNPROVED: u8 = 1;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 2;

/// The other end is a worker, and this machine declares itself none.
const A_WORKERS: u8 = 4;

/// An ask the other end made before is with this machine's node yet.
const IN_HAND: u8 = 8;

/// The most characters of an error of the node's socket that an
/// answer says, so a refusal stays one line a reader takes in.
const ERROR_MOST: usize = 80;

/// `error` as an answer says it, [`ERROR_MOST`] characters of it.
fn short(error: &impl std::fmt::Display) -> String {
    error.to_string().chars().take(ERROR_MOST).collect()
}

/// Whether `why`, what came back for an ask of `machine`'s own
/// sessions, is this machine's node saying its link here never
/// said it carries one: the link runs apart from its node and is
/// from before the ask, so that machine was asked nothing.
#[must_use]
pub(crate) fn by_an_older_link(machine: &str, why: &str) -> bool {
    why == format!("{machine}'s link here is too old to carry {AN_OLDER_LINK_CARRIES_NO}")
}

/// Whether `why`, what came back for an ask of a machine's own
/// sessions, is this machine's end of the link saying the end
/// there never said it hands one on, so that machine was asked
/// nothing. An end there whose node didn't know the ask says so in
/// the answer's own shape ([`OwnSessions::OLDER`]).
#[must_use]
pub(crate) fn of_an_older_node(why: &str) -> bool {
    why.ends_with(&format!("'s mycelium is too old to {CANNOT}"))
}

/// The frame that asks the other end, as its ask numbered `ask`, of
/// its machine's own sessions.
pub(in crate::link) const fn asks(ask: u64) -> Frame {
    Frame::Sessions { ask }
}

impl Asks {
    /// Asks `machine`, through the link reaching it, of its own
    /// sessions ([`Frame::Sessions`]), waiting [`ANSWERED_WITHIN`]
    /// for its answer: [`Response::SessionsOn`], its node's own
    /// reading, or why that can't be said. Asked once: it is made of
    /// no second link where the first dropped it, since its asker
    /// reads a silence as nothing read.
    ///
    /// # Errors
    ///
    /// When `machine` answered nothing, and whether it was asked
    /// first.
    pub async fn sessions(&self, machine: &str) -> Result<Reply, Unsent> {
        let asked = starts::Asked::Sessions;
        self.send(machine, asked, Some(ANSWERED_WITHIN)).await
    }
}

/// Hands the other end's ask of this machine's own sessions to its
/// node at `node`, as an asker at its socket asks it of `here`, and
/// answers what the node says, held to one line of a link. A node
/// from before the ask is said in the answer's own shape
/// ([`OwnSessions::OLDER`]), so whoever asked reads it as it reads
/// an end from before it, by none of a refusal's words; one that
/// couldn't be reached, or went before it answered, is said so.
///
/// The node has [`ANSWERED_WITHIN`] to answer, the wait its asker
/// keeps: one that takes the ask and says nothing would else hold
/// the link's one ask in hand for as long as the link stands, and
/// every later ask would be refused for one that never ends.
async fn said_here(node: PathBuf, here: String) -> Reply {
    let machine = here.clone();
    let asking = tokio::task::spawn_blocking(move || {
        let mut client = Client::connect_within(&node, ANSWERED_WITHIN)?;
        client.ask(&Request::SessionsOn(SessionsOn { machine }))
    });
    let Ok(asked) = tokio::time::timeout(ANSWERED_WITHIN, asking).await else {
        return Err(format!(
            "{here}'s node took an ask of its own sessions and answered nothing in {} s, so \
             none is said; ask again",
            ANSWERED_WITHIN.as_secs()
        ));
    };
    match asked {
        Ok(Ok(Ok(Response::SessionsOn(sessions)))) => {
            let written = serde_json::to_string(&sessions).map_or(usize::MAX, |said| said.len());
            if written > MOST_WRITTEN {
                return Err(format!(
                    "{here}'s answer of its own sessions is past what a link answers in one \
                     line, so none of it is said"
                ));
            }
            Ok(Response::SessionsOn(sessions))
        }
        Ok(Ok(Ok(_))) => Err(format!(
            "{here}'s node answered an ask of its own sessions with an answer to something \
             else, so none of it is said"
        )),
        Ok(Ok(Err(why))) if why.contains(UNREAD) => Ok(Response::SessionsOn(OwnSessions::OLDER)),
        Ok(Ok(Err(why))) => Err(why),
        Ok(Err(error)) => Err(format!(
            "{here}'s node couldn't be asked, or went before it answered, so nothing is said \
             of its sessions: {}",
            short(&error)
        )),
        Err(error) => Err(format!(
            "{here}'s node was asked and the ask stopped, so nothing is said of its sessions: \
             {}",
            short(&error)
        )),
    }
}

impl<S: Store> End<S> {
    /// Hands the other end's ask, numbered `ask`, of this machine's
    /// own sessions to this machine's node, and answers what the
    /// node says.
    ///
    /// It is handed on only where something proved which machine the
    /// other end is ([`Self::proved`]), as an ask how sessions stand
    /// here is ([`Self::stands`]): what a session here has standing
    /// to the person, and whether they are at it, is said only to a
    /// machine that is the one it says. Nor is it handed on for an
    /// end heard as a worker ([`Self::hears_a_worker`]) unless this
    /// machine declares itself one: a worker reads the sessions of a
    /// machine that is none by what its link tells it already, and
    /// nothing a worker runs asks such a machine for more, so only
    /// a worker answers a worker beside it. And one is with the node
    /// at a time over a link, since each answer is the node's whole
    /// listing and the other end chooses how often it asks. A
    /// refusal is said in this end's own words, and the log says
    /// each reason once while the link stands.
    pub(in crate::link) fn sessions_here(&mut self, ask: u64) {
        let here = self.here.clone();
        let node = if self.hears_a_worker() && self.homed.here != Here::Worker {
            Err((
                A_WORKERS,
                format!(
                    "{here} says of its own sessions to a worker only where it declares \
                     itself one; ask on {here} itself"
                ),
            ))
        } else if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} says of its own sessions only over a link something proved the \
                     other end of, which this one isn't"
                )),
            ))
        } else if let Some(node) = self.node.clone() {
            if self.sessions_asked.out.swap(true, Ordering::AcqRel) {
                Err((
                    IN_HAND,
                    format!(
                        "{here} answers one ask of its own sessions at a time over a link, \
                         and one is with its node; ask again"
                    ),
                ))
            } else {
                Ok(node)
            }
        } else {
            Err((
                NO_NODE,
                format!("{here} runs beside no node to ask of its own sessions"),
            ))
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.sessions_asked.refused & reason == 0 {
                    self.sessions_asked.refused |= reason;
                    said!(
                        "{} asked of this machine's own sessions, refused: {why}; said once a \
                         reason while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let (answering, out) = (self.answering.clone(), self.sessions_asked.out.clone());
        tokio::spawn(async move {
            let reply = said_here(node, here).await;
            out.store(false, Ordering::Release);
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
