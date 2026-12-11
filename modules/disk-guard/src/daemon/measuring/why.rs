//! When a measure of what holds the disks begins, and why: in its
//! hours, once in each, or at once where a clear asked for it of
//! disks pressed since the last whole one. It
//! tells what holds a disk and takes nothing, so no state of a disk
//! asks it by day: on 10 December two read 7 GB each in three minutes
//! beside the person at the machine.

use crate::band::Band;
use crate::clock::stamp;
use crate::holders::owed::{Owed, WAITED};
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
    /// A clear someone asked for changed what holds disks that owed
    /// no measure, and its hours have come: it is the night's, cut
    /// short and gone on with as any of the night's is.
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
            (Why::Cleared, _) => {
                "a clear having been asked for on disks that owed no measure".to_owned()
            }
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
    /// seconds, where one is.
    pub cleared: Option<f64>,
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
    /// one owed for a clear alone counts as their having moved: it
    /// begins once the least spacing between measures allows, where
    /// begun at once, a run of clears minutes apart on healthy disks
    /// was a run of measures of every place back to back, by day.
    pub(super) fn why(&self, hour: Hour, now: f64) -> Option<Why> {
        if self.asked {
            return Some(Why::Asked);
        }
        let unread = |owed: f64| self.last.is_none_or(|last| last.at < owed);
        let unread = self.cleared.is_some_and(unread);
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

/// What keeps a measure waiting outside its hours: what the guard
/// owes of one, when the last to end whole began, in wall seconds,
/// and the hours it keeps to.
pub(super) struct Waiting<'a> {
    pub owed: &'a Owed,
    pub whole: Option<f64>,
    pub hours: Hours,
}

impl Waiting<'_> {
    /// What the guard's log says at `now` of the measure it owes and
    /// its hours keep waiting, and at which level: nothing where none
    /// is owed, as on disks healthy since the last whole one, and
    /// nothing within a day of when it last said so, but the warning
    /// where the plain line was the last said: that line, said a day
    /// and a half into the wait, kept the log's warning half a day
    /// behind the status's.
    ///
    /// One owed under two days waits as it is meant to, for a night
    /// it may yet have: it is said, plainly and with nothing to mend,
    /// only where no holder is sized at all. Read by the age of the
    /// last whole measure alone, disks healthy for a week that filled
    /// by day warned that the machine was never awake in its hours,
    /// and offered the setting that puts the read by day back.
    ///
    /// One owed two days or more is a warning, and says which it is:
    /// the last tried failed, its thread refused or ended without a
    /// word; each measure begun since was cut short; or none began,
    /// the guard not up in its hours or a writers' hold lasting
    /// through them. It goes by when one was first owed and not by the
    /// last begun: one begun and cut short each night, by a call that
    /// falls in its hours, kept the last begun under a day old while
    /// no size was newer than the week. Only the last two are mended
    /// by other hours: said of a thread that fails each night, any
    /// hour has the measure that falls over tried every half hour the
    /// disks move, by day. A failure says when it was, and one a day
    /// old or more says that none began since and is offered the
    /// hours too: what keeps the measure from being made by then is
    /// that none is tried, on a machine that slept through each night
    /// after the one its thread failed in.
    ///
    /// One owed for a clear alone is no warning however long it is
    /// owed: its folder's mark says it, with its date. Warned of,
    /// one clear by hand on healthy disks stood as a daily warning
    /// on a machine asleep through two of its nights, where the
    /// disks owed nothing and the hours wanted no mending.
    pub(super) fn says(&self, now: f64) -> Option<(&'static str, String)> {
        let since = self.owed.since?;
        let said = self.owed.waited;
        let warns = since + WAITED;
        let came_due = said.is_some_and(|said| said < warns) && warns <= now;
        if said.is_some_and(|said| (0.0..RESTS).contains(&(now - said))) && !came_due {
            return None;
        }
        let hours = self.hours;
        let owed_for = now - since;
        if owed_for < WAITED {
            return self.whole.is_none().then(|| {
                let line = format!(
                    "what holds the disks hasn't been measured whole yet and is next in \
                     its hours, {hours}: until then no holder is sized"
                );
                ("", line)
            });
        }
        if self.owed.for_clear {
            return None;
        }
        let began = self.owed.began.filter(|began| *began >= since);
        let failed = self.owed.failed.filter(|failed| *failed >= since);
        // The later of the two says how the last try went.
        let failed = failed.filter(|failed| began.is_none_or(|began| *failed >= began));
        let idle = failed.is_some_and(|failed| now - failed >= RESTS);
        let why = match (failed, began) {
            (Some(failed), _) => {
                let tried = format!(
                    "the last tried failed on {}, its thread refused or ended without a word",
                    stamp(failed)
                );
                if idle {
                    format!("{tried}, and none began in its hours, {hours}, since")
                } else {
                    format!("{tried}, as this log said then")
                }
            }
            (None, Some(_)) => format!(
                "each begun in its hours, {hours}, was cut short, by a writers' hold or \
                 the guard's own end"
            ),
            (None, None) => format!(
                "none began in its hours, {hours}, the guard not up in them or a writers' \
                 hold lasting through them"
            ),
        };
        let stands = self.whole.map_or_else(
            || "no holder is sized".to_owned(),
            |whole| {
                let days = (now - whole) / RESTS;
                format!("each holder's size is {days:.0} days old")
            },
        );
        let days = owed_for / RESTS;
        let mends = if failed.is_some() && !idle {
            ""
        } else {
            ": a machine never awake in its hours needs `holders.hours` set to hours it is \
             awake in, or to null for any hour"
        };
        let line = format!(
            "a measure of what holds the disks has been owed {days:.0} days and {why}, so \
             {stands}{mends}"
        );
        Some((crate::WARNING_LEVEL, line))
    }
}

