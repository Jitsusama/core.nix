//! What a node says on a carry's arrival it relays, and what the node
//! that arrival is relayed to keeps of it: the starter the session
//! left with, and that the relaying node kept the carry.
//!
//! Whoever asks a start chooses its words, so a start shaped as an
//! arrival says nothing of whether the machine it names gave the
//! session up. That machine's node knows: it kept the carry the start
//! is the arrival of, or it did not. It says so on the start it
//! relays, in place of anything its asker said there, and the node the
//! start lands on keeps that word only as it keeps a starter said: of
//! that machine's arrival, word for word, relayed over a link a key
//! proved and asked by the end holding its claim on that machine.
//!
//! The lines the session took where it left ([`Start::settled`]) go
//! by the same two hands: said by the node that carries the session
//! on, off its own record, of an arrival that lands it parked and
//! no other start, and kept where that arrival lands by the proof
//! the carry's word is kept by.

use super::super::{Shared, link_end};
use crate::store::Store;
use crate::wire::{ArrivalKept, By, Maker, Start};

impl<S: Store> Shared<S> {
    /// The cell `from`'s node `said` the session `asked` carries left
    /// it started by ([`Start::starter`]), where this node keeps
    /// that word: `ends` says a link's key proved the relay and the
    /// end holding this node's claim on `from` asked it, where
    /// sessions run apart from the node ([`Self::relays_as_end_of`]),
    /// and `asked` is, word for word, the arrival of a session a
    /// carry brings from `from` ([`Self::carried_back`]), which the
    /// quest's own trees are not. Whatever reads the book takes the
    /// word as that session's starter here, so any other asker,
    /// which could say it of any session, is heard of none.
    pub(in crate::node) fn starter_relayed(
        (from, ends): (&str, bool),
        said: Option<Maker>,
        asked: &Start,
    ) -> Option<String> {
        let Some(Maker::Cell(cell)) = said else {
            return None;
        };
        (ends && Self::arrives_from(from, asked)).then_some(cell)
    }

    /// Whether `asked` is, word for word, the arrival of a session a
    /// carry brings from `from`, and no start only shaped as one.
    fn arrives_from(from: &str, asked: &Start) -> bool {
        Self::carried_back(from, asked).is_some() && crate::carry::arrives(&asked.command).is_some()
    }

    /// Whether the book's line of `asked`, a start asked by one
    /// judged `by`, says the node that relayed it kept the carry it
    /// is the arrival of ([`Start::arrival_kept`]), with `asked` left
    /// saying what this node says of that to whichever machine takes
    /// it. Of a start asked here that is this node's own reading
    /// ([`Self::arrival_kept`]), whatever its asker said there, and
    /// its line says nothing: no node relayed it. Of one `relayed`
    /// here it is what the relaying node said, kept by the proof
    /// [`Self::starter_relayed`] keeps a starter by, so a word this
    /// node doesn't keep goes no further either.
    pub(in crate::node) fn arrival_kept_said(
        &self,
        by: By,
        asked: &mut Start,
        relayed: Option<(&str, bool)>,
    ) -> ArrivalKept {
        let said = std::mem::take(&mut asked.arrival_kept).said();
        // Whatever an asker said there: the word is a node's alone.
        let settled = std::mem::take(&mut asked.settled);
        let lands = |asked: &Start| {
            let lands = crate::carry::parked_arrival(&asked.command)?;
            Some(lands.arrives.session.to_owned())
        };
        let Some((from, ends)) = relayed else {
            asked.arrival_kept = self.arrival_kept(by, asked).is_some().into();
            // Said only by a carry this node carries on, which asks
            // on a thread of its own, so the look this waits on
            // holds up no other ask.
            if asked.arrival_kept.said()
                && self.carry_starts.is_some()
                && let Some(session) = lands(asked)
            {
                asked.settled = self.settled_for(&session);
            }
            return ArrivalKept::Unsaid;
        };
        asked.arrival_kept = (said && ends && Self::arrives_from(from, asked)).into();
        if asked.arrival_kept.said()
            && let Some(session) = lands(asked)
            && self.lands_parked_here()
        {
            self.rouse_carried(&session, &settled);
        }
        asked.arrival_kept
    }

    /// Whether this machine declares that its launcher lands a
    /// carried session parked ([`crate::declared::lands_parked`]):
    /// the word a node that sends one here judged by, so a machine
    /// that never said it keeps nothing said of such a landing.
    fn lands_parked_here(&self) -> bool {
        crate::declared::lands_parked(crate::declared::kept(&self.declared).as_ref())
    }

    /// Whether a relay from `from` taken as the person's has the
    /// proof a word of its node is kept by: a link's key `proven`
    /// proved it, and the end holding this node's claim on `from`
    /// asked it ([`Self::relays_as_end_of`]), as an agent's relay is
    /// held to ([`Self::relayed_as_an_agents`]).
    pub(in crate::node) async fn persons_relay_ends(
        &self,
        (from, proven): (&str, bool),
        claims: &[String],
    ) -> bool {
        let (client, began) = (self.client, self.client_started);
        let speaks =
            link_end::no_links_end_because(client, began, claims, &self.processes).is_none();
        proven && speaks && self.relays_as_end_of(from, claims).await
    }

    /// As [`Self::arrival_kept_said`] says of a relay, of one relayed
    /// from `from` and taken as the person's: kept by the proof the
    /// starter such a relay says is ([`Self::persons_relay_ends`]).
    /// The claim is read only where the start says its carry was
    /// kept.
    pub(in crate::node) async fn persons_relay_arrival_kept(
        &self,
        relay: (&str, bool),
        claims: &[String],
        asked: &mut Start,
    ) -> ArrivalKept {
        if asked.arrival_kept.unsaid() {
            return ArrivalKept::Unsaid;
        }
        let ends = self.persons_relay_ends(relay, claims).await;
        self.arrival_kept_said(By::Person, asked, Some((relay.0, ends)))
    }
}
