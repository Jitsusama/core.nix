//! One look at what a lender hands one machine: its cuts and its lend
//! file read once, and all a link's handing asks of them answered from
//! that reading. So whether the machine is handed a budget, why where
//! it isn't, whether it is fed, and the lend and key command its hand
//! is made of never disagree, as they could when each was read apart.

use serde_json::json;

use super::named::{Named, Vm, Whom};
use super::{
    Hands, Key, LENDS_NOTHING_TO, Lender, Source, Unhanded, Written, key, lend_of, name_only_said,
    spend_watch_allows,
};

/// What a lender's cuts and file say of handing one machine a budget
/// ([`Looked::hand`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hand {
    /// It is handed one.
    Budget,
    /// It is handed none, and why where the cuts or the file say: none
    /// where this machine reads no lend file, so hands none anything.
    Nothing(Option<String>),
}

/// What a look hands one machine, its key asked for
/// ([`Looked::handing`]): one answer, so nobody asks whether it is
/// handed a budget and then what that budget is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Handed {
    /// Its budget: the lend and the key with it.
    Budget(Hands),
    /// Its budget, had its key been had, and why it wasn't.
    Keyless(String),
    /// Nothing, as [`Hand::Nothing`] says.
    Nothing(Option<String>),
}

/// What a look finds to hand one machine.
enum ToHand {
    /// The key command and the lend it is handed.
    Budget(Vec<String>, serde_json::Value),
    /// Nothing, as [`Hand::Nothing`] says.
    Nothing(Option<String>),
}

/// What one look at a lender's cuts and lend file found for one machine
/// ([`Lender::looks_at_named`]).
pub struct Looked {
    /// What it is handed, or why that can't be told.
    found: Result<ToHand, Unhanded>,
    /// Whether it is fed beside its hand.
    fed: bool,
}

impl Looked {
    /// A look that found `found`, of a machine fed nothing.
    const fn unfed(found: Result<ToHand, Unhanded>) -> Self {
        Self { found, fed: false }
    }

    /// Whether the machine is handed a budget, and where it is handed
    /// none, why: it is cut off, the file names no lend for it, or the
    /// lend it names hands it nothing.
    ///
    /// # Errors
    ///
    /// When the file can't be read or names the machine by more than
    /// one lend, so it says nothing of the machine, or the budget it
    /// hands is missing, names no key, or isn't let be spent here,
    /// each said apart ([`Unhanded`]).
    pub fn hand(&self) -> Result<Hand, Unhanded> {
        match &self.found {
            Ok(ToHand::Budget(..)) => Ok(Hand::Budget),
            Ok(ToHand::Nothing(why)) => Ok(Hand::Nothing(why.clone())),
            Err(why) => Err(why.clone()),
        }
    }

    /// Whether the machine is fed what the lender feeds, beside its
    /// hand: only where the lender feeds, its lend file read and one
    /// lend in it was the machine's, and it wasn't cut off, so a cut
    /// stops its tokens as it stops its model calls, and a machine the
    /// file doesn't lend to is fed nothing. Read by a link, it is that
    /// and the link feeding its far end too ([`Self::over_a_link`]).
    #[must_use]
    pub const fn is_fed(&self) -> bool {
        self.fed
    }

    /// This look as a link that is `feeding` or not reads it: over one
    /// that feeds nothing, as a link to an end that is no worker, the
    /// machine is fed nothing whatever the lender feeds, so nothing the
    /// link says turns on a feeding it never does. A cut then says no
    /// take-back anew over it. One link holds a machine's name at a
    /// time (`link::takeover`), so any take-back this one said before
    /// the cut, carrying none, asked the machine to drop each token a
    /// link before it had fed; one the machine didn't heed is said
    /// again as the pace runs out or as a link that hands to it comes
    /// up anew, the cut bringing it no sooner.
    #[must_use]
    pub const fn over_a_link(mut self, feeding: bool) -> Self {
        self.fed = self.fed && feeding;
        self
    }

    /// What the lender hands the machine to lend itself from, as this
    /// look found it: a lend naming the machine alone, with its budget's
    /// paths, prices and upstream as the file said them, the day's most
    /// it may make and spend, and the key that budget's command prints
    /// here now. Where that key can't be had it says why, apart from
    /// a machine the look found handed nothing, since a key not had
    /// leaves what was handed standing.
    ///
    /// # Errors
    ///
    /// As [`Self::hand`].
    pub async fn handing(self) -> Result<Handed, Unhanded> {
        let (command, lend) = match self.found? {
            ToHand::Budget(command, lend) => (command, lend),
            ToHand::Nothing(why) => return Ok(Handed::Nothing(why)),
        };
        Ok(match key(&command).await {
            Ok(key) => Handed::Budget(Hands {
                lend,
                key: Key(key),
                feeds: Vec::new(),
                would_feed: None,
            }),
            Err(refusal) => Handed::Keyless(refusal.why),
        })
    }
}

