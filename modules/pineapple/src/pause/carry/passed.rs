//! One of Joel's stops on everything that look after look leaves
//! alone, the pause folder's lock being held (carry/every.rs), and the
//! journal line that tells of it once that has lasted a minute. What
//! holds the lock is asked nothing here, so how long it holds isn't
//! known: a moment for the daemon's own look, the length of a press,
//! each try of a resume, a minute apart or longer once only machines
//! out of reach are left, for as long as it asks them one after
//! another, and without end where a holder hangs or
//! something else on the machine keeps the lock. For as long, each
//! machine listed here goes without the stop, or each given it from
//! here without its resume, and nothing else says so: what tending
//! tells of a held lock (src/pause/tending.rs) comes only where the
//! holder isn't the daemon itself, and names neither.
//!
//! The press's road to a machine that takes the stop by a run
//! (carry/every.rs) asks this lock too, for the moment it notes the
//! machine as asked: a look where it finds the lock held leaves that
//! machine without the stop, and is counted as one that left the stop
//! alone; one that met no holder ends the count, as does one that
//! asked no lock for the stop: it didn't read the stop's record as
//! it began, or read it then as other than it reads at its turn.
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
//! left out. A look that met a holder, couldn't list every machine
//! and finds none owed, so can't say none is, is no look of the three
//! and ends none, but is one the time is measured between: looks that
//! fail to list for longer than five minutes are no sleep. When it was
//! last told is kept through a look that finds
//! the lock free, so a holder that holds by turns, as a resume's
//! tries do, is told of hourly and not at each turn.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::every::{self, Left};
use super::{AGAIN_MS, Carrier, Gift, Here, answered_at, kept_no_longer, stands};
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

/// The longest between two looks on end that met a holder that is
/// counted, in milliseconds, whether or not each could say a machine
/// was owed. A look gives each lot of machines half a minute, so
/// looks come minutes apart where machines are out of reach; more
/// than this between two is the machine asleep, the clock stepped
/// forward or the daemon stalled, and is left out of the count. A
/// carrier whose every look came later than this after the last
/// would so never tell.
const GAP_MS: u64 = 5 * AGAIN_MS;

/// How many looks on end must have met a holder before it is told:
/// two a minute apart may each have met a moment's hold.
const LOOKS: u32 = 3;

/// Looks on end that left a stop alone: since when, moved later by
/// each stretch left out of the count, when the last look that met the holder
/// was, counted or only stamped, and how many were counted.
#[derive(Clone, Copy, Debug)]
struct Run {
    since: u64,
    last: u64,
    looks: u32,
}

impl Run {
    /// These looks with one more that met the holder at `at`, not
    /// yet counted: the time since the last is left out where it is
    /// more than [`GAP_MS`], and a stamp later than `at`, as before
    /// the clock stepped back, is read as `at`.
    fn met(self, at: u64) -> Self {
        let Self { since, last, looks } = self;
        let gap = at.saturating_sub(last);
        let since = if gap > GAP_MS {
            since.saturating_add(gap)
        } else {
            since
        };
        Self {
            since: since.min(at),
            last: at,
            looks,
        }
    }
}

