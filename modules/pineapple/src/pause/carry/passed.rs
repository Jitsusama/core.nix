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
//!
//! Only a look that leaves a machine owed is counted: a stop some
//! machine listed isn't noted as holding, or a resume some machine
//! noted here hasn't taken. A record every machine holds, as each
//! resumed stop kept here comes to be, is left alone as before and
//! told of never. The minute is the clock's across looks on end that
//! met a holder, each stamped as the lock is asked, since a stop's
//! turn may come minutes into its look. Three such looks at the
//! fewest are told, so two that each met a moment's hold a minute
//! apart say nothing, and the time between two more than five
//! minutes apart, the machine asleep or the clock stepped forward, is
//! left out. When it was last told is kept through a look that finds
//! the lock free, so a holder that holds by turns, as a resume's try
//! each minute does, is told of hourly and not at each turn.

use std::collections::BTreeMap;

use serde_json::Value;

use super::every::{self, Left};
use super::{AGAIN_MS, Carrier, Gift, Here, answered_at, stands};
use crate::pause::reach::Reached;
use crate::pause::tending::TELL_AGAIN_MS;
use crate::pause::{Runs, one_line};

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
    /// minute is out, and no sooner than an hour after it was last
    /// told.
    pub(super) fn line(&self) -> String {
        let name = one_line(&self.name, " ");
        let (what, owed) = match self.gift {
            Gift::Stop => (
                "the stop",
                "each machine listed here that nothing here notes as holding it may go \
                 without it",
            ),
            Gift::Resume | Gift::Removal => (
                "the resume of",
                "each machine noted here as given the stop and not yet its resume may \
                 stay stopped",
            ),
        };
        format!(
            "<4>left {what} {name} alone at every look for a minute and more, the pause \
             folder's lock being held as a stop or a resume under way holds it: {owed} \
             until a look finds the lock free, told hourly at most while looks find it \
             held"
        )
    }
}

/// The longest between two looks on end that left a stop alone that
/// is counted, in milliseconds. A look gives each lot of machines
/// half a minute, so looks come minutes apart where machines are out
/// of reach; more than this between two is the machine asleep, the
/// clock stepped forward or the daemon stalled, and is left out of
/// the count. A carrier whose every look came later than this after
/// the last would so never tell.
const GAP_MS: u64 = 5 * AGAIN_MS;

/// How many looks on end must have met a holder before it is told:
/// two a minute apart may each have met a moment's hold.
const LOOKS: u32 = 3;

/// Looks on end that left a stop alone: since when, less what was
/// left out of the count, when the last was, and how many.
#[derive(Clone, Copy, Debug)]
struct Run {
    since: u64,
    last: u64,
    looks: u32,
}

/// What is counted of one stop left alone: what was owed, the looks
/// on end that left it, none once a look found the lock free or no
/// machine owed, and when it was last told.
#[derive(Debug)]
struct Count {
    owed: Gift,
    run: Option<Run>,
    told: Option<u64>,
}

/// Each stop on everything left alone so, by its name. Kept in memory
/// only, so a restart counts its minute afresh.
#[derive(Debug, Default)]
pub(super) struct Passed {
    counts: BTreeMap<String, Count>,
    /// Each to tell since the journal was last told
    /// ([`Carrier::take_passed_over`]).
    told: Vec<PassedOver>,
}

impl Passed {
    /// Counts a look, the lock asked at `at`, that left `gift` of the
    /// stop `name` alone under a held lock while a machine was owed
    /// it, and has it told once [`LOOKS`] on end have lasted a
    /// minute, and no sooner than an hour after it was last told. A
    /// stamp later than `at`, as before the clock stepped back, is
    /// read as `at`; the time since the last look is left out where
    /// it is more than [`GAP_MS`]; and what is owed changing, as a
    /// stop resumed under the holder, begins the count again and is
    /// told as its own.
    fn over(&mut self, name: &str, gift: Gift, at: u64) {
        let fresh = Count {
            owed: gift,
            run: None,
            told: None,
        };
        let count = self.counts.entry(name.to_owned()).or_insert(fresh);
        if count.owed != gift {
            (count.owed, count.run, count.told) = (gift, None, None);
        }
        let run = match count.run {
            None => Run {
                since: at,
                last: at,
                looks: 1,
            },
            Some(Run { since, last, looks }) => {
                let gap = at.saturating_sub(last);
                let since = if gap > GAP_MS {
                    since.saturating_add(gap)
                } else {
                    since
                };
                Run {
                    since: since.min(at),
                    last: at,
                    looks: looks.saturating_add(1),
                }
            }
        };
        count.run = Some(run);
        let last = count.told.map(|told| told.min(at));
        let lasted = run.looks >= LOOKS && at >= run.since.saturating_add(AGAIN_MS);
        let due = last.is_none_or(|last| at >= last.saturating_add(TELL_AGAIN_MS));
        count.told = last;
        if lasted && due {
            count.told = Some(at);
            self.told.push(PassedOver {
                name: name.to_owned(),
                gift,
            });
        }
    }