#[cfg(test)]
mod tests {
    use super::{Asks, Hour, Waiting, Why, rest};
    use crate::band::Band;
    use crate::clock::stamp;
    use crate::holders::owed::Owed;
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

    /// What a guard says at `NOW` of a measure owed since `owed` seconds
    /// before, the last whole one begun `whole` seconds before and the
    /// last begun `began`, having last said so `said` seconds before.
    fn says(
        owed: Option<f64>,
        whole: Option<f64>,
        began: Option<f64>,
        said: Option<f64>,
    ) -> Option<(&'static str, String)> {
        let ago = |ago: Option<f64>| ago.map(|ago| NOW - ago);
        let owed = Owed {
            since: ago(owed),
            waited: ago(said),
            began: ago(began),
            ..Owed::default()
        };
        waits(&owed, ago(whole))
    }

    /// What a guard says at `NOW` of what it has `owed`, the last
    /// whole measure begun at `whole`.
    fn waits(owed: &Owed, whole: Option<f64>) -> Option<(&'static str, String)> {
        let hours = Hours::parse("01:30-07:00").unwrap();
        Waiting { owed, whole, hours }.says(NOW)
    }

    // One clear by hand on healthy disks, on a machine asleep through
    // two of its nights, stood as a daily warning that offered other
    // hours: the disks owed nothing, and the folder's mark said it.
    #[test]
    fn a_measure_owed_for_a_clear_alone_warns_of_nothing_however_long_it_waits() {
        let week = Some(NOW - 7.0 * RESTS);
        let pressed = Owed {
            since: Some(NOW - 3.0 * RESTS),
            ..Owed::default()
        };
        let cleared = Owed {
            for_clear: true,
            ..pressed.clone()
        };
        assert_eq!(
            (
                waits(&cleared, week),
                waits(&pressed, week).map(|(level, _)| level)
            ),
            (None, Some(crate::WARNING_LEVEL)),
            "a measure owed three days for a clear alone warns, or one a disk is owed doesn't"
        );
        // Unsized yet, it says so plainly as any does.
        let young = Owed {
            since: Some(NOW - 3600.0),
            for_clear: true,
            ..Owed::default()
        };
        assert!(
            waits(&young, None).is_some_and(|(level, _)| level.is_empty()),
            "a guard that never measured says nothing of the first a clear is owed"
        );
    }

    // Disks healthy for a week that filled at ten in the morning were
    // warned that the last measure was seven days old, the machine
    // never awake in its hours, and told to set the hours that put the
    // read by day back: it was awake each night, with nothing owed.
    #[test]
    fn a_measure_waiting_for_the_night_it_is_meant_for_is_no_warning() {
        let week = Some(7.0 * RESTS);
        assert_eq!(
            says(None, week, week, None),
            None,
            "disks healthy since the last whole measure say one waits"
        );
        assert_eq!(
            says(Some(3600.0), week, week, None),
            None,
            "a measure owed an hour, the last whole one a week old, is said to wait"
        );
        assert_eq!(
            says(Some(3600.0), None, None, None),
            Some((
                "",
                "what holds the disks hasn't been measured whole yet and is next in its \
                 hours, 01:30-07:00: until then no holder is sized"
                    .to_owned()
            )),
            "a guard that never measured doesn't say, plainly, that its first waits"
        );
    }

