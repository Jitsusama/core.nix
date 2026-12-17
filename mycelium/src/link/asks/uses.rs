//! What sessions use on this machine: the other end's ask, handed
//! to this machine's node; and that ask as this machine's node makes
//! it of another.
//!
//! A node says what a hold's scope uses of its own sessions alone,
//! in its list of them ([`crate::hold::uses`]): a figure that moves
//! at each reading rides no presence, no watch and no record. So
//! whatever draws what a session on another machine uses has its
//! node ask that machine over their link ([`Frame::Uses`]), only
//! when it is asked, and this end hands the ask to its own node,
//! which answers from its own holds
//! ([`crate::wire::Request::UsesOn`], named this machine).

use std::path::PathBuf;

use crate::client::Client;
use crate::link::starts::{ANSWERED_WITHIN, Asked, Asks, Unsent, waited};
use crate::link::{End, Frame};
use crate::store::Store;
use crate::wire::{Reply, Request, Stands, UsesOn};

/// Why an end refuses the other end's ask what sessions use, each a
/// bit of those it has said in its log while its link stands, kept
/// beside those of an ask how sessions stand
/// (`SaidRefused::stands`), whose bits are below these: nothing
/// proved the other end.
const UNPROVED: u8 = 8;

/// This end runs beside no node to hand the ask to.
const NO_NODE: u8 = 16;

/// The ask names more sessions than a node answers of, or one past
/// its bound ([`Stands::named_within`]).
const NAMED_PAST: u8 = 32;

/// The frame that asks the other end, as its ask numbered `ask`,
/// what each of `sessions` uses there, by its id.
pub(in crate::link) fn asks(ask: u64, sessions: Vec<String>) -> Frame {
    Frame::Uses { ask, sessions }
}

/// Hands the other end's ask what each of `sessions` uses to the
/// node of this machine, `here`, at `node`, as an asker at its
/// socket asks it of this machine's own, and answers what the node
/// says. A node that couldn't be reached, or went before it
/// answered, is said so: neither says what a session uses.
async fn handed(node: PathBuf, here: String, sessions: Vec<String>) -> Reply {
    let asked = tokio::task::spawn_blocking(move || {
        let on = UsesOn {
            machine: here,
            sessions,
        };
        Client::connect(&node)?.ask(&Request::UsesOn(on))
    })
    .await;
    match asked {
        Ok(Ok(reply)) => reply,
        Ok(Err(error)) => Err(format!(
            "its node couldn't be asked, or went before it answered, so nothing is known of \
             what the sessions use: {error}"
        )),
        Err(error) => Err(format!(
            "the ask of its node stopped, so nothing is known of what the sessions use: {error}"
        )),
    }
}

impl Asks {
    /// Asks `machine`, through the link that reaches it now, what
    /// each of `sessions` uses there, by its id ([`Frame::Uses`]),
    /// waiting [`ANSWERED_WITHIN`] for its answer:
    /// [`crate::wire::Response::Uses`], its node's own reading, or
    /// why that can't be said. It dials no machine and waits for no
    /// link: whoever asks draws a figure that is read again in
    /// seconds, and sees a machine unreached. Asked once, of no
    /// second link.
    ///
    /// # Errors
    ///
    /// Where no link reaches `machine` now, or the one that did let
    /// the ask go unanswered.
    pub async fn uses(&self, machine: &str, sessions: Vec<String>) -> Result<Reply, Unsent> {
        // Said so no way takes a rest of it until this is answered.
        let _asked = self.at_rest().asked_of(machine);
        let asked = Asked::Uses { sessions };
        let (_, answered) = self.put(machine, asked, Some(ANSWERED_WITHIN))?;
        let answered = waited(machine, Some(ANSWERED_WITHIN), answered).await?;
        answered.ok_or_else(|| Unsent {
            why: format!("the link to {machine} dropped before it answered"),
            sent: true,
        })
    }
}

impl<S: Store> End<S> {
    /// Hands the other end's ask, numbered `ask`, what each of
    /// `sessions` uses here, to this machine's node, and answers
    /// what the node says: of this machine's sessions that a hold
    /// of their own keeps alone, the rest left out.
    ///
    /// It is handed on as an ask how sessions stand is
    /// ([`Self::stands`]): only where something proved which
    /// machine the other end is ([`Self::proved`]), so what a
    /// session uses here is said only to a machine that is the one
    /// it says, and only where it names no more than a node answers
    /// of ([`Stands::named_within`]). A refusal is said in this
    /// end's own words and names nothing the asker chose but its
    /// machine, and the log says each reason once while the link
    /// stands, since the other end chooses how often it asks.
    pub(in crate::link) fn uses(&mut self, ask: u64, sessions: Vec<String>) {
        let here = &self.here;
        let node = if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} says what sessions use here only over a link something proved the \
                     other end of, which this one isn't"
                )),
            ))
        } else if !Stands::named_within(&sessions) {
            Err((
                NAMED_PAST,
                format!(
                    "{here} takes no ask what sessions use that names more than {} of them or \
                     one past {} bytes",
                    Stands::MOST,
                    Stands::ID_MOST
                ),
            ))
        } else {
            (self.node.clone()).ok_or_else(|| {
                (
                    NO_NODE,
                    format!("{here} runs beside no node to ask what sessions use"),
                )
            })
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.said_refused.stands & reason == 0 {
                    self.said_refused.stands |= reason;
                    said!(
                        "{} asked what sessions use here, refused: {why}; said once a reason \
                         while this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let (answering, here) = (self.answering.clone(), self.here.clone());
        tokio::spawn(async move {
            let reply = handed(node, here, sessions).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