    /// Ends the looks on end that left the stop `name` alone, a look
    /// having found the lock free or no machine owed. When it was
    /// last told is kept, so a hold that comes by turns is told
    /// hourly.
    fn free(&mut self, name: &str) {
        if let Some(count) = self.counts.get_mut(name) {
            count.run = None;
        }
    }
}

impl Carrier {
    /// Whether `record`, kept under `name`, is a stop on everything
    /// to leave alone this look (`every.rs`), counting each look the
    /// held lock keeps it from a machine of `machines`, or one noted,
    /// that is owed it. The count ends at the first look that finds
    /// the lock free or no machine owed. A look that couldn't list
    /// every machine, `whole` being false, can't say none is owed:
    /// where it finds none it neither counts nor ends the count.
    pub(super) fn leaves(
        &mut self,
        here: Here<'_>,
        runs: &dyn Runs,
        (name, record): (&str, &Value),
        machines: &[Reached],
        whole: bool,
    ) -> bool {
        match every::under_way(here.state, name, record) {
            None => {
                self.passed.free(name);
                false
            }
            Some(Left::Moved) => true,
            Some(Left::Held) => {
                if self.owes(here, (name, record), machines) {
                    let gift = if stands(record) {
                        Gift::Stop
                    } else {
                        Gift::Resume
                    };
                    self.passed.over(name, gift, answered_at(here, runs));
                } else if whole {
                    self.passed.free(name);
                }
                true
            }
        }
    }

    /// Whether a look that gave `record`, kept under `name`, would
    /// find a machine lacking it: one noted as holding anything else,
    /// or, while it stands, one of `machines` it goes to
    /// ([`Carrier::reached`]) that isn't noted as holding it. A
    /// machine waiting to be tried again is owed it all the same.
    fn owes(&self, here: Here<'_>, (name, record): (&str, &Value), machines: &[Reached]) -> bool {
        let note = self.given(here.state, name);
        let lacks = |machine: &str| note.holds(machine) != Some(record);
        let noted = note.machines.iter().any(|(one, _)| lacks(&one.machine));
        noted
            || (stands(record)
                && self
                    .reached(here.state, name, machines)
                    .iter()
                    .any(|one| lacks(&one.machine)))
    }

