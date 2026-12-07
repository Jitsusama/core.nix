//! Whether Nix's garbage is to be listed again, generations having
//! expired or a batch having found its listing stale, and how soon.

use super::{Guard, Rest, Why, ending};
use crate::band::Band;
use crate::host::Scan;
use crate::pass::{End, RELISTING};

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
/// brings the next unrested. No change of band brings a third, nearly
/// full owing no rest anyway, though a generation may age out or a
/// switch push one past what's kept in any step, and any account may
/// ask for a pass that expires, a profile's owner dating its links,
/// so without an end each listing could bring the next, a core held
/// throughout.
const UNRESTED_IN_A_ROW: u8 = 2;

/// How many passes on a disk may run out uncounted, as leaving nothing,
/// while the store's garbage is listed again, before the row begins
/// again (`row_after`): as many as a filling disk's rests double, half
/// an hour's worth from no rest. Counted, not read off the last rest's
/// length, which a disk just out of a six-hour rest, or one whose
/// passes waited a quarter hour, had already spent. Whatever drops a
/// disk's rest begins the row again: a pass that reaches, is stopped
/// or is cut by its length, a healthy reading. A restart forgets the
/// count too, though it keeps an emptied rest.
const UNCOUNTED_IN_A_ROW: u8 = 5;

/// How many passes stand in a disk's row after one that followed the
/// rest `before`: whether it `ran_out`, the system daemon heard, was
/// told of a listing, `relisting`, and `emptied` the disk.
///
/// The row begins again at a pass that, told of no listing, emptied a
/// disk just out of an emptied rest: a rest's one pass, which no
/// listing spared. One that emptied the disk while told of a listing
/// does not, nor one that ends a row, though told of none: a row begun
/// again at every emptied rest gave an ask that stands, or one let go
/// as its row ends, which any account can time, seven surveys a rest
/// where it had one, and on 3 December ten in six hours read 104 GB.
///
/// A pass that ran out without emptying the disk adds to the row once
/// a listing has spared one, told of a listing itself or not: one told
/// of none rests the disk as a spared one does when the pass before
/// it was spared, so answers that alternate got eleven surveys in a
/// row. One that fell short otherwise neither adds to the row nor
/// begins it again, or a disk whose passes wait would spend its five,
/// or never rest. So a row is seven passes at most from an emptied
/// rest, and asks an account times buy one at every other rest.
pub(super) fn row_after(before: Option<Rest>, ran_out: bool, relisting: bool, emptied: bool) -> u8 {
    let row = before.map_or(0, |rest| rest.row);
    if emptied && !relisting && before.is_some_and(|rest| rest.emptied) {
        0
    } else if ran_out && !emptied && (relisting || row > 0) {
        (row + 1).min(UNCOUNTED_IN_A_ROW)
    } else {
        row
    }
}

/// The ask for another listing, and how many listings in a row went
/// unrested for one.
#[derive(Default)]
pub(super) struct Relist {
    ask: Ask,
    /// How many listings in a row, the one last begun included,
    /// skipped for an ask a rest the last one was owed.
    unrested: u8,
    /// Whether the listing under way was said to hold the next to its
    /// rest.
    said: bool,
}

impl Relist {
    /// Has the store listed again once generations expired, what they
    /// kept being garbage no listing holds, one under way perhaps
    /// included: `listing` says whether one is. One under way that
    /// was the last of `UNRESTED_IN_A_ROW` brings the next after its
    /// rest, and this says so once, the first time it holds one to
    /// that where the store `owes_rest` at all: nearly full the next
    /// begins at once whatever is asked, so nothing is said, and an ask
    /// given there skips no rest should the store be short of it by
    /// then, which a later expiry finding it so still says.
    pub(super) fn expired(&mut self, listing: bool, owes_rest: bool) -> bool {
        let held = listing && self.unrested >= UNRESTED_IN_A_ROW;
        let how = if listing && !held {
            Ask::Unrested
        } else {
            Ask::AfterRest
        };
        self.ask = self.ask.max(how);
        let says = held && owes_rest && !self.said;
        self.said |= says;
        says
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
    /// listing's rest was out anyway, which skips none. Nor does one
    /// where the store `owes_rest` to none, nearly full, which ends
    /// the row: counted, a store back short of nearly full would
    /// have spent its two, and its next expiry would wait out a rest
    /// while a pass reached with the listing before, as on 7 December.
    pub(super) fn begun(&mut self, waited: bool, owes_rest: bool) -> bool {
        let unrested = self.ask == Ask::Unrested && !waited && owes_rest;
        self.unrested = if unrested { self.unrested + 1 } else { 0 };
        self.ask = Ask::No;
        self.said = false;
        unrested
    }
}

/// Whether a pass made for `why`, whose asker or guard was told it ended
/// `told`, is journalled as meeting a listing and not as running out: a
/// reach the row `spared`, or a collect answered so as the store is
/// `relisting`, which the row of the system daemon's own disk says
/// nothing of. Any other pass that ran out says so: nothing looks again
/// for it, and a clear Joel asked for found what it found.
fn met_listing(why: Why, told: &End, spared: bool, relisting: bool) -> bool {
    let listed = match why {
        Why::Reach => spared,
        Why::Collect => relisting,
        _ => false,
    };
    listed && matches!(told, End::Exhausted)
}

impl Guard {
    /// Has the store listed again once generations expired, and says
    /// when the listing under way, the last that may go unrested, holds
    /// the next to its rest. Nearly full no listing owes one, so
    /// nothing is said.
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