    // A machine that sleeps through its hours never measures: said,
    // once a day, rather than each holder's size ageing unsaid.
    #[test]
    fn a_measure_owed_two_days_is_a_warning_that_says_whether_any_began() {
        let mends = "a machine never awake in its hours needs `holders.hours` set to hours it \
                     is awake in, or to null for any hour";
        let days = 3.0 * RESTS;
        assert_eq!(
            says(Some(days), Some(days + 60.0), Some(days + 60.0), None),
            Some((
                crate::WARNING_LEVEL,
                format!(
                    "a measure of what holds the disks has been owed 3 days and none began \
                     in its hours, 01:30-07:00, the guard not up in them or a writers' hold \
                     lasting through them, so each holder's size is 3 days old: {mends}"
                )
            )),
            "a measure owed three days, none begun since, isn't warned of as that"
        );
        assert_eq!(
            says(Some(days), None, Some(3600.0), None),
            Some((
                crate::WARNING_LEVEL,
                format!(
                    "a measure of what holds the disks has been owed 3 days and each begun \
                     in its hours, 01:30-07:00, was cut short, by a writers' hold or the \
                     guard's own end, so no holder is sized: {mends}"
                )
            )),
            "a measure owed three days, each begun since cut short, isn't warned of as that"
        );
        // The edge, to the second.
        assert_eq!(
            says(Some(2.0 * RESTS - 1.0), Some(days), None, None),
            None,
            "a measure owed under two days is warned of"
        );
        let level = |said: Option<(&'static str, String)>| said.map(|(level, _)| level);
        assert_eq!(
            level(says(Some(2.0 * RESTS), Some(days), None, None)),
            Some(crate::WARNING_LEVEL),
            "a measure owed two days isn't warned of"
        );
        // Begun the second one was first owed, it began since.
        let since = says(Some(days), None, Some(days), None).unwrap_or_default();
        assert!(
            since.1.contains("each begun in its hours"),
            "one begun as it was first owed isn't one begun since: {}",
            since.1
        );
    }

    // A thread that fell over each night left the last begun at that
    // night's beginning, so the warning said a hold or the guard's end
    // cut each short; one refused at a limit on tasks through two
    // nights kept nothing as begun, so it said the guard wasn't up.
    // Neither happened, and both offered the hours that have a measure
    // that falls over tried every half hour by day.
    #[test]
    fn a_measure_whose_thread_failed_is_warned_of_as_that_and_offered_no_other_hours() {
        let days = 3.0 * RESTS;
        let owed = |began: Option<f64>, failed: Option<f64>| Owed {
            since: Some(NOW - days),
            began: began.map(|ago| NOW - ago),
            failed: failed.map(|ago| NOW - ago),
            ..Owed::default()
        };
        let failed = |ago: f64| {
            format!(
                "a measure of what holds the disks has been owed 3 days and the last tried \
                 failed on {}, its thread refused or ended without a word, as this log said \
                 then, so no holder is sized",
                stamp(NOW - ago)
            )
        };
        // Begun last night and ended without a word; and refused,
        // none begun.
        for (began, at) in [(Some(7200.0), 7100.0), (None, 3600.0)] {
            assert_eq!(
                waits(&owed(began, Some(at)), None),
                Some((crate::WARNING_LEVEL, failed(at))),
                "a thread that failed {at} s ago, the last begun {began:?} s ago"
            );
        }
        // Refused as early as it was first owed, and none tried in the
        // days since, the machine asleep through each night: what
        // keeps the measure from being made is that none is tried.
        let idle = waits(&owed(None, Some(days)), None).unwrap_or_default().1;
        let tried = format!("the last tried failed on {}, its thread", stamp(NOW - days));
        assert!(
            idle.contains(&tried)
                && idle.contains("and none began in its hours, 01:30-07:00, since, so")
                && idle.contains("needs `holders.hours` set"),
            "a failure days old with none tried since is said as: {idle}"
        );
        // One begun since the last failure was cut short, and one that
        // failed before the measure was owed says nothing of this one.
        for (began, at, says) in [
            (Some(3600.0), 7200.0, "each begun in its hours"),
            (None, days + 1.0, "none began in its hours"),
        ] {
            let said = waits(&owed(began, Some(at)), None).unwrap_or_default().1;
            assert!(
                said.contains(says) && said.contains("needs `holders.hours` set"),
                "a failure {at} s ago, the last begun {began:?} s ago, is said as: {said}"
            );
        }
    }

    // The plain line said a day and a half into the wait held the
    // warning back until a day after it, half a day after status
    // warned: the machine it is written for sleeps for long stretches.
    #[test]
    fn the_plain_line_said_within_the_day_holds_no_warning_back_once_it_comes_due() {
        let level =
            |owed: f64, said: f64| says(Some(owed), None, None, Some(said)).map(|(level, _)| level);
        assert_eq!(
            level(2.0 * RESTS, RESTS / 2.0),
            Some(crate::WARNING_LEVEL),
            "the plain line, said half a day before the warning came due, held it back"
        );
        assert_eq!(
            level(2.0 * RESTS - 1.0, RESTS / 2.0),
            None,
            "a second short of two days, the plain line is said twice within the day"
        );
        assert_eq!(
            level(2.5 * RESTS, RESTS / 2.0),
            None,
            "the warning, said as it came due, is said again within the day"
        );
    }

    // Said at each step, a guard waiting for its hours would write a
    // line every few seconds, all day; kept by the guard alone, each
    // one started by day said it anew.
    #[test]
    fn a_measure_kept_waiting_is_said_once_a_day_whichever_guard_said_it_last() {
        let days = Some(3.0 * RESTS);
        let said = [0.0, 5.0, RESTS - 1.0, RESTS, -5.0].map(|ago| {
            let first = says(Some(3600.0), None, None, Some(ago));
            (first.is_some(), says(days, days, None, Some(ago)).is_some())
        });
        assert_eq!(
            said,
            [
                (false, false),
                (false, false),
                (false, false),
                (true, true),
                (true, true)
            ],
            "a wait is said again within a day of when it was, or not a day on, or not \
             where it was said ahead of now, the clock set back since"
        );
    }
}
