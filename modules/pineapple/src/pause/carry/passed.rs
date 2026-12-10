//! One of Joel's stops on everything that look after look leaves
//! alone, the pause folder's lock being held (carry/every.rs), and the
//! journal line that tells of it once that has lasted a minute. What
//! holds the lock is asked nothing here, so how long it holds isn't
//! known: a moment for the daemon's own look, the length of a press,
//! each minute's try of a resume for as long as it asks machines out
//! of reach one after another, and without end where a holder hangs or
//! something else on the machine keeps the lock. For as long, each
//! machine listed here goes without the stop, or each given it from
//! here without its resume, and nothing else says so: what tending
//! tells of a held lock (src/pause/tending.rs) comes only where the
//! holder isn't the daemon itself, and names neither.

use std::collections::BTreeMap;

use serde_json::Value;

use super::every::{self, Left};
use super::{AGAIN_MS, Carrier, Gift, stands};
use crate::pause::one_line;
use crate::pause::tending::TELL_AGAIN_MS;

/// A stop on everything, or its resume, that every look for a minute
/// on end left alone, the pause folder's lock being held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassedOver {
    /// The stop's file name here, without `.json`.
    pub name: String,
    /// What was owed: the stop, or its resume.
    pub gift: Gift,
}

impl PassedOver {
    /// The journal line for this, a warning, the stop's name made
    /// plain as a line of a give makes its own. It is told once the
    /// minute is out and each hour after while no look finds the lock
    /// free.
    pub(super) fn line(&self) -> String {
        let name = one_line(&self.name, " ");
        let (what, owed) = match self.gift {
            Gift::Stop => (
                "the stop",
                "nothing here notes which machines its press reached, so each machine \
                 listed here whose own node keeps its stops goes without it",
            ),
            Gift::Resume | Gift::Removal => (
                "the resume of",
                "each machine given the stop from here stays stopped",
            ),
        };
        format!(
            "<4>left {what} {name} alone at every look for a minute and more, the pause \
             folder's lock being held as a stop or a resume under way holds it: {owed} \
             until a look finds the lock free, told again hourly until one does"
        )
    }
}

/// Each stop on everything left alone so, by its name: what was owed,
/// since when no look found the lock free, and when that was last
/// told. Kept in memory only, so a restart counts its minute afresh.
#[derive(Debug, Default)]
pub(super) struct Passed {
    since: BTreeMap<String, (Gift, u64, Option<u64>)>,
    /// Each to tell since the journal was last told
    /// ([`Carrier::take_passed_over`]).
    told: Vec<PassedOver>,
}

impl Passed {
    /// Counts a look at `at` that left `gift` of the stop `name`
    /// alone under a held lock, and has it told once that has lasted
    /// a minute, and hourly after. A stamp later than `at`, as before
    /// the clock stepped back, is read as `at`, and what is owed
    /// changing, as a stop resumed under the holder, begins the count
    /// again.
    fn over(&mut self, name: &str, gift: Gift, at: u64) {
        let (owed, since, told) = self
            .since
            .entry(name.to_owned())
            .or_insert((gift, at, None));
        if *owed != gift {
            (*owed, *since, *told) = (gift, at, None);
        }
        *since = (*since).min(at);
        let last = told.map(|told| told.min(at));
        let lasted = at >= since.saturating_add(AGAIN_MS);
        let due = last.is_none_or(|last| at >= last.saturating_add(TELL_AGAIN_MS));
        *told = last;
        if lasted && due {
            *told = Some(at);
            self.told.push(PassedOver {
                name: name.to_owned(),
                gift,
            });
        }
    }
}

impl Carrier {
    /// Whether `record`, kept under `name`, is a stop on everything
    /// to leave alone this look at `at` (`every.rs`), counting each
    /// look the held lock keeps it from, which ends at the first that
    /// finds the lock free.
    pub(super) fn leaves(
        &mut self,
        state: &std::path::Path,
        (name, record): (&str, &Value),
        at: u64,
    ) -> bool {
        match every::under_way(state, name, record) {
            None => {
                self.passed.since.remove(name);
                false
            }
            Some(Left::Moved) => true,
            Some(Left::Held) => {
                let gift = if stands(record) {
                    Gift::Stop
                } else {
                    Gift::Resume
                };
                self.passed.over(name, gift, at);
                true
            }
        }
    }

    /// Forgets each stop left alone that is kept here no longer,
    /// `stops` being those that are.
    pub(super) fn passed_still(&mut self, stops: &[(String, Value)]) {
        self.passed
            .since
            .retain(|name, _| stops.iter().any(|(kept, _)| kept == name));
    }

