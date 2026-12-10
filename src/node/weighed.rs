//! The room a carry goes to, asked before the seat is told anything.
//!
//! On 10 December 2026 a seat on one room was carried to a room
//! beside it whose launcher took no arrival. The seat was told, wrote
//! its handover and ended where it ran; the start that was to bring
//! it back ran as any fenced command there and started no session.
//! Every step before the telling had judged the carry by what the
//! leaving room knew of the other, and nothing had asked that room.
//!
//! So a room's node carrying a seat to a room beside asks two things
//! first, with the seat still running and nothing kept:
//!
//! - what the room it goes to declares of itself: that its launcher
//!   makes an arrival a session there (`arrives_fenced`). A room
//!   that doesn't say so is no room to carry a seat to. Only the
//!   room knows it, and no ask of its node could find it out.
//! - the room's own end of the link between them, once
//!   ([`crate::link::starts::Asks::weigh`]): whether it would let
//!   the arrival this carry will ask, judged there by the steps the
//!   arrival itself is judged by, with nothing marked, handed on or
//!   started.
//!
//! Anything but a yes refuses the carry here, saying why: a no in
//! the other room's words, a silence past the ask's bound, a link
//! that is down or too old to carry the ask. It is asked once and
//! never again of itself: a carry asked anew asks anew.
//!
//! What it can't foresee: a launcher that starts the arrival and
//! dies, a node that refuses to place the start when it comes, or a
//! mark that can't be made then. Those leave the seat ended with its
//! arrival failed, which the node of the room it left mends by what
//! the other room's node answers after ([`super::unbegun`]).
//!
//! The person's own carry of a seat between two rooms is held to the
//! first of these alone ([`Shared::arrives_beside`]): the machine
//! that made both tells the room it goes to of that carry as it asks
//! it here, over another link than the one this room would ask on,
//! so an ask made here could come before that word and be refused
//! for want of it.

use super::Shared;
use crate::carry::{Done, Ordered, easing};
use crate::record::Session;
use crate::store::Store;
use crate::wire::Response;

impl<S: Store> Shared<S> {
    /// Whether `to` is a room beside this one, itself a room: this
    /// machine keeps the machine that made it, and that machine named
    /// `to` a room beside, which is neither this machine nor that
    /// one. A machine nothing is kept as having made is no room, and
    /// has none beside it.
    ///
    /// # Errors
    ///
    /// What couldn't be read, where the record of which machine made
    /// this one or of the rooms it named can't be: a machine this
    /// one can't tell from a room beside is never taken for none,
    /// since that let a carry to it go unasked. Where the record of
    /// its maker is what can't be read, that is every machine, the
    /// one that made it among them, since it can't tell which that
    /// is. A record of its maker that is there and names no machine
    /// is one it can't read, as the rooms' record reads it
    /// ([`crate::share::exchange::Places::sibling_named`]); an empty
    /// one is none kept.
    pub(super) fn is_a_room_beside(&self, to: &str) -> Result<bool, String> {
        let Some(shares) = &self.shares else {
            return Ok(false);
        };
        let maker = shares
            .maker()
            .map_err(|error| format!("made-by: {error}"))?;
        if to == self.machine || maker.as_deref() == Some(to) {
            return Ok(false);
        }
        // With no maker kept this names no machine, having said
        // first where the maker's record is one it can't read.
        (shares.sibling_named(to)).map_err(|error| error.to_string())
    }

    /// What refuses a carry of the session by `address` to `to`
    /// where whether `to` is a room beside this one can't be told,
    /// `unread` being what couldn't be read
    /// ([`Self::is_a_room_beside`]), after `opening`, which says the
    /// carry isn't made.
    pub(super) fn beside_unread(opening: &str, to: &str, unread: &str) -> String {
        let to = to.escape_debug();
        // An error's words, laid on one line.
        let unread = crate::forage::one_line(unread);
        format!(
            "{opening}whether {to} is a room beside this one couldn't be read, so {to} \
             couldn't be asked first whether it would let its arrival: {unread}"
        )
    }