    /// Whether a pass on `device` was told the store's garbage is listed
    /// again, here or by the system daemon's word in `scan`.
    pub(super) fn told_relisting(&self, device: u64, scan: &Scan) -> bool {
        scan.relisting() || self.relisting_on(device)
    }

    /// Whether a pass on `device` that ended `end` ran out uncounted:
    /// the system daemon was heard, the pass was told the store's
    /// garbage is listed again, and fewer than `UNCOUNTED_IN_A_ROW` in
    /// a row went so before it.
    pub(super) fn spared(&self, device: u64, end: &End, scan: &Scan) -> bool {
        let rest = self.watched.get(&device).and_then(|watched| watched.rest);
        matches!(end, End::Exhausted)
            && !scan.went_unheard()
            && self.told_relisting(device, scan)
            && rest.map_or(0, |rest| rest.row) < UNCOUNTED_IN_A_ROW
    }

    /// How a pass on `device`, made for `why`, is journalled and told:
    /// it ended `end`, and its asker, if it had one, was told `answer`
    /// where that differs. One that ran out uncounted says the store is
    /// listed again rather than that nothing is left: through five such
    /// passes the status said the disk had cleared all it may, and a
    /// nearly full disk's notice asked its owner to delete something
    /// after each.
    pub(super) fn ended(
        &self,
        device: u64,
        why: Why,
        (end, answer): (&End, Option<&End>),
        scan: &Scan,
    ) -> String {
        let told = answer.unwrap_or(end);
        if met_listing(why, told, self.spared(device, told, scan), self.relisting()) {
            RELISTING.to_owned()
        } else {
            ending(end)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Band, End, Relist, Rest, Why, met_listing, row_after};

    #[test]
    fn only_a_reach_the_row_spared_or_a_collect_answered_so_says_the_store_is_listed_again() {
        // Why the pass was made, how it was told to have ended, whether
        // the row spared it and whether the store is listed again.
        let cases = [
            (
                Why::Reach,
                End::Exhausted,
                true,
                true,
                true,
                "a spared reach",
            ),
            (
                Why::Reach,
                End::Exhausted,
                false,
                true,
                false,
                "a counted one",
            ),
            (Why::Collect, End::Exhausted, false, true, true, "a collect"),
            (
                Why::Collect,
                End::Exhausted,
                true,
                false,
                false,
                "one listed",
            ),
            (
                Why::Collect,
                End::Waiting,
                true,
                true,
                false,
                "one that waits",
            ),
            (Why::Clear, End::Exhausted, true, true, false, "a clear"),
            (
                Why::Upkeep,
                End::Exhausted,
                true,
                true,
                false,
                "the routine",
            ),
        ];
        for (why, told, spared, relisting, says, pass) in cases {
            assert_eq!(
                met_listing(why, &told, spared, relisting),
                says,
                "{pass} that ran out was journalled under the wrong word"
            );
        }
    }

    #[test]
    fn a_row_counts_what_ran_out_once_begun_and_begins_again_out_of_a_rest_that_met_no_listing() {
        let rest = |emptied, row| {
            Some(Rest {
                until: 0.0,
                seconds: 900.0,
                band: Band::Filling,
                unvouched: false,
                exhausted: emptied,
                emptied,
                row,
            })
        };
        // The rest before a pass, whether it ran out, was told of a
        // listing and emptied the disk, and the row after it.
        let cases = [
            (None, true, true, false, 1, "the first a listing spared"),
            (
                None,
                true,
                false,
                false,
                0,
                "one that ran out with none spared yet",
            ),
            (
                rest(false, 2),
                true,
                false,
                false,
                3,
                "one told of none between spared ones",
            ),
            (rest(false, 2), false, true, false, 2, "one that waited"),
            (rest(false, 5), true, true, false, 5, "one past the five"),
            (
                rest(false, 2),
                true,
                false,
                true,
                2,
                "one that emptied it mid-row",
            ),
            (
                rest(false, 5),
                true,
                false,
                true,
                5,
                "one told of none that ended a row",
            ),
            (
                rest(true, 5),
                true,
                true,
                true,
                5,
                "one that emptied the disk told of a listing",
            ),
            (
                rest(true, 5),
                false,
                false,
                false,
                5,
                "one that waited out of an emptied rest",
            ),
            (
                rest(true, 5),
                true,
                false,
                true,
                0,
                "one that emptied it again told of none",
            ),
        ];
        for (before, ran_out, relisting, emptied, row, pass) in cases {
            assert_eq!(
                row_after(before, ran_out, relisting, emptied),
                row,
                "the row after {pass} was miscounted"
            );
        }
    }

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
        let second = (relist.begun(false, true), relist.expired(true, true));
        let third = (relist.begun(false, true), relist.expired(true, true));
        let again = relist.expired(true, true);
        let held = (
            relist.asked(),
            relist.owes_no_rest(),
            relist.begun(false, true),
        );
        // That one rested, so two more go unrested, and the second of
        // them says what it holds the next to as the first row's did.
        relist.expired(true, true);
        relist.begun(false, true);
        relist.expired(true, true);
        relist.begun(false, true);
        let later = relist.expired(true, true);
        assert_eq!(
            (second, third, again, held, later),
            (
                (true, false),
                (true, true),
                false,
                (true, false, false),
                true
            ),
            "a second listing rested or held the third to a rest, a third didn't go unrested \
             or didn't hold the fourth, it said so twice, the fourth was asked unrested, or \
             a later row's last held the next to its rest unsaid"
        );
    }