impl Lender {
    /// Looks as [`Self::looks_at_named`] does, the machine taken to be
    /// the one its name says, which only a test may: a link's handing
    /// says whether a make booked the name.
    #[cfg(test)]
    #[must_use]
    pub fn looks_at(&self, machine: &str) -> Looked {
        self.looks_at_named(machine, true)
    }

    /// Looks once at what this machine hands `machine`, a machine it
    /// lends to: its cuts, then its lend file, each read once, cheap
    /// enough to ask each minute since no key is had. A machine cut off
    /// here is handed nothing whatever the lend file says or fails to,
    /// so a cut holds even while the file can't be read. A lender that
    /// reads no lend file hands no machine anything.
    ///
    /// The machine's name is one a make of this machine's `booked`, or
    /// one its link only said. A name only said is handed nothing by a
    /// lend that names it whole, fed nothing, and handed nothing by a
    /// prefix in its place, so what an older word handed it is taken
    /// back: the budget's key is for the one machine the lend names,
    /// and a link's word alone doesn't say which machine it reaches.
    /// The take-back asks the machine to drop the key; one that kept
    /// it holds it until the key itself is changed.
    #[must_use]
    pub fn looks_at_named(&self, machine: &str, booked: bool) -> Looked {
        let Source::File(file, declarers) = &self.source else {
            return Looked::unfed(Ok(ToHand::Nothing(None)));
        };
        if let Some(why) = self.cut_off_why(machine) {
            return Looked::unfed(Ok(ToHand::Nothing(Some(why))));
        }
        let (raw, written) = match lend_of(file, declarers) {
            Ok(read) => read,
            Err(why) => return Looked::unfed(Err(Unhanded::Unread(why))),
        };
        // A lend that reads and names no lend for the machine hands it
        // nothing; one where more than one names it whole, or says the
        // longest prefix that starts its name, can't say which is its
        // own, so it says why.
        match written.names(machine) {
            Named::ByNone => Looked::unfed(Ok(ToHand::Nothing(Some(format!(
                "{LENDS_NOTHING_TO}{machine}"
            ))))),
            Named::BySeveral(doubled) => Looked::unfed(Err(Unhanded::Unread(doubled.why(machine)))),
            Named::By(vm) if !booked && matches!(vm.whom, Whom::Name(_)) => {
                Looked::unfed(Ok(ToHand::Nothing(Some(name_only_said(machine)))))
            }
            Named::By(vm) => Looked {
                found: self.hands_of(machine, vm, &written, &raw),
                fed: self.feeds.is_some(),
            },
        }
    }

    /// The key command and the lend `vm`, the one lend of `written`
    /// that is `machine`'s, hands it, before the key is had; nothing
    /// where it names no budget to hand.
    fn hands_of(
        &self,
        machine: &str,
        vm: &Vm,
        written: &Written,
        raw: &serde_json::Value,
    ) -> Result<ToHand, Unhanded> {
        let Some(name) = &vm.hands else {
            return Ok(ToHand::Nothing(Some(format!(
                "its lend here names no budget to hand it, so {machine} borrows each here"
            ))));
        };
        let handed = written.budgets.get(name).ok_or_else(|| {
            Unhanded::Refused(format!("the budget {name} isn't in this machine's lend"))
        })?;
        // The machine handed the budget has no spend-watch of its own, so
        // it is handed only while this one's would let it be spent here.
        if let Some(watched) = &handed.spend_watch {
            spend_watch_allows(self.runtime.as_deref(), watched).map_err(|refusal| {
                Unhanded::Refused(format!(
                    "spend-watch won't let {name} be spent: {}",
                    refusal.why
                ))
            })?;
        }
        let command = handed
            .key
            .clone()
            .ok_or_else(|| Unhanded::Refused(format!("the budget {name} names no key to hand")))?;
        let mut budget = raw["budgets"][name].clone();
        if let Some(budget) = budget.as_object_mut() {
            budget.remove("key");
            // Spend-watch is this machine's own, and the machine handed the
            // budget has none; the day's cap and count hold it there, and
            // this machine takes it back while its spend-watch refuses.
            budget.remove("spend_watch");
        }
        let lend = json!({
            "vms": [{
                "prefix": machine,
                "budget": name,
                "requests_a_day": vm.requests_a_day,
                "usd_a_day": vm.usd_a_day,
            }],
            "budgets": {name.as_str(): budget},
        });
        Ok(ToHand::Budget(command, lend))
    }
}
