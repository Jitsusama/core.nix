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

/// The ask for another listing, and whether the listing last begun went
/// unrested for one.
#[derive(Default)]
pub(super) struct Relist {
    ask: Ask,
    /// Whether the listing last begun skipped the last one's rest for
    /// an ask. Generations that expire while it runs wait out its rest,
    /// so unrested listings never follow one another: any account may
    /// ask for a pass that expires, and a profile's owner dates its
    /// links, so each listing could otherwise bring the next with no
    /// rest between, a core and Nix's lock held throughout.
    unrested: bool,
}

impl Relist {
    /// Has the store listed again once generations expired, what they
    /// kept being garbage no listing holds, one under way perhaps
    /// included: `listing` says whether one is. One under way that
    /// itself went unrested brings the next after its rest.
    pub(super) fn expired(&mut self, listing: bool) {
        let how = if listing && !self.unrested {
            Ask::Unrested
        } else {
            Ask::AfterRest
        };
        self.ask = self.ask.max(how);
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
    /// whether it skipped a rest for it: `rested` is whether the last
    /// listing's rest was out anyway.
    pub(super) fn begun(&mut self, rested: bool) -> bool {
        self.unrested = self.ask == Ask::Unrested && !rested;
        self.ask = Ask::No;
        self.unrested
    }
}

#[cfg(test)]
mod tests {
    use super::{Ask, Relist};

    /// An unrested ask waits where a listing can't begin yet, the
    /// machine having no room: a batch found stale or generations
    /// expired meanwhile ask for less and must not lower it.
    #[test]
    fn a_later_ask_for_less_leaves_an_unrested_ask_standing() {
        let mut relist = Relist::default();
        relist.expired(true);
        relist.stale(false);
        relist.expired(false);
        assert_eq!(
            relist.ask,
            Ask::Unrested,
            "an ask after the rest lowered an unrested one"
        );
    }

    /// A stale batch asks nothing while a listing runs, and after the
    /// rest otherwise, never unrested.
    #[test]
    fn a_stale_batch_asks_after_the_rest_and_only_with_no_listing_out() {
        let mut relist = Relist::default();
        relist.stale(true);
        let under_way = relist.ask;
        relist.stale(false);
        assert_eq!(
            (under_way, relist.ask),
            (Ask::No, Ask::AfterRest),
            "a stale batch asked while a listing ran, or asked for other than after the rest"
        );
    }
}
