//! Whether Nix's garbage is to be listed again, generations having
//! expired or a batch having found its listing stale, and how soon.

use super::Guard;
use crate::band::Band;

/// How soon another listing is asked for: the soonest last, so `max`
/// keeps the sooner of two asks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Ask {
    #[default]
    No,
    /// Once the last listing has rested.
    AfterRest,
    /// Once the listing under way is kept, with no rest, though still
    /// once the machine has room: generations expired while it ran, so
    /// it may have called what they kept alive. On 7 December the next
    /// rested while a pass reached with the first, freed nothing and
    /// rested the store six hours.
    Unrested,
}

/// How many listings in a row may begin unrested. A store that goes
/// from healthy to filling while its listing runs expires routine
/// generations in the step that begins that listing, and young ones,
/// which only a filling store's pass takes, in the step that begins
/// the next: each began before what those kept was garbage, so each
/// brings the next unrested. No band brings a third, nearly full
/// owing no rest anyway, and any account may ask for a pass that
/// expires, a profile's owner dating its links, so without an end
/// each listing could bring the next, a core held throughout.
const UNRESTED_IN_A_ROW: u8 = 2;

/// The ask for another listing, and how many listings in a row went
/// unrested for one.
#[derive(Default)]
pub(super) struct Relist {
    ask: Ask,
    /// How many listings in a row, the one last begun included,
    /// skipped the last one's rest for an ask.
    unrested: u8,
}

impl Relist {
    /// Has the store listed again once generations expired, what they
    /// kept being garbage no listing holds, one under way perhaps
    /// included: `listing` says whether one is. One under way that
    /// was the last of `UNRESTED_IN_A_ROW` brings the next after its
    /// rest where the store `owes_rest` at all, and this says so the
    /// first time it holds one to that.
    pub(super) fn expired(&mut self, listing: bool, owes_rest: bool) -> bool {
        let held = listing && owes_rest && self.unrested >= UNRESTED_IN_A_ROW;
        let how = if listing && !held {
            Ask::Unrested
        } else {
            Ask::AfterRest
        };
        let first = self.ask == Ask::No;
        self.ask = self.ask.max(how);
        held && first
    }

    /// Has the store listed again once a batch found its listing stale,
    /// a `listing` under way being new enough.
    pub(super) fn stale(&mut self, listing: bool) {
        if !listing {
            self.ask = self.ask.max(Ask::AfterRest);
        }
    }

    /// Whether another listing is asked for.
    pub(super) fn asked(&self) -> bool {
        self.ask != Ask::No
    }

    /// Whether the listing asked for owes the last one no rest.
    pub(super) fn owes_no_rest(&self) -> bool {
        self.ask == Ask::Unrested
    }

    /// Notes a listing beginning, which answers the ask, and says
    /// whether it skipped a rest for it: `waited` is whether the last
    /// listing's rest was out anyway, which skips none.
    pub(super) fn begun(&mut self, waited: bool) -> bool {
        let unrested = self.ask == Ask::Unrested && !waited;
        // A nearly full store's row has no end, so its count has one.
        self.unrested = if unrested {
            self.unrested.saturating_add(1)
        } else {
            0
        };
        self.ask = Ask::No;
        unrested
    }
}

impl Guard {
    /// Has the store listed again once generations expired, and says
    /// when the listing under way, the last that may go unrested, holds
    /// the next to its rest. Nearly full no listing owes one, so none
    /// is held to it and nothing is said.
    pub(super) fn relist_for_expired(&mut self) {
        let owes_rest = self.store_band().is_none_or(|band| band < Band::NearlyFull);
        if self.relist.expired(self.listing_out.is_some(), owes_rest) {
            say!(
                "disk-guard: generations expired while a second unrested listing of Nix's \
                 garbage ran, so the next waits out its rest"
            );
        }
    }

    /// Has the store listed again once a batch found its listing stale.
    pub(super) fn relist_for_stale(&mut self) {
        self.relist.stale(self.listing_out.is_some());
    }

