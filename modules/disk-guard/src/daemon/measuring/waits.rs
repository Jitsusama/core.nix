//! What the guard's log says of a measure of what holds the disks that
//! its hours keep waiting, and at which level: nothing of one that
//! waits as it is meant to, and a warning of one owed two days.

use crate::clock::stamp;
use crate::holders::RESTS;
use crate::holders::owed::{Owed, WAITED, WEEK};
use crate::hours::Hours;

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
    /// owed: its folder's mark says it, with its date, and where no
    /// holder is sized, so none is there to mark, the plain line goes
    /// on being said each day. Silent there, a guard that never
    /// measured, on a machine asleep through its hours, said nothing
    /// from the third day while its status listed no holder. Warned of,
    /// one clear by hand on healthy disks stood as a daily warning
    /// on a machine asleep through two of its nights, where the
    /// disks owed nothing and the hours wanted no mending. Owed a
    /// week, it is said the once, plainly, with the folder and how
    /// the tries since went, as the warning says them: on a machine
    /// never awake in its hours nothing else in the log said why a
    /// folder cleared a week ago shows its old size.
    pub(super) fn says(&self, now: f64) -> Option<(&'static str, String)> {
        let since = self.owed.since?;
        let said = self.owed.waited;
        let warns = since + WAITED;
        let owed_for = now - since;
        let for_clear = self.owed.for_clear;
        // Each is said as it comes due, whatever was said within the
        // day: the warning where a disk is owed the measure, and the
        // week's line where a clear alone is.
        let week_due = for_clear && owed_for >= WEEK && !self.owed.week_said;
        let came_due = !for_clear && said.is_some_and(|said| said < warns) && warns <= now;
        let said_today = said.is_some_and(|said| (0.0..RESTS).contains(&(now - said)));
        if said_today && !came_due && !week_due {
            return None;
        }
        if week_due {
            return Some(("", self.week_line(now)));
        }
        let hours = self.hours;
        if owed_for < WAITED || for_clear {
            return self.whole.is_none().then(|| {
                let line = format!(
                    "what holds the disks hasn't been measured whole yet and is next in \
                     its hours, {hours}: until then no holder is sized"
                );
                ("", line)
            });
        }
        let (why, mended) = self.tried(now);
        let stands = self.whole.map_or_else(
            || "no holder is sized".to_owned(),
            |whole| {
                let days = (now - whole) / RESTS;
                format!("each holder's size is {days:.0} days old")
            },
        );
        let days = owed_for / RESTS;
        let mends = if mended {
            ": a machine never awake in its hours needs `holders.hours` set to hours it is \
             awake in, or to null for any hour"
        } else {
            ""
        };
        let line = format!(
            "a measure of what holds the disks has been owed {days:.0} days and {why}, so \
             {stands}{mends}"
        );
        Some((crate::WARNING_LEVEL, line))
    }

    /// How the tries since the measure was owed went, by `now`, and
    /// whether other hours mend it: the last tried failed, each begun
    /// was cut short, or none began. A thread that failed within the
    /// day is mended by no hours.
    fn tried(&self, now: f64) -> (String, bool) {
        let hours = self.hours;
        let (failed, began) = self.owed.tried();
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
        (why, failed.is_none() || idle)
    }

    /// What the log says, the once, of a measure owed for a clear
    /// alone a week or more: the first folder kept as cleared, how
    /// many more, and how the tries since went. It names the first,
    /// which is the one first cleared of those kept, whenever it was
    /// cleared again (`Owed::clears`), the week being counted from
    /// the first clear: the last cleared may be minutes old. Quoted,
    /// since any process of the account may name the folder of a
    /// clear. Said to wait for hours in which none began whatever
    /// was tried, a measure cut short each night, or a thread that
    /// failed, was told to mend hours it was awake in. One cut short
    /// in its hours is offered other hours, and not ones the machine
    /// is awake in, which it was.
    fn week_line(&self, now: f64) -> String {
        let cleared = &self.owed.cleared;
        let folder = cleared
            .first()
            .map_or_else(|| "a folder".to_owned(), |first| crate::quoted(&first.path));
        let more = match cleared.len().saturating_sub(1) {
            0 => String::new(),
            more => format!(" and {more} more"),
        };
        let (why, mended) = self.tried(now);
        let cut_short = matches!(self.owed.tried(), (None, Some(_)));
        let mends = match (mended, cut_short) {
            (false, _) => "",
            (true, true) => "; other hours, or null for any hour, have it measured",
            (true, false) => {
                "; hours the machine is awake in, or null for any hour, have it measured"
            }
        };
        format!(
            "what a clear asked for changed in {folder}{more} hasn't been measured in the \
             week since: on disks that owed no measure it waits for the measure's hours, \
             `holders.hours`, and {why}. Said this once{mends}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Waiting;
    use crate::clock::stamp;
    use crate::holders::RESTS;
    use crate::holders::owed::Owed;
    use crate::hours::Hours;

    const NOW: f64 = 1_796_900_000.0;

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
        let warned = waits(&pressed, week).unwrap_or_default();
        assert_eq!(
            (waits(&cleared, week), warned.0),
            (None, crate::WARNING_LEVEL),
            "a measure owed three days for a clear alone warns, or one a disk is owed doesn't"
        );
        assert!(warned.1.contains("has been owed 3 days"), "{}", warned.1);
        // Whatever became of the tries: one begun each night and cut
        // short, or one whose thread failed, is the disks' to warn
        // of, and a clear alone has its folder's mark.
        let tried = Owed {
            began: Some(NOW - RESTS),
            failed: Some(NOW - 2.0 * RESTS),
            ..cleared.clone()
        };
        assert_eq!(
            waits(&tried, week),
            None,
            "a measure owed for a clear alone warns once one began for it or failed"
        );
        // Past two days with no whole measure there is no holder to
        // mark, so the plain line goes on, once a day and no warning.
        let plain = waits(&cleared, None).unwrap_or_default();
        assert!(
            plain.0.is_empty() && plain.1.contains("hasn't been measured whole yet"),
            "a measure owed three days for a clear alone, none ever whole, is unsaid or \
             warned of: {}",
            plain.1
        );
        let said = Owed {
            waited: Some(NOW - RESTS + 60.0),
            ..cleared.clone()
        };
        assert_eq!(
            waits(&said, None),
            None,
            "the plain line of a clear's measure, none ever whole, is said twice in a day"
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

    // A guard that never measured, a clear its one debt, on a machine
    // asleep through its hours, said nothing from the third day while
    // its status listed no holder; and the week's line, held to once
    // a day with the plain one, would come up to a day late.
    #[test]
    fn a_clears_measure_none_ever_whole_says_the_week_as_it_comes_and_the_plain_line_after() {
        let week = Owed {
            since: Some(NOW - 7.0 * RESTS),
            for_clear: true,
            waited: Some(NOW - 3600.0),
            ..Owed::default()
        };
        assert!(
            waits(&week, None).is_some_and(|(level, line)| {
                level.is_empty()
                    && line.contains("changed in a folder hasn't been measured in the week since")
            }),
            "the week's line waits out the day the plain line was said in"
        );
        let told = Owed {
            week_said: true,
            ..week.clone()
        };
        assert_eq!(
            waits(&told, None),
            None,
            "the week's line said, the plain one follows it within the day"
        );
        let later = Owed {
            waited: Some(NOW - RESTS),
            ..told
        };
        assert!(
            waits(&later, None).is_some_and(|(level, line)| {
                level.is_empty() && line.contains("hasn't been measured whole yet")
            }),
            "the week's line said, a guard with no holder sized says nothing a day on"
        );
        assert_eq!(
            waits(&later, Some(NOW - 30.0 * RESTS)),
            None,
            "the week's line said, a guard with its holders sized says more of a clear's wait"
        );
        // Only a disk's debt is said again as its second day ends,
        // and only a clear's has the week's line.
        let turned = Owed {
            since: Some(NOW - 2.0 * RESTS - 60.0),
            ..week.clone()
        };
        assert_eq!(
            waits(&turned, None),
            None,
            "the plain line of a clear's measure is said again as its second day ends"
        );
        let pressed = Owed {
            for_clear: false,
            waited: None,
            ..week
        };
        let warned = waits(&pressed, None).unwrap_or_default();
        assert!(
            warned.0 == crate::WARNING_LEVEL && warned.1.contains("has been owed 7 days"),
            "a measure a disk is owed a week has the week's line of a clear, and no \
             warning: {}",
            warned.1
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

    // On a machine never awake in its hours a clear by hand on
    // healthy disks waits for good, and nothing in the log said why a
    // folder cleared a week ago shows its old size.
    #[test]
    fn a_measure_owed_a_week_for_a_clear_alone_is_said_once_with_its_folder_and_hours() {
        let mut owed = Owed::default();
        // Any process of the account may name a clear's folder.
        owed.clears(std::path::Path::new("/x/sc\nratch"), NOW - 8.0 * RESTS);
        owed.clears(std::path::Path::new("/x/build"), NOW - 7.0 * RESTS - 60.0);
        owed.notes(false, NOW - 7.0 * RESTS);
        let whole = Some(NOW - 9.0 * RESTS);
        let (level, line) = waits(&owed, whole).expect("a clear alone owed a week says nothing");
        assert_eq!(level, "", "a clear alone owed a week is a warning: {line}");
        let oldest = r#"changed in "/x/sc\nratch" and 1 more hasn't been measured in the week"#;
        assert!(
            line.contains(oldest)
                && line.contains("`holders.hours`, and none began in its hours, 01:30-07:00,")
                && line.ends_with("or null for any hour, have it measured"),
            "the week's line names no folder, the newest, or not its hours: {line}"
        );
        // Tried since, it says how that went, as the warning does: a
        // machine awake in its hours isn't told that none began.
        let told = |owed: Owed| waits(&owed, whole).map_or_else(String::new, |(_, line)| line);
        let cut = told(Owed {
            began: Some(NOW - RESTS),
            ..owed.clone()
        });
        let failed = told(Owed {
            failed: Some(NOW - 3600.0),
            ..owed.clone()
        });
        assert!(
            cut.contains("and each begun in its hours, 01:30-07:00, was cut short")
                && !cut.contains("none began")
                && cut.ends_with(
                    "Said this once; other hours, or null for any hour, have it measured"
                )
                && failed.contains("and the last tried failed on")
                && failed.ends_with("Said this once"),
            "the week's line says none began where one did, or offers hours the machine \
             is awake in where it was: {cut}, or offers a thread that failed other \
             hours: {failed}"
        );
        // Cleared again as the week ends, the folder that waited it
        // out is still the one named, and not one cleared a day ago.
        let mut again = Owed::default();
        again.clears(std::path::Path::new("/x/first"), NOW - 8.0 * RESTS);
        again.notes(false, NOW - 7.0 * RESTS);
        again.clears(std::path::Path::new("/x/later"), NOW - RESTS);
        again.clears(std::path::Path::new("/x/first"), NOW - 3600.0);
        again.notes(false, NOW - 1800.0);
        let named = told(again);
        assert!(
            named.contains(r#"changed in "/x/first" and 1 more hasn't been measured"#),
            "the week's line names a folder other than the first cleared: {named}"
        );
        let short = Owed {
            since: Some(NOW - 7.0 * RESTS + 1.0),
            ..owed.clone()
        };
        assert_eq!(
            waits(&short, whole),
            None,
            "a clear alone owed under a week says something"
        );
        // Said, it is kept so (`Owed::waits_said`), and a day on, or
        // a month, nothing more is.
        owed.waits_said(NOW);
        let later = |days: f64| {
            let (owed, hours) = (&owed, Hours::parse("01:30-07:00").unwrap());
            Waiting { owed, whole, hours }.says(NOW + days * RESTS)
        };
        assert_eq!(
            (later(0.0), later(1.0), later(30.0)),
            (None, None, None),
            "the week's line is said again"
        );
    }
}
