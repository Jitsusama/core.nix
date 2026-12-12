//! When a measure of what holds the disks begins, and why: in its
//! hours, once in each, or at once where a clear asked for it of
//! disks pressed since the last whole one. It
//! tells what holds a disk and takes nothing, so no state of a disk
//! asks it by day: on 10 December two read 7 GB each in three minutes
//! beside the person at the machine.

use crate::band::Band;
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

/// How old a costly walk may be, in seconds, for its place to rest at
/// a measure begun at `hour` with the fullest disk in the band
/// `worst`: none on a disk nearly full, where which place grew is
/// worth every walk.
pub(super) fn rest(worst: Band, hour: Hour) -> Option<f64> {
    (worst < Band::NearlyFull).then(|| hour.rests())
}

/// Why a measure begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Why {
    /// A clear someone asked for changed what holds the disks, and no
    /// measure has begun since. In hours the disks owed no measure,
    /// and its hours have come: it is the night's, cut short and gone
    /// on with as any of the night's is. With none the least spacing
    /// between measures has passed, a disk pressed since or not.
    Cleared,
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
            (Why::Cleared, Some(_)) => {
                "a clear having been asked for on disks that owed no measure".to_owned()
            }
            // A disk pressed since the clear owes a measure of its
            // own, so with no hours the line says nothing of the disks.
            (Why::Cleared, None) => "a clear having been asked for that none has read".to_owned(),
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
    /// Since when a measure is owed for a clear alone, in wall
    /// seconds, where one is (`Owed::clear_unread`).
    pub cleared: Option<f64>,
    /// When the newest clear kept was made, in wall seconds
    /// (`Owed::clear_kept`), which a measure that keeps to no hours
    /// goes by.
    pub kept: Option<f64>,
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
    /// One owed for a clear alone begins in them though one has,
    /// where that began before it was owed: a clear made by night is
    /// read that night, and the one that reads it owes no other.
    /// With no hours kept to, it goes by how far the disks moved, and
    /// a clear no measure has begun since counts as their having
    /// moved, whatever is owed since: it begins once the least spacing
    /// between measures allows, where begun at once, a run of clears
    /// minutes apart on healthy disks was a run of measures of every
    /// place back to back, by day. A measure begun as one was owed
    /// for a clear has read it; one begun in the second a clear was
    /// made hasn't, the clear's pass coming after it in the step.
    pub(super) fn why(&self, hour: Hour, now: f64) -> Option<Why> {
        if self.asked {
            return Some(Why::Asked);
        }
        // No measure began since one was owed, or after a clear was
        // made: one begun in the second a clear was made hasn't read it.
        let none_since = |owed: f64| self.last.is_none_or(|last| last.at < owed);
        let none_after = |made: f64| self.last.is_none_or(|last| last.at <= made);
        // In hours a clear is read by what is owed for it alone: a
        // disk pressed since owes its own, in the same hours.
        let kept = hour == Hour::Any && self.kept.is_some_and(none_after);
        let unread = self.cleared.is_some_and(none_since) || kept;
        let due = match hour {
            Hour::Outside => return None,
            Hour::Within(_) if unread => return Some(Why::Cleared),
            // One kept from ahead of now, its clock set back since,
            // says nothing of these hours.
            Hour::Within(since) => self
                .last
                .is_none_or(|last| !(0.0..=since).contains(&(now - last.at)))
                .then_some(Why::Hours),
            Hour::Any => {
                let why = if unread { Why::Cleared } else { Why::Moved };
                crate::holders::due(self.last, now, self.used, unread).then_some(why)
            }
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

#[cfg(test)]
mod tests {
    use super::{Asks, Hour, Why, rest};
    use crate::band::Band;
    use crate::holders::owed::{Cleared, Owed};
    use crate::holders::{LastMeasure, MEASURED_AT_LEAST, MEASURED_EVERY, RESTS};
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
            asked: false,
        }
    }

    /// Why a measure begins at `NOW`, by what `set` asks beside the
    /// `last` one.
    fn why(last: Option<&LastMeasure>, hour: Hour, set: &dyn Fn(&mut Asks<'_>)) -> Option<Why> {
        let used = BTreeMap::new();
        let mut asks = Asks {
            asked: false,
            cleared: None,
            kept: None,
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

    // Each of the gate's sides was reached only through a guard's
    // cases, in hours and on Linux: that one begun since it was owed
    // has read it, which stops a measure whose thread failed from
    // beginning again at every step of the night, went unheld.
    #[test]
    fn a_measure_owed_for_a_clear_alone_begins_in_its_hours_where_none_began_since() {
        let cleared = |asks: &mut Asks<'_>| asks.cleared = Some(NOW - 60.0);
        let night = Hour::Within(3600.0);
        assert_eq!(
            [Some(&last(600.0)), None].map(|last| why(last, night, &cleared)),
            [Some(Why::Cleared); 2],
            "a clear made in a measure's hours isn't read in them where none began since"
        );
        assert_eq!(
            [30.0, 60.0].map(|ago| why(Some(&last(ago)), night, &cleared)),
            [None; 2],
            "a measure begun since a clear's was owed, or as it was, began another for it"
        );
        assert_eq!(
            why(Some(&last(600.0)), Hour::Outside, &cleared),
            None,
            "a measure owed for a clear alone began outside its hours"
        );
    }

    // With no hours every clear by hand on healthy disks began a
    // whole measure at once, past the spacing every other is held to:
    // a run of clears minutes apart was a run of measures by day.
    #[test]
    fn with_no_hours_a_measure_owed_for_a_clear_alone_waits_for_the_spacing_and_no_longer() {
        let cleared = |asks: &mut Asks<'_>| asks.cleared = Some(NOW - 60.0);
        let none = |_: &mut Asks<'_>| {};
        // Three minutes' measure spaces the next five hours on.
        let spaced = 5.0 * 3600.0;
        assert_eq!(
            why(Some(&last(spaced - 1.0)), Hour::Any, &cleared),
            None,
            "a clear on healthy disks began a measure sooner than any other may"
        );
        assert_eq!(
            (
                why(Some(&last(spaced)), Hour::Any, &cleared),
                why(Some(&last(spaced)), Hour::Any, &none)
            ),
            (Some(Why::Cleared), None),
            "a clear waits longer than the spacing, as disks that hold still do, or still \
             disks are measured as soon as it allows"
        );
        assert_eq!(
            why(None, Hour::Any, &cleared),
            Some(Why::Cleared),
            "the first measure waits though a clear is owed one"
        );
        // One begun since it was owed has read it.
        let read = |asks: &mut Asks<'_>| asks.cleared = Some(NOW - spaced - 60.0);
        assert_eq!(
            why(Some(&last(spaced)), Hour::Any, &read),
            None,
            "a measure begun since a clear's was owed began another for it"
        );
    }

    // With no hours a clear kept is unread until a measure begins
    // after it, and one whose thread ended without a word began after
    // it: the clear stands as read, and the next measure goes by the
    // disks or the hours as that one's line says. Unread still, it
    // began the measure again as the least spacing ended, and whatever
    // felled the thread would again each half hour, at a walk of every
    // place a try. No case held which way it went.
    #[test]
    fn with_no_hours_a_clears_measure_whose_thread_failed_is_made_again_as_any_is() {
        // Why one begins now, the measure of a clear made a minute
        // before it having begun `ago` seconds back and failed.
        let after = |ago: f64| {
            let failed = LastMeasure {
                took: 0.0,
                ..last(ago)
            };
            let mut owed = Owed {
                asked: true,
                cleared: vec![Cleared {
                    path: "/a".into(),
                    at: failed.at - 60.0,
                }],
                ..Owed::default()
            };
            owed.notes(false, failed.at - 60.0);
            owed.begins(failed.at);
            owed.fails(failed.at + 5.0);
            assert_eq!(
                (owed.asked, owed.cleared.len()),
                (false, 1),
                "a measure that failed asks still, or let go of the folder it never sized"
            );
            let of_it = |asks: &mut Asks<'_>| {
                (asks.cleared, asks.kept) = (owed.clear_unread(), owed.clear_kept());
            };
            why(Some(&failed), Hour::Any, &of_it)
        };
        assert_eq!(
            after(MEASURED_EVERY + 60.0),
            None,
            "a clear's measure whose thread failed began again as the least spacing ended"
        );
        assert_eq!(
            after(MEASURED_AT_LEAST),
            Some(Why::Moved),
            "a clear's measure whose thread failed isn't made again once hours passed"
        );
    }

    // With no hours a clear was unread only while a measure was owed
    // for it alone, so a disk pressed inside the spacing made it count
    // no more. Read by the date it was made, one made in the step its
    // measure began is dated as that measure is, and read as the debt
    // is, it counted as read.
    #[test]
    fn with_no_hours_a_clear_kept_is_unread_until_a_measure_begins_after_it() {
        let spaced = 5.0 * 3600.0;
        let kept = |ago: f64| move |asks: &mut Asks<'_>| asks.kept = Some(NOW - ago);
        assert_eq!(
            [spaced + 60.0, spaced].map(|ago| why(Some(&last(spaced)), Hour::Any, &kept(ago))),
            [None, Some(Why::Cleared)],
            "a clear made before the last measure began is unread, or one made in the \
             second it began is read"
        );
        assert_eq!(
            [
                why(Some(&last(spaced - 1.0)), Hour::Any, &kept(60.0)),
                why(Some(&last(spaced)), Hour::Any, &kept(60.0)),
                why(None, Hour::Any, &kept(60.0)),
            ],
            [None, Some(Why::Cleared), Some(Why::Cleared)],
            "a clear kept doesn't wait for the spacing and no longer"
        );
        assert_eq!(
            why(Some(&last(60.0)), Hour::Within(3600.0), &kept(30.0)),
            None,
            "in hours a clear kept, nothing owed for it alone, began a second measure in them"
        );
        assert_eq!(
            [Hours::parse("01:30-07:00").ok(), None].map(|hours| Why::Cleared.words(hours)),
            [
                "a clear having been asked for on disks that owed no measure",
                "a clear having been asked for that none has read"
            ],
            "with no hours a disk pressed since owes its own, and the line says the disks \
             owed none"
        );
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
        assert_eq!(Hour::at(None, NOW), Hour::Any, "with no hours, any is one");
        // Local time is the test's own, so the hours are named around
        // it: the two that began ten minutes before `NOW`, to the
        // second, and the two that begin an hour after it.
        let minute = crate::clock::minute_of_day(NOW).expect("the test's time has a local minute");
        let named = |from: u32| {
            let (from, to) = ((minute + from) % 1440, (minute + from + 120) % 1440);
            let hours = format!(
                "{:02}:{:02}-{:02}:{:02}",
                from / 60,
                from % 60,
                to / 60,
                to % 60
            );
            Hours::parse(&hours).unwrap()
        };
        assert_eq!(
            Hour::at(Some(named(1430)), NOW),
            Hour::Within(600.0 + NOW.rem_euclid(60.0)),
            "ten minutes into its hours"
        );
        assert_eq!(
            Hour::at(Some(named(60)), NOW),
            Hour::Outside,
            "an hour before its hours"
        );
    }

    // The window a night's measure rests its places by reached the walk
    // through three hands, each proven apart and the joining of them by
    // nothing: a day's rest handed on instead passed every case.
    #[test]
    fn a_measure_rests_no_place_on_a_disk_nearly_full_and_by_its_hour_on_any_other() {
        let night = Hour::Within(90.0);
        for (worst, hour, rests) in [
            (Band::Healthy, night, Some(90.0)),
            (Band::Filling, night, Some(90.0)),
            (Band::Filling, Hour::Outside, Some(RESTS)),
            (Band::NearlyFull, night, None),
            (Band::CriticallyFull, Hour::Any, None),
        ] {
            assert_eq!(rest(worst, hour), rests, "in {worst:?} at {hour:?}");
        }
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
}