    /// Whether Nix's garbage is listed again or is to be, so a pass
    /// that ran out may have left garbage only that listing names.
    pub(super) fn relisting(&self) -> bool {
        self.relist.asked() || self.listing_out.is_some()
    }

    /// Whether the store is on `device` and its garbage is listed again
    /// or is to be.
    pub(super) fn relisting_on(&self, device: u64) -> bool {
        self.relisting() && self.store().is_some_and(|(_, store)| store == device)
    }
}

#[cfg(test)]
mod tests {
    use super::Relist;

    /// An unrested ask waits where a listing can't begin yet, the
    /// machine having no room: a batch found stale or generations
    /// expired meanwhile ask for less and must not lower it.
    #[test]
    fn a_later_ask_for_less_leaves_an_unrested_ask_standing() {
        let mut relist = Relist::default();
        relist.expired(true, true);
        relist.stale(false);
        relist.expired(false, true);
        assert!(
            relist.owes_no_rest(),
            "an ask after the rest lowered an unrested one"
        );
    }

    /// A stale batch asks nothing while a listing runs, and after the
    /// rest otherwise, never unrested.
    #[test]
    fn a_stale_batch_asks_after_the_rest_and_only_with_no_listing_out() {
        let mut relist = Relist::default();
        relist.stale(true);
        let under_way = relist.asked();
        relist.stale(false);
        assert_eq!(
            (under_way, relist.asked(), relist.owes_no_rest()),
            (false, true, false),
            "a stale batch asked while a listing ran, or asked for other than after the rest"
        );
    }

    /// Generations that expire while each listing runs bring two
    /// unrested and hold the third to its rest, saying so once.
    #[test]
    fn two_listings_in_a_row_begin_unrested_and_the_next_is_held_to_its_rest() {
        let mut relist = Relist::default();
        relist.expired(true, true);
        let second = (relist.begun(false), relist.expired(true, true));
        let third = (relist.begun(false), relist.expired(true, true));
        let again = relist.expired(true, true);
        let held = (relist.asked(), relist.owes_no_rest(), relist.begun(false));
        assert_eq!(
            (second, third, again, held),
            ((true, false), (true, true), false, (true, false, false)),
            "a second listing rested or held the third to a rest, a third didn't go unrested \
             or didn't hold the fourth, it said so twice, or the fourth was asked unrested"
        );
    }

    /// A listing that began once the last one's rest was out anyway
    /// skipped none, and one that rested ends the row: either may be
    /// followed by two unrested again.
    #[test]
    fn a_listing_that_skipped_no_rest_begins_the_row_again() {
        let mut relist = Relist::default();
        relist.expired(true, true);
        relist.begun(false);
        relist.expired(true, true);
        // Its rest was out by the time the machine had room.
        let waited = relist.begun(true);
        relist.expired(true, true);
        let after_waited = (relist.begun(false), relist.expired(true, true));
        // The row's last holds the next to its rest, which ends the row.
        relist.begun(false);
        relist.expired(true, true);
        let rested = relist.begun(false);
        relist.expired(true, true);
        assert_eq!(
            (waited, after_waited, rested, relist.owes_no_rest()),
            (false, (true, false), false, true),
            "a listing whose rest was out counted as unrested, or one that rested didn't \
             end the row"
        );
    }

    /// Nearly full no listing owes a rest, so none is held to one and
    /// nothing is said of it: on 7 December's change the guard said the
    /// next waited out its rest, then began it at once. The row goes on
    /// counting, so back short of nearly full the next expiry is held.
    #[test]
    fn a_store_that_owes_no_rest_holds_no_listing_to_one() {
        let mut relist = Relist::default();
        relist.expired(true, false);
        relist.begun(false);
        relist.expired(true, false);
        relist.begun(false);
        let nearly_full = (relist.expired(true, false), relist.owes_no_rest());
        relist.begun(false);
        let back = (relist.expired(true, true), relist.owes_no_rest());
        assert_eq!(
            (nearly_full, back),
            ((false, true), (true, false)),
            "a store owing no rest was told its next listing waits one, or one back \
             short of nearly full after a row wasn't held"
        );
    }
}