    /// A listing that began once the last one's rest was out anyway
    /// skipped none, and one that rested ends the row: either may be
    /// followed by two unrested again.
    #[test]
    fn a_listing_that_skipped_no_rest_begins_the_row_again() {
        let mut relist = Relist::default();
        relist.expired(true, true);
        relist.begun(false, true);
        relist.expired(true, true);
        // Its rest was out by the time the machine had room.
        let waited = relist.begun(true, true);
        relist.expired(true, true);
        let after_waited = (relist.begun(false, true), relist.expired(true, true));
        // The row's last holds the next to its rest, which ends the row.
        relist.begun(false, true);
        relist.expired(true, true);
        let rested = relist.begun(false, true);
        relist.expired(true, true);
        assert_eq!(
            (waited, after_waited, rested, relist.owes_no_rest()),
            (false, (true, false), false, true),
            "a listing whose rest was out counted as unrested, or one that rested didn't \
             end the row"
        );
    }

    /// Nearly full no listing owes a rest. One begun there skipped
    /// none, so it ends the row, and a store back short of nearly full
    /// has its two again rather than a rest to wait out at its first
    /// expiry. Nothing is said of a rest there either: the guard said
    /// the next waited one out, then began it at once. The ask given
    /// there still skips no rest, since a store on the line between the
    /// bands would otherwise list back to back short of nearly full, and
    /// the rest it waits once short of it is said at the next expiry.
    #[test]
    fn a_store_that_owes_no_rest_is_told_of_none_and_ends_the_row() {
        let mut relist = Relist::default();
        relist.expired(true, true);
        relist.begun(false, true);
        relist.expired(true, true);
        // Nearly full as the row's second begins.
        let began = relist.begun(false, false);
        relist.expired(true, true);
        relist.begun(false, true);
        let second = (relist.expired(true, true), relist.owes_no_rest());
        relist.begun(false, true);
        // Nearly full at an expiry with the row spent.
        let spent = (relist.expired(true, false), relist.owes_no_rest());
        // Short of it again while that listing still runs.
        let short = [relist.expired(true, true), relist.expired(true, true)];
        assert_eq!(
            (began, second, spent, short),
            (false, (false, true), (false, false), [true, false]),
            "a listing begun owing no rest was said to skip one or counted toward the \
             row, an expiry there was said to wait a rest or asked to skip one, or the \
             rest it waits short of nearly full went unsaid or was said twice"
        );
    }
}
