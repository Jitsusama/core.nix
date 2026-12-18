//! A session its node packed, whose carry failed at a step by which
//! its start may have been asked: what the node does of the copy it
//! holds here, by what the machine the carry went to answers.
//!
//! Such a carry brings nothing back as it fails, since a session may
//! have begun where it went, so the parked hold here stays claimed
//! and starts nothing. It is asked after as every such carry is, and
//! the claim is why it is: its session stands here, in that hold,
//! only as the copy the carry left. Three answers end the waiting.
//! That none began brings the session back by the road every such
//! carry is brought back by, which lifts the claim and starts no pi.
//! That a hold there is parked and is the arrival's or names it,
//! where that hold is the one this carry's start was answered with,
//! says the session landed and rests there: the copy here is ended
//! as a carry that went through ends it ([`Shared::claim_ended`]).
//! Any other answer, a hold that runs there or another hold parked
//! there among them, leaves the copy claimed, and the carry is
//! asked after again.
//!
//! The hold is read out of the answer's own words, so the two that
//! word it and read it are here together: [`held_no`] and
//! [`parked_in`]. Words that don't read so name no hold.

use super::super::Shared;
use crate::carry::{HOLD_PARKED, HOLD_RUNS, kept};
use crate::hold::holder::claimed;
use crate::store::Store;

/// How the no of a hold opens, before the hold's id.
const NAMES: &str = "the hold ";

/// What follows the hold's id, before how the hold stands.
const HERE: &str = " here, ";

/// The no a node answers of the hold `id` here, which is an
/// arrival's or names its session: `parked` where its holder is,
/// and else as one that runs.
pub(super) fn held_no(id: &str, parked: bool) -> String {
    let how = if parked { HOLD_PARKED } else { HOLD_RUNS };
    format!("{NAMES}{}{HERE}{how}", id.escape_debug())
}

/// The hold a no names as parked where it was said, as [`held_no`]
/// words it, whatever the node that said it put before: nothing
/// where the no ends otherwise or names nothing that reads as a
/// hold's id.
pub(super) fn parked_in(no: &str) -> Option<&str> {
    let named = no.strip_suffix(HOLD_PARKED)?.strip_suffix(HERE)?;
    let (_, id) = named.rsplit_once(NAMES)?;
    crate::hold::is_an_id(id).then_some(id)
}

impl<S: Store> Shared<S> {
    /// Whether the session of `carry` rests here in a hold claimed
    /// for this very carry.
    pub(super) fn claimed_by(&self, carry: &kept::Kept) -> bool {
        let hold = self.claimed_for(carry.said("session"));
        let claim = hold.and_then(|hold| claimed::laid(&self.held, &hold));
        claim.is_some_and(|claim| claim.carry == carry.id)
    }

    /// Whether another machine says the session of `carry` lives.
    /// One that does began somewhere, so a yes that none began where
    /// its carry went brings back no copy claimed here.
    pub(super) fn lives_away(&self, carry: &kept::Kept) -> bool {
        let session = carry.said("session");
        let sessions = self.lock().state.sessions();
        let mut each = sessions.iter();
        each.any(|one| one.id == session && super::stands(one) && one.machine != self.machine)
    }

    /// Ends the copy of `carry`'s session claimed here, where `no`,
    /// what the machine it went to answered, says the hold this
    /// carry's start was answered with is parked there (the module's
    /// opening); whether it did.
    pub(super) async fn landed_parked(&self, carry: &kept::Kept, no: &str) -> bool {
        let there = carry.said(kept::THERE);
        if there.is_empty() || parked_in(no) != Some(there) || !self.claimed_by(carry) {
            return false;
        }
        said!(
            "{}, whose carry to {} failed at its {} step, rests parked there in the hold \
             its start was answered with, {there}, as that machine's node says, so the \
             copy claimed here is ended",
            carry.said("address").escape_debug(),
            carry.said("to").escape_debug(),
            kept::failed_at(carry).unwrap_or("answer")
        );
        // No time of the park is the node's own to hand (599dcd5a).
        self.claim_ended(carry, None).await;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{held_no, parked_in};

    // The node that asks reads the hold out of a sentence the node
    // that answers wrote, each of a build of its own. So the two are
    // held to each other here: what one writes of a parked hold the
    // other reads that hold from, behind whatever opened the no, and
    // from nothing else.
    #[test]
    fn the_hold_a_no_says_is_parked_is_read_from_those_words_alone() {
        let parked = format!(
            "tern can't say that arrival began no session: {}",
            held_no("0a1b2c3d", true)
        );
        assert_eq!(
            parked_in(&parked),
            Some("0a1b2c3d"),
            "a parked hold's no names its hold: {parked}"
        );
        let runs = held_no("0a1b2c3d", false);
        assert_eq!(
            parked_in(&runs),
            None,
            "a hold that runs is none parked: {runs}"
        );
        for other in [
            "a start of it is in hand here",
            "the hold  here, parked, is its arrival's or names it",
            "the hold ../0a1b here, parked, is its arrival's or names it",
            "0a1b2c3d here, parked, is its arrival's or names it",
            "the hold 0a1b2c3d here, parked, is its arrival's or names it, said otherwise",
        ] {
            assert_eq!(
                parked_in(other),
                None,
                "words that don't read name no hold: {other}"
            );
        }
    }
}
