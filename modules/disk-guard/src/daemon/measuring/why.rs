//! When a measure of what holds the disks begins, and why: in its
//! hours, once in each, or at once where a clear asked for it. It
//! tells what holds a disk and takes nothing, so no state of a disk
//! asks it by day: on 10 December two read 7 GB each in three minutes
//! beside the person at the machine.

use crate::holders::{LastMeasure, RESTS};
use crate::hours::Hours;
use std::collections::BTreeMap;

/// Where a moment falls by the hours a measure keeps to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hour {
    /// It keeps to none: any hour is as good.
    Any,
    /// Outside them.
    Outside,
    /// Within them, which began so many seconds before.
    Within(f64),
}

impl Hour {
    /// Where the wall time `now` falls by `hours`.
    pub(super) fn at(hours: Option<Hours>, now: f64) -> Hour {
        hours.map_or(Hour::Any, |hours| {
            hours.held_for_at(now).map_or(Hour::Outside, Hour::Within)
        })
    }

    /// How old a costly walk may be, in seconds, for its place to rest
    /// at a measure begun now. Within its hours, no older than they
    /// are: each night's measure walks what the night hasn't, where a
    /// day's rest would hand every other night the sizes of the night
    /// before, a measure beginning seconds earlier than the last. At
    /// any other hour a day, so one a clear asked for walks only what
    /// a clear took from.
    pub(super) fn rests(self) -> f64 {
        match self {
            Hour::Within(since) => since.min(RESTS),
            Hour::Any | Hour::Outside => RESTS,
        }
    }
}

/// Why a measure begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Why {
    /// A clear someone asked for changed what holds the disks.
    Asked,
    /// The last one was cut short, by a writers' hold or the guard's
    /// own end, and goes on.
    CutShort,
    /// A source is new since the last, and shows unsized until one.
    Unsized,
    /// It is the first in its hours.
    Hours,
    /// It keeps to no hours, and the disks moved, or hours passed.
    Moved,
}

impl Why {
    /// As the guard's log says it, after "begins, ", with the `hours`
    /// a measure keeps to.
    pub(super) fn words(self, hours: Option<Hours>) -> String {
        match (self, hours) {
            (Why::Asked, _) => "a clear having been asked for".to_owned(),
            (Why::CutShort, _) => "the last having been cut short".to_owned(),
            (Why::Unsized, _) => "a source being new since the last".to_owned(),
            (Why::Hours, Some(hours)) => format!("the first in its hours, {hours}"),
            (Why::Hours | Why::Moved, _) => {
                "the disks having moved, or hours passed, since the last".to_owned()
            }
        }
    }
}

/// What may ask for a measure: a clear someone asked for, one cut
/// short, a source the last didn't size, and the last one with the
/// bytes `used` on each disk now.
pub(super) struct Asks<'a> {
    pub asked: bool,
    pub cut_short: bool,
    pub unsized_source: bool,
    pub last: Option<&'a LastMeasure>,
    pub used: &'a BTreeMap<u64, u64>,
}

impl Asks<'_> {
    /// Why a measure begins at `now`, in wall seconds, or none where
    /// it doesn't. One a clear asked for begins at any hour. Any other
    /// waits for its hours, and in them one begins where none has
    /// since they began, or one was cut short, or a source is new.
    /// With no hours kept to, it goes by how far the disks moved.
    pub(super) fn why(&self, hour: Hour, now: f64) -> Option<Why> {
        if self.asked {
            return Some(Why::Asked);
        }
        let due = match hour {
            Hour::Outside => return None,
            // One kept from ahead of now, its clock set back since,
            // says nothing of these hours.
            Hour::Within(since) => self
                .last
                .is_none_or(|last| !(0.0..=since).contains(&(now - last.at)))
                .then_some(Why::Hours),
            Hour::Any => crate::holders::due(self.last, now, self.used).then_some(Why::Moved),
        };
        if self.cut_short {
            Some(Why::CutShort)
        } else if self.unsized_source {
            Some(Why::Unsized)
        } else {
            due
        }
    }
}

/// How long a measure may be waited for outside its hours before the
/// guard says so, in seconds: two days, so a night the machine slept
/// through says nothing and a second does.
pub(super) const WAITED: f64 = 2.0 * RESTS;