    /// Each stop on everything left alone for a minute since this was
    /// last asked, for the journal to tell.
    pub fn take_passed_over(&mut self) -> Vec<PassedOver> {
        std::mem::take(&mut self.passed.told)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stop_left_alone_is_told_after_a_minute_and_hourly_and_afresh_once_what_is_owed_changes() {
        let mut passed = Passed::default();
        let stop = || PassedOver {
            name: "stop-all-1".to_owned(),
            gift: Gift::Stop,
        };
        let resume = || PassedOver {
            name: "stop-all-1".to_owned(),
            gift: Gift::Resume,
        };
        let hour = TELL_AGAIN_MS;
        let looks = [
            (Gift::Stop, 10_000, vec![], "the first look that leaves it"),
            (Gift::Stop, 9_999 + AGAIN_MS, vec![], "short of a minute"),
            (Gift::Stop, 10_000 + AGAIN_MS, vec![stop()], "a minute on"),
            (Gift::Stop, 15_000 + AGAIN_MS, vec![], "the look after"),
            (
                Gift::Stop,
                9_999 + AGAIN_MS + hour,
                vec![],
                "short of an hour on",
            ),
            (
                Gift::Stop,
                10_000 + AGAIN_MS + hour,
                vec![stop()],
                "an hour on",
            ),
            (Gift::Stop, 5_000, vec![], "the clock stepped back"),
            (
                Gift::Stop,
                4_999 + hour,
                vec![],
                "short of an hour from the step",
            ),
            (
                Gift::Stop,
                5_000 + hour,
                vec![stop()],
                "an hour from the step",
            ),
            (
                Gift::Resume,
                6_000 + hour,
                vec![],
                "resumed under the holder",
            ),
            (
                Gift::Resume,
                5_999 + hour + AGAIN_MS,
                vec![],
                "short of its minute",
            ),
            (
                Gift::Resume,
                6_000 + hour + AGAIN_MS,
                vec![resume()],
                "its minute on",
            ),
        ];

        for (gift, at, told, when) in looks {
            passed.over("stop-all-1", gift, at);

            assert_eq!(
                std::mem::take(&mut passed.told),
                told,
                "{when}, at {at}: a stop left alone is told once a minute of looks has \
                 left it, then hourly, an hour from a clock's step back, and from a \
                 minute afresh once what is owed changes"
            );
        }
    }

    #[test]
    fn a_count_begun_ahead_of_the_clock_or_for_a_stop_since_gone_begins_again() {
        let mut carrier = Carrier::default();
        let told = |carrier: &mut Carrier, name: &str, at: u64| {
            carrier.passed.over(name, Gift::Stop, at);
            carrier.take_passed_over().len()
        };
        let kept = [("stop-all-1".to_owned(), Value::Null)];

        let stepped = [10_000, 5_000, 4_999 + AGAIN_MS, 5_000 + AGAIN_MS]
            .map(|at| told(&mut carrier, "stop-all-1", at));
        told(&mut carrier, "stop-all-2", 70_000);
        carrier.passed_still(&kept);
        let gone = [70_000 + AGAIN_MS, 70_000 + 2 * AGAIN_MS]
            .map(|at| told(&mut carrier, "stop-all-2", at));

        assert_eq!(
            (stepped, gone),
            ([0, 0, 0, 1], [0, 1]),
            "a count begun later than the clock now reads is told a minute from the \
             step back, and one of a stop kept here no longer is forgotten, so the \
             name left alone again counts its minute afresh"
        );
    }

    #[test]
    fn the_line_says_what_goes_without_and_that_it_is_told_hourly() {
        let told = |gift| {
            PassedOver {
                name: "stop-all-1\nx".to_owned(),
                gift,
            }
            .line()
        };
        let held = "alone at every look for a minute and more, the pause folder's lock being \
                    held as a stop or a resume under way holds it";
        let until = "until a look finds the lock free, told again hourly until one does";

        assert_eq!(
            (told(Gift::Stop), told(Gift::Resume)),
            (
                format!(
                    "<4>left the stop stop-all-1 x {held}: nothing here notes which \
                     machines its press reached, so each machine listed here whose own \
                     node keeps its stops goes without it {until}"
                ),
                format!(
                    "<4>left the resume of stop-all-1 x {held}: each machine given the \
                     stop from here stays stopped {until}"
                ),
            ),
            "each line is one warning, the name made plain, saying what goes without \
             while the lock is held"
        );
    }
}