    /// Forgets each stop left alone that is kept here no longer,
    /// `stops` being those that are.
    pub(super) fn passed_still(&mut self, stops: &[(String, Value)]) {
        self.passed
            .counts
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

    const NAME: &str = "stop-all-1";

    /// Each time of `looks` at which a look that left `gift` of the
    /// stop alone had it told.
    fn told_at(passed: &mut Passed, gift: Gift, looks: impl IntoIterator<Item = u64>) -> Vec<u64> {
        let mut told = Vec::new();
        for at in looks {
            passed.over(NAME, gift, at);
            if !std::mem::take(&mut passed.told).is_empty() {
                told.push(at);
            }
        }
        told
    }

    /// A look every `step` milliseconds from `from` to `to`.
    fn every(step: u64, from: u64, to: u64) -> impl Iterator<Item = u64> {
        (0..)
            .map(move |n| from + n * step)
            .take_while(move |at| *at <= to)
    }

    #[test]
    fn a_stop_left_alone_is_told_once_three_looks_have_lasted_a_minute_and_then_hourly() {
        let hour = TELL_AGAIN_MS;
        let mut steady = Passed::default();
        let mut two = Passed::default();
        let mut short = Passed::default();

        let told = (
            told_at(
                &mut steady,
                Gift::Stop,
                every(20_000, 0, hour + 2 * AGAIN_MS),
            ),
            told_at(&mut two, Gift::Stop, [0, AGAIN_MS, AGAIN_MS + 5_000]),
            told_at(&mut short, Gift::Stop, [0, 30_000, AGAIN_MS - 1, AGAIN_MS]),
        );

        assert_eq!(
            told,
            (
                vec![AGAIN_MS, AGAIN_MS + hour],
                vec![AGAIN_MS + 5_000],
                vec![AGAIN_MS]
            ),
            "a stop left alone is told at the first look a minute on, and an hour \
             after that; two looks a minute apart tell nothing until a third; and \
             three looks short of a minute tell nothing"
        );
    }

    #[test]
    fn what_is_owed_changing_begins_the_count_again_and_is_told_within_the_hour() {
        let mut passed = Passed::default();

        let stop = told_at(&mut passed, Gift::Stop, [0, 30_000, 60_000]);
        let resume = told_at(
            &mut passed,
            Gift::Resume,
            [65_000, 95_000, 124_999, 125_000],
        );

        assert_eq!(
            (stop, resume),
            (vec![60_000], vec![125_000]),
            "a stop resumed under the holder is counted from its first look as a \
             resume, three looks and a minute, and told then though the stop was \
             told within the hour"
        );
    }

    #[test]
    fn a_clock_stepped_back_is_read_as_now_for_the_minute_and_for_the_hour() {
        let hour = TELL_AGAIN_MS;
        let mut passed = Passed::default();

        let minute = told_at(
            &mut passed,
            Gift::Stop,
            [10_000, 5_000, 35_000, 64_999, 65_000],
        );
        let stepped = told_at(&mut passed, Gift::Stop, every(20_000, 1_000, 1_000 + hour));

        assert_eq!(
            (minute, stepped),
            (vec![65_000], vec![1_000 + hour]),
            "a count begun later than the clock now reads is told a minute from the \
             step back, and one told later than the clock now reads is told again \
             an hour from the step"
        );
    }

    #[test]
    fn the_time_between_two_looks_more_than_five_minutes_apart_is_left_out_of_the_minute() {
        let mut passed = Passed::default();
        let woke = 10 * AGAIN_MS;

        let told = told_at(
            &mut passed,
            Gift::Stop,
            [0, woke, woke + 5_000, woke + AGAIN_MS - 1, woke + AGAIN_MS],
        );
        let mut within = Passed::default();
        let slow = told_at(&mut within, Gift::Stop, [0, GAP_MS, 2 * GAP_MS]);

        assert_eq!(
            (told, slow),
            (vec![woke + AGAIN_MS], vec![2 * GAP_MS]),
            "a look before the machine slept and those after it waking count only \
             the time since it woke, so it is told a minute from then; looks no \
             more than five minutes apart count all of it"
        );
    }

    #[test]
    fn a_free_look_ends_the_minute_and_keeps_when_it_was_last_told() {
        let hour = TELL_AGAIN_MS;
        let mut passed = Passed::default();

        let first = told_at(&mut passed, Gift::Stop, [0, 30_000, 60_000]);
        passed.free(NAME);
        let within = told_at(&mut passed, Gift::Stop, [70_000, 100_000, 130_000]);
        passed.free(NAME);
        let later = told_at(
            &mut passed,
            Gift::Stop,
            [hour + 60_000, hour + 90_000, hour + 120_000],
        );

        assert_eq!(
            (first, within, later),
            (vec![60_000], vec![], vec![hour + 120_000]),
            "a lock held by turns is told of once in the hour, and each turn counts \
             its own three looks and minute, so the turn an hour on is told a \
             minute in and not at its first look"
        );
    }

    #[test]
    fn a_stop_since_gone_is_forgotten_with_when_it_was_told() {
        let mut carrier = Carrier::default();
        let kept = [("stop-all-2".to_owned(), Value::Null)];

        let first = told_at(&mut carrier.passed, Gift::Stop, [0, 30_000, 60_000]);
        carrier.passed_still(&kept);
        let again = told_at(&mut carrier.passed, Gift::Stop, [70_000, 100_000, 130_000]);

        assert_eq!(
            (first, again),
            (vec![60_000], vec![130_000]),
            "a stop kept here no longer is forgotten, so the name left alone again \
             counts afresh and is told within the hour"
        );
    }

    #[test]
    fn the_line_says_what_may_go_without_and_that_it_is_told_hourly_at_most() {
        let told = |gift| {
            PassedOver {
                name: "stop-all-1\nx".to_owned(),
                gift,
            }
            .line()
        };
        let held = "alone at every look for a minute and more, the pause folder's lock being \
                    held as a stop or a resume under way holds it";
        let until = "until a look finds the lock free, told hourly at most while looks find \
                     it held";

        assert_eq!(
            (told(Gift::Stop), told(Gift::Resume)),
            (
                format!(
                    "<4>left the stop stop-all-1 x {held}: each machine listed here that \
                     nothing here notes as holding it may go without it {until}"
                ),
                format!(
                    "<4>left the resume of stop-all-1 x {held}: each machine noted here \
                     as given the stop and not yet its resume may stay stopped {until}"
                ),
            ),
            "each line is one warning, the name made plain, saying what may go \
             without while the lock is held"
        );
    }
}