/// What the guard's log says where its `hours` keep a measure waiting
/// at `now`: that none has been made yet, or that the `last` is two
/// days old or more, the guard having been up in none of its hours
/// since, as on a machine that sleeps through them. None otherwise,
/// and none within a day of `said`, when it last said so.
pub(super) fn waits(
    last: Option<&LastMeasure>,
    hours: Hours,
    now: f64,
    said: Option<f64>,
) -> Option<String> {
    if said.is_some_and(|said| (0.0..RESTS).contains(&(now - said))) {
        return None;
    }
    let Some(last) = last else {
        return Some(format!(
            "what holds the disks is measured in its hours, {hours}, and hasn't been yet: \
             until then no holder is sized"
        ));
    };
    let days = (now - last.at) / RESTS;
    (now - last.at >= WAITED).then(|| {
        format!(
            "what holds the disks was last measured {days:.0} days ago, no measure having \
             begun in its hours, {hours}, since: each holder's size is that old"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{Asks, Hour, Why, waits};
    use crate::holders::{LastMeasure, RESTS};
    use crate::hours::Hours;
    use std::collections::BTreeMap;

    const NOW: f64 = 1_796_900_000.0;

    /// A whole measure begun `ago` seconds before `NOW`, of three
    /// minutes, the disks as they are now.
    fn last(ago: f64) -> LastMeasure {
        LastMeasure {
            at: NOW - ago,
            used: BTreeMap::new(),
            took: 180.0,
            sources: None,
        }
    }

    /// Why a measure begins at `NOW`, by what `set` asks beside the
    /// `last` one.
    fn why(last: Option<&LastMeasure>, hour: Hour, set: &dyn Fn(&mut Asks<'_>)) -> Option<Why> {
        let used = BTreeMap::new();
        let mut asks = Asks {
            asked: false,
            cut_short: false,
            unsized_source: false,
            last,
            used: &used,
        };
        set(&mut asks);
        asks.why(hour, NOW)
    }

    // On 10 December the account's guard measured at 15:19 and 20:20,
    // 7 GB read each time beside the person at the machine: whenever
    // the disks had moved a GiB and three hours had passed.
    #[test]
    fn a_measure_waits_for_its_hours_however_far_the_disks_moved_or_long_ago_the_last() {
        let none = |_: &mut Asks<'_>| {};
        for last in [None, Some(last(7.0 * RESTS))] {
            assert_eq!(
                why(last.as_ref(), Hour::Outside, &none),
                None,
                "outside its hours a measure began, the last {last:?}"
            );
            assert_eq!(
                why(last.as_ref(), Hour::Within(60.0), &none),
                Some(Why::Hours),
                "in its hours no measure began, the last {last:?}"
            );
        }
        // Neither one cut short nor a new source asks it by day.
        for set in [
            &(|asks: &mut Asks<'_>| asks.cut_short = true) as &dyn Fn(&mut Asks<'_>),
            &|asks: &mut Asks<'_>| asks.unsized_source = true,
        ] {
            assert_eq!(
                why(Some(&last(3600.0)), Hour::Outside, set),
                None,
                "outside its hours a measure began for other than a clear asked for"
            );
        }
    }

    #[test]
    fn one_measure_is_made_in_its_hours_and_one_cut_short_or_owed_a_source_goes_on_in_them() {
        let none = |_: &mut Asks<'_>| {};
        let hour = Hour::Within(3600.0);
        // Begun a minute into these hours, and a second before them.
        assert_eq!(
            why(Some(&last(3540.0)), hour, &none),
            None,
            "a second measure began in the hours of the first"
        );
        assert_eq!(
            why(Some(&last(3600.0)), hour, &none),
            None,
            "one begun the second its hours did wasn't taken as theirs"
        );
        assert_eq!(
            why(Some(&last(3601.0)), hour, &none),
            Some(Why::Hours),
            "one begun before its hours stood for theirs"
        );
        assert_eq!(
            why(Some(&last(-5.0)), hour, &none),
            Some(Why::Hours),
            "one kept from ahead of now, the clock set back, stood for these hours'"
        );
        let cut = |asks: &mut Asks<'_>| asks.cut_short = true;
        let source = |asks: &mut Asks<'_>| asks.unsized_source = true;
        assert_eq!(
            (
                why(Some(&last(3540.0)), hour, &cut),
                why(Some(&last(3540.0)), hour, &source)
            ),
            (Some(Why::CutShort), Some(Why::Unsized)),
            "in its hours one cut short, or owed a new source, didn't go on"
        );
    }

    #[test]
    fn a_clear_asked_for_is_measured_at_once_at_any_hour() {
        let asked = |asks: &mut Asks<'_>| asks.asked = true;
        for hour in [Hour::Outside, Hour::Within(60.0), Hour::Any] {
            assert_eq!(
                why(Some(&last(60.0)), hour, &asked),
                Some(Why::Asked),
                "a clear asked for waited at {hour:?}"
            );
        }
    }

    #[test]
    fn with_no_hours_a_measure_goes_by_how_far_the_disks_moved_as_before() {
        let none = |_: &mut Asks<'_>| {};
        assert_eq!(
            why(Some(&last(600.0)), Hour::Any, &none),
            None,
            "ten minutes after the last, the disks still"
        );
        assert_eq!(
            why(Some(&last(RESTS)), Hour::Any, &none),
            Some(Why::Moved),
            "a day after the last"
        );
        assert_eq!(why(None, Hour::Any, &none), Some(Why::Moved), "the first");
    }

    // A night's measure beginning seconds earlier than the one before
    // found every costly place under a day old: resting a day, each
    // would say the night before's size every other night.
    #[test]
    fn a_walk_rests_within_its_hours_only_if_made_in_them_and_a_day_at_any_other() {
        for (hour, rests) in [
            (Hour::Within(90.0), 90.0),
            (Hour::Within(2.0 * RESTS), RESTS),
            (Hour::Outside, RESTS),
            (Hour::Any, RESTS),
        ] {
            let within = hour.rests();
            assert!(
                (within - rests).abs() < f64::EPSILON,
                "at {hour:?} a walk rests {within} s, not {rests}"
            );
        }
        let night = Hours::parse("01:30-07:00").unwrap();
        assert_eq!(Hour::at(None, NOW), Hour::Any, "with no hours, any is one");
        // Local time is the test's own, so by the hours' own word.
        let by_hours = night.held_for_at(NOW).map_or(Hour::Outside, Hour::Within);
        assert_eq!(Hour::at(Some(night), NOW), by_hours, "by the hours named");
    }

    #[test]
    fn each_reason_reads_as_a_line_of_the_log_says_it() {
        let night = Hours::parse("01:30-07:00").unwrap();
        let said = [
            Why::Asked,
            Why::CutShort,
            Why::Unsized,
            Why::Hours,
            Why::Moved,
        ]
        .map(|why| why.words(Some(night)));
        assert_eq!(
            said,
            [
                "a clear having been asked for",
                "the last having been cut short",
                "a source being new since the last",
                "the first in its hours, 01:30-07:00",
                "the disks having moved, or hours passed, since the last",
            ],
            "a measure's reason isn't said as it was"
        );
    }

    // A machine that sleeps through its hours never measures: said,
    // once a day, rather than each holder's size ageing unsaid.
    #[test]
    fn a_measure_its_hours_kept_waiting_two_days_is_said_once_a_day() {
        let night = Hours::parse("01:30-07:00").unwrap();
        let never = waits(None, night, NOW, None);
        assert_eq!(
            never.as_deref(),
            Some(
                "what holds the disks is measured in its hours, 01:30-07:00, and hasn't \
                 been yet: until then no holder is sized"
            ),
            "a guard that never measured, waiting for its hours, doesn't say so"
        );
        let stale = last(3.0 * RESTS);
        assert_eq!(
            waits(Some(&stale), night, NOW, None).as_deref(),
            Some(
                "what holds the disks was last measured 3 days ago, no measure having \
                 begun in its hours, 01:30-07:00, since: each holder's size is that old"
            ),
            "a measure three days old, its hours never met, isn't said"
        );
        let short = last(2.0 * RESTS - 1.0);
        assert_eq!(
            waits(Some(&short), night, NOW, None),
            None,
            "a measure under two days old is said to wait"
        );
        assert!(
            waits(Some(&last(2.0 * RESTS)), night, NOW, None).is_some(),
            "a measure two days old, its hours never met, isn't said"
        );
        assert_eq!(
            waits(Some(&stale), night, NOW, Some(NOW - RESTS + 1.0)),
            None,
            "said again within a day"
        );
        assert!(
            waits(Some(&stale), night, NOW, Some(NOW - RESTS)).is_some(),
            "not said again a day on"
        );
    }
}
