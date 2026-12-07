//! Whether Nix's garbage is to be listed again, generations having
//! expired or a batch having found its listing stale, and how soon.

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
/// each listing could bring the next, a core and Nix's lock held
/// throughout.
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
    /// rest, and this says so the first time it holds one to that.
    pub(super) fn expired(&mut self, listing: bool) -> bool {
        let held = listing && self.unrested >= UNRESTED_IN_A_ROW;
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
        self.unrested = if unrested { self.unrested + 1 } else { 0 };
        self.ask = Ask::No;
        unrested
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
        relist.expired(true);
        relist.stale(false);
        relist.expired(false);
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
        relist.expired(true);
        let second = (relist.begun(false), relist.expired(true));
        let third = (relist.begun(false), relist.expired(true));
        let again = relist.expired(true);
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
        relist.expired(true);
        relist.begun(false);
        relist.expired(true);
        // Its rest was out by the time the machine had room.
        let waited = relist.begun(true);
        relist.expired(true);
        let after_waited = (relist.begun(false), relist.expired(true));
        // The row's last holds the next to its rest, which ends the row.
        relist.begun(false);
        relist.expired(true);
        let rested = relist.begun(false);
        relist.expired(true);
        assert_eq!(
            (waited, after_waited, rested, relist.owes_no_rest()),
            (false, (true, false), false, true),
            "a listing whose rest was out counted as unrested, or one that rested didn't \
             end the row"
        );
    }
}
