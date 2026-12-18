//! A carried session's scratch parts sent by the bulk road, as a
//! carry asks this machine's node at its socket: the send taken and
//! begun ([`crate::wire::Request::BulkSend`]), how each part fared
//! ([`crate::wire::Request::BulkFared`]), and what dials each stream
//! ([`Dialling`]). The parts of a pass ahead of any carry are asked
//! and sent the same way, by an ask that says which pass. And, of
//! parts that landed on this machine, their session's scratch laid
//! as the last lands ([`landed`]).
//!
//! The carry's own process holds no way out and no turn among the
//! node's dials, and its send must be counted among what this
//! machine holds: all three are the node's, so the node sends. What
//! is sent is never the asker's to say. The parts are those the done
//! file this machine holds of the session names, and they go only
//! where the carry of that done file is marked as going, the word
//! the share sends a worker its files on, so an ask here reaches no
//! machine the handover was not bound for already
//! ([`crate::bulk::sends`]); a pass's are those the session's ahead
//! file names, and go only where the mark beside it in the handover
//! binds that file, as a carry's mark binds its done file
//! ([`crate::bulk::ahead`]).
//!
//! A stream to a machine is asked over a way this node keeps whose
//! machine said that name over it this run ([`given::Ways::bulk_to`]).
//! Each dial waits its turn among the node's dials, as a link's does,
//! and gives it on as the landing end first answers: from then it is
//! a login that stood, counted against its machine and among the
//! dials out unheard no longer, and it is one in flight no more once
//! its stream ends. A far end that says nothing holds the turn no
//! longer than a link's dial does ([`refused::Bringing::silent`]):
//! it is given on then, and the dial counts on as one out unheard
//! until its stream answers or ends.

use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::{Shared, given};
use crate::bulk::dialled::Stream;
use crate::bulk::ground::Machine;
use crate::bulk::resumed::{Dialled, Dials, Undialled};
use crate::bulk::sends::Of;
use crate::bulk::unsent;
use crate::link::budget::Flight;
use crate::link::dial::bulk::Asked;
use crate::link::refused;
use crate::store::Store;
use crate::wire::{BulkAsked, BulkFared, Request, Response};

#[path = "bulk_landed.rs"]
mod landed;

/// What the node's plain answer says of the two bulk asks, each
/// answered where a request that waits is.
pub(super) const ANSWERED_BY: &str = "a bulk ask is answered by `bulk_asked`";

/// What it says of the word of a landing, answered there too.
pub(super) const LANDED_BY: &str = "a landing's word is answered by `bulk_asked`";

/// What dials a send's streams to one machine for this node.
pub(super) struct Dialling {
    /// The ways in the node keeps.
    pub(super) ways: Arc<given::Ways>,
    /// The turns its dials take.
    pub(super) bringing: refused::Bringing,
    /// The realm the stream is asked into.
    pub(super) realm: String,
    /// The machine sent to, by the name its link said.
    pub(super) to: String,
    /// What runs the words a way gives for a stream: SSH, or what a
    /// case names in its place.
    pub(super) through: fn(&Asked) -> io::Result<Stream>,
}

impl Dialling {
    /// The stream to ask of the machine, or why none is dialled.
    fn asked(&self) -> Result<Asked, Undialled> {
        match self.ways.bulk_to(&self.to, &self.realm) {
            None => Err(Undialled::NoWay),
            Some(Err(unborne)) => Err(Undialled::Unborne(unborne)),
            Some(Ok(asked)) => Ok(asked),
        }
    }
}

impl Dials for Dialling {
    async fn dial(&self) -> Result<Dialled, Undialled> {
        // Before a turn is waited for: what no way carries takes none.
        let asked = self.asked()?;
        let described = format!("the bulk stream to {}", asked.destination);
        let flight = self.bringing.turn(&self.to, &described).await;
        // And again once it has come, by the ways kept then: the wait
        // may have outlasted the way.
        let asked = self.asked()?;
        let stream =
            (self.through)(&asked).map_err(|error| Undialled::Failed(error.to_string()))?;
        let flight = Arc::new(Mutex::new(flight));
        // A machine that takes no connection, or says nothing over
        // one, would hold its turn for as long as its system waits:
        // four such would stall every link's dial. So the turn is
        // given on as a link's is, the stream kept; nothing is held
        // here past the stream, which drops the turn itself.
        let (unanswered, silent) = (Arc::downgrade(&flight), self.bringing.silent());
        tokio::spawn(async move {
            // What a far end that says nothing holds its turn for.
            tokio::time::sleep(silent).await;
            if let Some(flight) = unanswered.upgrade() {
                held(&flight).gives_on();
            }
        });
        Ok(Dialled::over(stream, move || held(&flight).answered()))
    }
}

/// The turn `flight` keeps, whoever held it last.
fn held(flight: &Mutex<Flight>) -> MutexGuard<'_, Flight> {
    flight.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<S: Store> Shared<S> {
    /// Answers a bulk ask at this node's socket: a send taken, how
    /// the parts of one fared, or a landing's lay taken in hand.
    ///
    /// # Errors
    ///
    /// The words a send isn't taken in ([`crate::bulk::sends::Sends::take`]),
    /// that this node holds no send asked after, or that it asks no
    /// lay in.
    pub(super) async fn bulk_asked(&self, asked: Request) -> Result<Response, String> {
        if let Request::BulkSend(of) | Request::BulkFared(of) = &asked
            && !of.bounded()
        {
            return Err(unsent::no_send_said(&self.machine));
        }
        let fared = match asked {
            Request::BulkSend(asked) => self.bulk_send(asked).await?,
            Request::BulkFared(asked) => self.bulk_fared(asked)?,
            Request::BulkLanded(asked) => return self.bulk_landed(asked).await,
            other => return Err(format!("{other:?} is no bulk ask")),
        };
        let parts = fared.into_iter().map(Into::into).collect();
        Ok(Response::BulkFared(BulkFared { parts }))
    }

    /// Takes the send `asked`, from the scratch this node shares:
    /// what its sessions' harness left under the name this machine
    /// goes by in the realm, which names their handover.
    async fn bulk_send(
        &self,
        asked: BulkAsked,
    ) -> Result<Vec<crate::bulk::sending::Fared>, String> {
        let keeps = self.keeps()?;
        let Some(shares) = keeps.shares else {
            return Err(unsent::shares_none(&self.machine));
        };
        let ground = Machine {
            here: self.machine.clone(),
            scratch: shares.scratch,
            state: keeps.state,
        };
        let dials = Dialling {
            ways: Arc::clone(&self.run.ways),
            bringing: self.bringing.clone(),
            realm: self.realm.clone(),
            to: asked.to.clone(),
            through: Stream::dialled,
        };
        let sends = Arc::clone(&self.run.sends);
        sends
            .take(ground, self.held.clone(), of(asked), dials)
            .await
    }

    /// How the parts of the send `asked` after fared.
    fn bulk_fared(&self, asked: BulkAsked) -> Result<Vec<crate::bulk::sending::Fared>, String> {
        let (session, to) = (asked.session.clone(), asked.to.clone());
        let fared = self.run.sends.fared(&of(asked));
        fared.ok_or_else(|| unsent::none_asked(&self.machine, &session, &to))
    }
}

/// The send `asked` names: a carry's, or the pass ahead it says.
fn of(asked: BulkAsked) -> Of {
    Of {
        quest: asked.quest,
        session: asked.session,
        to: asked.to,
        pass: asked.pass,
    }
}