    /// Why a look carries no seat by `address` to `to`, by what its
    /// carry would be refused for before `to` is asked anything:
    /// whether `to` is a room beside this one couldn't be read
    /// (`beside`, as [`Self::is_a_room_beside`] answered), or it is
    /// one that doesn't declare that its launcher makes an arrival a
    /// session (`arrives`, [`Self::arrives_beside`]). None where the
    /// carry would go on to its ask, or to no ask.
    pub(super) fn unasked_beside(
        &self,
        (to, arrives): (&str, bool),
        address: &str,
        beside: &Result<bool, String>,
    ) -> Option<String> {
        match beside {
            Err(unread) => {
                let (address, to_said) = (address.escape_debug(), to.escape_debug());
                let opening = format!("{address} isn't carried to {to_said}: ");
                Some(Self::beside_unread(&opening, to, unread))
            }
            Ok(true) if !arrives => self.arrives_beside(to, address).err(),
            Ok(_) => None,
        }
    }

    /// Refuses a carry of the session by `address` to `to`, a room
    /// beside this one ([`Self::is_a_room_beside`]), where `to`
    /// doesn't declare that its launcher makes an arrival a session:
    /// what it declares was never heard here, or says no such thing.
    ///
    /// # Errors
    ///
    /// Why the carry isn't made, for whoever asked it.
    pub(super) fn arrives_beside(&self, to: &str, address: &str) -> Result<(), String> {
        let there = self
            .as_carried(self.others())
            .into_iter()
            .find(|machine| machine.name == to);
        let declares = there
            .as_ref()
            .and_then(|machine| machine.declared.as_ref())
            .is_some_and(|declared| !declared.arrives_fenced.is_none());
        if declares {
            return Ok(());
        }
        let (address, to) = (address.escape_debug(), to.escape_debug());
        Err(format!(
            "{address} isn't carried to {to}: {to}, a room beside this one, doesn't say that \
             its launcher makes an arrival a session (`arrives_fenced` in what it declares), \
             so a seat carried there would end here and start nowhere"
        ))
    }

    /// Asks `to` whether it would take `target`, standing here by
    /// `address`, carried there in `quest` as ordered by `by` for
    /// `why`, before anything is kept or told: nothing where `to` is
    /// no room beside this one, and else what `to` declares
    /// ([`Self::arrives_beside`]) and then its end of the link, once,
    /// with the start the carry would ask once the seat has left.
    ///
    /// # Errors
    ///
    /// Why the carry isn't made: whether `to` is a room beside
    /// couldn't be read, or `to` doesn't declare it, would not let
    /// the arrival, or didn't answer.
    pub(super) async fn weighed_there(
        &self,
        target: &Session,
        address: &str,
        (quest, to): (&str, &str),
        (by, why): (&str, &str),
    ) -> Result<(), String> {
        let beside = self.is_a_room_beside(to).map_err(|unread| {
            let opening = format!(
                "{} isn't carried to {}, and still runs here: ",
                address.escape_debug(),
                to.escape_debug()
            );
            Self::beside_unread(&opening, to, &unread)
        })?;
        if !beside {
            return Ok(());
        }
        self.arrives_beside(to, address)?;
        let one = Done {
            session: easing::id(target).to_owned(),
            started_before: None,
        };
        let ordered = Ordered {
            by: by.to_owned(),
            why: why.to_owned(),
        };
        let start = crate::carry::arriving(quest, &self.machine, to, &one, Some(&ordered));
        let unlet = match self.asks.weigh(to, start).await {
            Ok(Ok(Response::Weighed)) => return Ok(()),
            Ok(Ok(other)) => format!("it answered {other:?}, which is no yes"),
            Ok(Err(why)) => why,
            Err(unsent) => unsent.why,
        };
        // Another machine's words, or the link's of it: laid on one
        // line, with nothing in them that turns it backwards.
        let unlet = crate::forage::one_line(&unlet);
        let (address, to) = (address.escape_debug(), to.escape_debug());
        Err(format!(
            "{address} isn't carried to {to}, and still runs here: {to} was asked first \
             whether it would let its arrival, and didn't say it would: {unlet}"
        ))
    }
}