/// What is counted of one stop left alone: what was owed, the looks
/// on end that left it, none once a look found the lock free,
/// having listed every machine found none owed, or asked no lock
/// for the stop, and when it was last told.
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
    /// minute, and no sooner than an hour after it was last told.
    /// The time is as [`Run::met`] measures it, and what is owed
    /// changing, as a stop resumed under the holder, begins the
    /// count again and is told as its own.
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
            Some(run) => {
                let run = run.met(at);
                Run {
                    looks: run.looks.saturating_add(1),
                    ..run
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

    /// Stamps the looks on end that left the stop `name` alone with
    /// a look at `at` that met the holder and couldn't say whether a
    /// machine is owed: no look of the count, and nothing told, but
    /// the time up to it is the count's, so looks that can't say for
    /// longer than [`GAP_MS`] don't read as the machine asleep. One
    /// that comes more than [`GAP_MS`] after the last look that met
    /// the holder has that time left out, as between any two.
    fn met(&mut self, name: &str, at: u64) {
        if let Some(count) = self.counts.get_mut(name) {
            count.run = count.run.map(|run| run.met(at));
        }
    }

    /// Ends the looks on end that left the stop `name` alone, a look
    /// having found the lock free, having listed every machine found
    /// none owed, or asked no lock for the stop, its record reading
    /// at its turn as other than as the look began. When it was last
    /// told is kept, so a hold that
    /// comes by turns is told hourly.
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
    /// that is owed it. The count ends at the first look that gives
    /// the stop and whose press's road meets no holder
    /// ([`Carrier::passed_by`]), that finds no machine owed, or
    /// that leaves the stop to the next look, its record reading at
    /// its turn as other than it did as the look began, resumed
    /// since or gone or unread: such a look asks no lock for it, so
    /// the looks before it and after aren't on end. A look that
    /// couldn't list
    /// every machine, `whole` being false, counts where it still
    /// finds one owed and can't say none is: where it finds none it
    /// neither counts nor ends the count, and is only stamped, so
    /// the time it spans isn't left out as a sleep's is.
    pub(super) fn leaves(
        &mut self,
        here: Here<'_>,
        runs: &dyn Runs,
        (name, record): (&str, &Value),
        machines: &[Reached],
        whole: bool,
    ) -> bool {
        match every::under_way(here.state, name, record) {
            None => false,
            Some(Left::Moved) => {
                self.passed.free(name);
                true
            }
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
                } else {
                    self.passed.met(name, answered_at(here, runs));
                }
                true
            }
        }
    }

    /// Whether a look that gave `record`, kept under `name`, would
    /// find a machine lacking it: one noted as holding anything else,
    /// or, while it stands, one of `machines` it goes to
    /// ([`Carrier::reached`]) that isn't noted as holding it, or one
    /// its press's road is still to ask ([`Carrier::the_presss`]),
    /// which the lock alone keeps it from. A machine waiting to be
    /// tried again is owed it all the same. None is noted as lacking
    /// a stop on everything, which its press puts too (`note.rs`).
    fn owes(&self, here: Here<'_>, (name, record): (&str, &Value), machines: &[Reached]) -> bool {
        let note = self.given(here.state, name);
        let lacks = |one: &Reached| note.holds(one.place()) != Some(record);
        let noted = note.machines.iter().any(|(one, _)| lacks(one));
        let reached = || self.reached(here.state, name, machines);
        noted
            || (stands(record)
                && (reached().iter().any(lacks)
                    || !self.the_presss(here.state, name, machines).is_empty()))
    }

    /// Counts a look that left the stop on everything kept under
    /// `name` alone, its press's road having found the pause folder
    /// held at `at` while a machine was owed the stop by it
    /// (`every.rs`).
    pub(super) fn passed_over(&mut self, name: &str, at: u64) {
        self.passed.over(name, Gift::Stop, at);
    }

    /// Ends the looks on end that left the stop kept under `name`
    /// alone, a look having given it and met no holder.
    pub(super) fn passed_by(&mut self, name: &str) {
        self.passed.free(name);
    }

    /// Forgets each stop left alone that is kept in `stops` no
    /// longer. One whose record is there keeps when it was told,
    /// whatever it reads as: a record that can't be read says
    /// nothing of the stop being taken away, and counted afresh once
    /// it reads it would be told of again within the hour. Its looks
    /// on end are ended where it isn't among `live`, the stops this
    /// look read: such a look asks no lock for it, so the looks
    /// before it and after aren't on end.
    pub(super) fn passed_still(&mut self, stops: &Path, live: &[(String, Value)]) {
        let counts = &mut self.passed.counts;
        counts.retain(|name, _| !kept_no_longer(stops, name));
        for (name, count) in counts {
            if !live.iter().any(|(read, _)| read == name) {
                count.run = None;
            }
        }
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
    fn a_look_stamped_and_not_counted_adds_no_look_and_keeps_the_time_it_spans() {
        let mut two = Passed::default();
        let mut early = told_at(&mut two, Gift::Stop, [0]);
        two.met(NAME, 30_000);
        two.met(NAME, 59_000);
        let stamps_told = two.told.len();
        early.extend(told_at(&mut two, Gift::Stop, [60_000, 61_000]));
        let mut spanned = Passed::default();
        let mut slow = told_at(&mut spanned, Gift::Stop, [0]);
        spanned.met(NAME, GAP_MS);
        slow.extend(told_at(&mut spanned, Gift::Stop, [2 * GAP_MS]));
        spanned.met(NAME, 3 * GAP_MS);
        slow.extend(told_at(&mut spanned, Gift::Stop, [4 * GAP_MS]));
        let mut slept = Passed::default();
        let woke = 30_000 + GAP_MS + 1;
        let mut late = told_at(&mut slept, Gift::Stop, [0, 30_000]);
        slept.met(NAME, woke);
        late.extend(told_at(
            &mut slept,
            Gift::Stop,
            [woke + 29_999, woke + 30_000],
        ));
        let mut freed = Passed::default();
        let mut after = told_at(&mut freed, Gift::Stop, [0]);
        freed.free(NAME);
        freed.met(NAME, 1_000);
        after.extend(told_at(&mut freed, Gift::Stop, [61_000, 61_500, 62_000]));

        assert_eq!(
            (early, slow, late, after, stamps_told),
            (
                vec![61_000],
                vec![4 * GAP_MS],
                vec![woke + 30_000],
                vec![],
                0
            ),
            "a look stamped and not counted is none of the three and tells nothing \
             itself; counted looks ten minutes apart with one stamped between each \
             count all of the time; one stamped after the machine slept leaves the \
             sleep out as a counted look would; and one stamped after the looks on \
             end were ended begins none"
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
    fn a_stop_unread_ends_its_looks_on_end_and_keeps_when_it_was_told_and_one_gone_is_forgotten() {
        let mut carrier = Carrier::default();
        let stops =
            std::env::temp_dir().join(format!("pineapple-passed-still-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&stops);
        std::fs::create_dir_all(&stops).expect("a folder of stops");
        let record = stops.join(format!("{NAME}.json"));
        std::fs::write(&record, "{").expect("the stop's record, torn");
        let read = [(NAME.to_owned(), serde_json::json!({}))];
        let looks =
            |passed: &mut Passed, at: &[u64]| told_at(passed, Gift::Stop, at.iter().copied());

        let before = looks(&mut carrier.passed, &[0, 30_000]);
        carrier.passed_still(&stops, &[]);
        let unread = looks(&mut carrier.passed, &[60_000]);
        let counted = looks(&mut carrier.passed, &[90_000, 120_000]);
        carrier.passed_still(&stops, &[]);
        let torn = looks(&mut carrier.passed, &[130_000, 160_000, 190_000]);
        std::fs::remove_file(&record).expect("the stop taken away");
        carrier.passed_still(&stops, &[]);
        let again = looks(&mut carrier.passed, &[200_000, 230_000]);
        std::fs::write(&record, "{}").expect("the stop's record, whole");
        carrier.passed_still(&stops, &read);
        let read_on = looks(&mut carrier.passed, &[260_000]);

        assert_eq!(
            (before, unread, counted, torn, again, read_on),
            (vec![], vec![], vec![120_000], vec![], vec![], vec![260_000]),
            "a stop whose record is there and wasn't read by a look ends its looks \
             on end, that look having asked no lock for it, so the third look a \
             minute in isn't told and the looks after count their own three and \
             minute; it keeps when it was told, so it is told no second time in \
             the hour; one kept here no longer is forgotten, so the name left \
             alone again counts afresh and is told within the hour; and one a \
             look read keeps its looks on end, the third a minute in being told"
        );
        let _ = std::fs::remove_dir_all(&stops);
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
