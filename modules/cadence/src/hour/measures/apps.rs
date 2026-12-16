//! How Joel's apps answer while the machine is under every pressure at
//! once, from apps-under-load's hourly read: a call's frames and freezes,
//! Chrome's and Slack's input to paint, and how fast the launcher opens.
//! Joel ranked these above everything else on 19 November ("have
//! everything be very quick to respond ... run insanely high quality
//! video and audio while the machine is totally under all the
//! pressures"), so the card leads with them and their drag comes first.

use std::path::Path;

use jiff::Timestamp;
use serde_json::Value;

use super::{Class, Measure};

pub mod timer;

/// Where apps-under-load writes its hour, beside the state home.
pub const FILE: &str = "apps-under-load/hour.json";

/// Who keeps apps-under-load and its figures (WCJQSG, 19 November).
const OWNER: &str = "5193FV";

/// How old an hour may be and still be read: two of them, so one missed
/// write is forgiven and a stopped one isn't taken for passing.
const STALE: i64 = 2 * 3600;

/// Where apps-under-load keeps when its hour's run last rested on
/// battery, beside the state home: `{"at": seconds}`. A run on battery
/// makes no test call, so no hour comes, by design and by no fault.
pub const RESTED: &str = "apps-under-load/on-battery.json";

/// What each figure's key opens with, before its name in the hour.
pub const FIGURE: &str = "apps:";

/// The key the one line takes when there's no hour to read.
pub const UNREAD: &str = "apps-under-load";

/// How the one line opens beside the figures of an hour a card read
/// before: see [`anew`] and [`read_before`].
const AGAIN: &str = "his apps under load, no new reading";

/// How many hours unread before it's a fault of its own: apps-under-load
/// leaves its hour unwritten while a call is on, and a working day of
/// calls runs no longer, so six hours with none is one that stopped.
pub const LOST: f64 = 6.0;

/// His apps' figures from apps-under-load's hour beside `state_home`, judged
/// by the clock as it's read, not as cadence's hour began: apps-under-load
/// may write it meanwhile, as cadence's ran 17 minutes at 03:10 on 26
/// November, and an hour dated after the clock it's judged by is unread.
/// `seen` is when the hour the last card read was written, and what comes
/// back beside the figures is that for the card after: see [`anew`].
#[must_use]
pub fn read(state_home: &Path, seen: Option<i64>) -> (Vec<Measure>, Option<i64>) {
    // An hour unread is not taken as his apps fine: `anew` says there's no
    // hour, unjudged, when none comes.
    let text = std::fs::read_to_string(state_home.join(FILE)).ok();
    // A rest unread is none: the hours with no figures then count from
    // the last hour, as on a machine that never rests.
    let rested = std::fs::read_to_string(state_home.join(RESTED))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|rest| when(&rest["at"]));
    anew(text.as_deref(), rested, crate::now_ms() / 1000, seen)
}

/// Each figure in apps-under-load's `hour.json`, written as code-health
/// writes its hour: `{"at": seconds, "measures": [{"measure", "now",
/// "target", "lower_is_better", "owner", "behind"}]}`. A figure better
/// higher, such as frames a second, is judged by how far short of its
/// target it falls, in its own units, so every line reads as at most a
/// target like the rest of the card. Each figure past its target is filed
/// with its own owner, so how one compares with another only says which
/// the drag line names. A figure with no reading, or that doesn't say
/// which way is better, is said unread rather than guessed or left out, so
/// a drag on it stays open until it reads again. With no hour, one older than two, or one
/// with no figure to read, a single line says which, judged once the last
/// hour read is `LOST` hours old. `now` is the clock as the hour is read:
/// see [`read`].
///
/// An hour written at `seen`, when the hour the last card read was, is
/// no new reading: apps-under-load leaves its hour unwritten while a
/// call is on, so the card after reads the same figures a second time,
/// and counted a drag among them as one more hour unmoved on the one
/// reading. Its figures still stand as the last known, so a drag on one
/// stays the drag, and one line more says when the hour was written,
/// judged by its age as an hour too old is; by that line the card
/// counts no hour more on the drag (see [`read_before`]). Beside the
/// figures comes when the hour read was written, for the card after to
/// be given as `seen`; an hour unread leaves `seen` as it was.
///
/// `rested` is when apps-under-load last made no call for a machine on
/// battery (see [`RESTED`]). A rest after the last hour, and not ahead
/// of the clock, is where the hours with no figures count from, so a
/// night on battery is no fault, and six hours with no hour after the
/// last rest still is. The one line says the rest while it's under two
/// hours old, and after that that no hour has come since it.
#[must_use]
pub fn anew(
    text: Option<&str>,
    rested: Option<i64>,
    now: i64,
    seen: Option<i64>,
) -> (Vec<Measure>, Option<i64>) {
    let read: Value = text
        .and_then(|text| serde_json::from_str(text).ok())
        .unwrap_or_default();
    let at = when(&read["at"]);
    let fresh = at.is_some_and(|at| at > now - STALE && at <= now);
    let mut figures: Vec<Measure> = if fresh {
        read["measures"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(figure)
            .collect()
    } else {
        Vec::new()
    };
    let kept = if fresh { at } else { seen };
    let hour = at.filter(|at| *at <= now);
    let rest = rested.filter(|rest| *rest <= now && hour.is_none_or(|hour| hour < *rest));
    let since = rest.or(at).map(|from| super::hours_of((now - from).max(0)));
    let line = |says: String| Measure {
        key: UNREAD.to_owned(),
        class: Class::Apps,
        says,
        now: since.unwrap_or(0.0),
        target: since.map(|_| LOST),
        owner: OWNER.to_owned(),
        behind: Vec::new(),
    };
    if figures.is_empty() {
        let says = match rest {
            _ if fresh => {
                "his apps under load, unread: this hour holds no figure to read".to_owned()
            }
            Some(rest) if rest > now - STALE => format!(
                "his apps under load, resting: this machine was on battery at {}, so no \
                 test call ran; hours since that rest",
                clock(rest)
            ),
            Some(rest) => format!(
                "his apps under load, unread: no hour since this machine rested on battery \
                 at {}, a call or a fault; hours since that rest",
                clock(rest)
            ),
            // apps-under-load leaves its hour unwritten while a call is on.
            None => "his apps under load, unread: no hour in 2 h, a call or a fault; hours \
                     since one"
                .to_owned(),
        };
        return (vec![line(says)], kept);
    }
    if fresh && at == seen {
        let written = clock(at.unwrap_or_default());
        figures.push(line(match rest {
            Some(rest) => format!(
                "{AGAIN}: the hour written at {written} wasn't written again, this machine \
                 on battery at {}; hours since that rest",
                clock(rest)
            ),
            None => format!(
                "{AGAIN}: the hour written at {written} wasn't written again, a call or a \
                 fault; hours since it"
            ),
        }));
    }
    (figures, kept)
}

/// Whether his apps' figures among `measures` are those of an hour a
/// card read before, as [`anew`]'s line beside them says: the card
/// holds a drag on one as it stood, counting no hour more on it.
#[must_use]
pub fn read_before(measures: &[Measure]) -> bool {
    measures
        .iter()
        .any(|m| m.key == UNREAD && m.says.starts_with(AGAIN))
}

/// His apps' figures as [`anew`] reads an hour no card has read before.
#[cfg(test)]
#[must_use]
pub fn apps(text: Option<&str>, now: i64) -> Vec<Measure> {
    anew(text, None, now, None).0
}

/// The second `at`, counted from 1970, as its hour and minute in UTC.
fn clock(at: i64) -> String {
    Timestamp::from_second(at).map_or_else(
        |_| "a time out of range".to_owned(),
        |at| at.strftime("%H:%MZ").to_string(),
    )
}

/// When an hour was read: seconds, whole or not, or an RFC 3339 moment.
#[expect(clippy::cast_possible_truncation, reason = "a time in seconds")]
fn when(at: &Value) -> Option<i64> {
    at.as_i64()
        .or_else(|| at.as_f64().map(|at| at as i64))
        .or_else(|| super::seconds(at))
}

/// One figure as a measure, or none without a name: one with no reading,
/// or no word on which way is better, is unjudged, since leaving it out
/// would read its drag as closed on a figure dropped. An unjudged line
/// names nothing under it, so one says what its hour wrote beside it, such
/// as why the kernel kept no time blocked, or else that it has no reading.
fn figure(m: &Value) -> Option<Measure> {
    let measure = m["measure"].as_str()?;
    let now = m["now"].as_f64();
    let lower = m["lower_is_better"].as_bool();
    let behind: Vec<String> = m["behind"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    let (Some(now), Some(lower)) = (now, lower) else {
        let why = if behind.is_empty() {
            "no reading, or which way is better unsaid".to_owned()
        } else {
            behind.join("; ")
        };
        return Some(Measure {
            key: format!("{FIGURE}{measure}"),
            class: Class::Apps,
            says: format!("{measure}, unread: {why}"),
            now: 0.0,
            target: None,
            owner: m["owner"].as_str().unwrap_or(OWNER).to_owned(),
            behind,
        });
    };
    let target = m["target"].as_f64();
    let (says, now, target) = match target {
        Some(target) if !lower => (
            format!("{measure} short of {}", super::super::lines::figure(target)),
            (target - now).max(0.0),
            Some(0.0),
        ),
        _ => (measure.to_owned(), now, target),
    };
    Some(Measure {
        key: format!("{FIGURE}{measure}"),
        class: Class::Apps,
        says,
        now,
        target,
        owner: m["owner"].as_str().unwrap_or(OWNER).to_owned(),
        behind,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_794_700_000;

    fn hour(at: i64) -> String {
        serde_json::json!({"at": at, "measures": [
            {"measure": "call fps p10", "now": 24.0, "target": 30.0,
             "lower_is_better": false, "owner": "5193FV", "behind": ["encoder starved"]},
            {"measure": "launcher open ms p99", "now": 180.0, "target": 120.0,
             "lower_is_better": true},
            {"measure": "freezes per 10 minutes", "now": 0.0, "target": 0.0,
             "lower_is_better": true},
            {"measure": "slack input to paint ms", "now": 90.0, "target": null,
             "lower_is_better": true},
            // Which way is better unsaid, so said unread, not guessed.
            {"measure": "chrome fps", "now": 20.0, "target": 60.0},
        ]})
        .to_string()
    }

    #[test]
    fn each_figure_reads_as_at_most_a_target_and_one_better_higher_by_its_shortfall() {
        let read = apps(Some(&hour(NOW - 600)), NOW);
        let lines: Vec<(&str, &str, f64, Option<f64>)> = read
            .iter()
            .map(|m| (m.key.as_str(), m.says.as_str(), m.now, m.target))
            .collect();
        assert_eq!(
            lines,
            [
                (
                    "apps:call fps p10",
                    "call fps p10 short of 30",
                    6.0,
                    Some(0.0)
                ),
                (
                    "apps:launcher open ms p99",
                    "launcher open ms p99",
                    180.0,
                    Some(120.0)
                ),
                (
                    "apps:freezes per 10 minutes",
                    "freezes per 10 minutes",
                    0.0,
                    Some(0.0)
                ),
                (
                    "apps:slack input to paint ms",
                    "slack input to paint ms",
                    90.0,
                    None
                ),
                (
                    "apps:chrome fps",
                    "chrome fps, unread: no reading, or which way is better unsaid",
                    0.0,
                    None
                ),
            ]
        );
        assert_eq!(read[0].behind, ["encoder starved"]);
        assert_eq!(
            read[1].owner, "5193FV",
            "its keeper, when a figure names none"
        );
        assert!(
            read.iter().all(|m| m.class == Class::Apps),
            "every figure is his apps'"
        );
    }

    #[test]
    fn an_hour_missing_torn_or_two_hours_old_is_unread_not_passing() {
        for text in [None, Some("{")] {
            let read = apps(text, NOW);
            assert_eq!(read.len(), 1, "one line for {text:?}");
            assert_eq!(read[0].target, None, "unjudged for {text:?}");
            assert!(read[0].says.contains("no hour in 2 h"), "{}", read[0].says);
        }
        let empty = apps(Some(r#"{"at": 1794700000, "measures": []}"#), NOW);
        assert_eq!(
            empty[0].says, "his apps under load, unread: this hour holds no figure to read",
            "a fresh hour with nothing in it isn't blamed on its age"
        );
        let old = apps(Some(&hour(NOW - STALE)), NOW);
        assert_eq!(old.len(), 1, "an hour two old is not read");
        assert_eq!(old[0].key, "apps-under-load");
        assert_eq!((old[0].now, old[0].target), (2.0, Some(LOST)), "its age");
        assert_eq!(old[0].past(), None, "two hours is a call, not yet a fault");
        let lost = apps(Some(&hour(NOW - 7 * 3600)), NOW);
        assert!(lost[0].past().is_some(), "seven hours unread is a fault");
        assert_eq!(apps(Some(&hour(NOW - STALE + 1)), NOW).len(), 5);
    }

    #[test]
    fn an_hour_written_after_cadences_began_is_read_by_the_clock_at_the_read() {
        // cadence's hour ran 17 minutes on 26 November, so apps-under-load
        // may write its hour after the run began; it's judged as it's read.
        let written = hour(NOW + 17 * 60);
        assert_eq!(
            apps(Some(&written), NOW + 17 * 60).len(),
            5,
            "an hour written as it was read went unread"
        );
        let by_the_start = apps(Some(&written), NOW);
        assert!(
            by_the_start.len() == 1 && by_the_start[0].says.contains("no hour in 2 h"),
            "an hour dated after the clock it's judged by was read: {by_the_start:?}"
        );
        // As the hour reads it, by the clock at the read, so an hour
        // written just now is read (#7554's round, F16).
        let home = tempfile::tempdir().expect("a state home");
        let at = home.path().join(FILE);
        std::fs::create_dir_all(at.parent().expect("its folder")).expect("its folder");
        std::fs::write(&at, hour(crate::now_ms() / 1000)).expect("an hour written now");
        assert_eq!(
            read(home.path(), None).0.len(),
            5,
            "an hour written just before it was read went unread"
        );
    }

    // On 11 December apps-under-load left its 21:35Z hour unwritten, and
    // the 22:12Z card read the 20:35Z hour a second time, so its launcher
    // figure was to count as a drag that «hasn't moved» on one reading.
    #[test]
    fn an_hour_the_last_card_read_is_no_new_reading_and_says_when_it_was_written() {
        let written = NOW - 5820;
        let (first, kept) = anew(Some(&hour(written)), None, NOW - 3600, None);
        assert_eq!(first.len(), 5, "an hour no card had read wasn't read");
        assert_eq!(kept, Some(written), "when it was written isn't kept");
        assert!(
            !read_before(&first),
            "an hour first read says it was read before"
        );
        let (again, kept) = anew(Some(&hour(written)), None, NOW, kept);
        assert_eq!(
            again[..5],
            first[..],
            "an hour read before lost the figures last known"
        );
        assert_eq!(again.len(), 6, "it says no line more: {again:?}");
        assert_eq!(again[5].key, UNREAD, "its line more is the unread one");
        assert_eq!(
            again[5].says,
            "his apps under load, no new reading: the hour written at 22:09Z wasn't written \
             again, a call or a fault; hours since it",
            "NOW less 5820 s is 22:09:40Z on 14 November 2026"
        );
        assert_eq!(
            (again[5].now, again[5].target),
            (super::super::hours_of(5820), Some(LOST)),
            "judged by its age, as an hour too old is"
        );
        assert!(
            read_before(&again),
            "the card isn't told it was read before"
        );
        assert_eq!(kept, Some(written), "the hour read before is forgotten");
        let (next, kept) = anew(Some(&hour(NOW - 60)), None, NOW, kept);
        assert_eq!(next.len(), 5, "an hour written since wasn't read");
        assert!(!read_before(&next), "a newer hour says it was read before");
        assert_eq!(kept, Some(NOW - 60), "the newer hour isn't the one kept");
        let (none, kept) = anew(None, None, NOW, kept);
        assert!(none[0].says.contains("no hour in 2 h"), "{}", none[0].says);
        assert_eq!(kept, Some(NOW - 60), "an hour unread forgot the last read");
    }

    const NO_HOUR: &str =
        "his apps under load, unread: no hour in 2 h, a call or a fault; hours since one";

    /// A row of the rests' table: its case, the hour read, how long ago
    /// the run rested, what the line says, its hours, whether a fault.
    type Rest<'a> = (&'a str, Option<&'a str>, Option<i64>, &'a str, f64, bool);

    // A machine on battery makes no test call (call-under-load's
    // src/power.rs), so its hours with no hour are meant: with the rest
    // unread, six of them filed a fault with the figures' keeper.
    #[test]
    fn hours_with_no_hour_count_from_a_rest_on_battery_after_the_last_hour() {
        let resting = "his apps under load, resting: this machine was on battery at 23:16Z, so \
                       no test call ran; hours since that rest";
        let since = |at: &str| {
            format!(
                "his apps under load, unread: no hour since this machine rested on battery at \
                 {at}, a call or a fault; hours since that rest"
            )
        };
        let (nine, three, ahead) = (hour(NOW - 9 * 3600), hour(NOW - 3 * 3600), hour(NOW + 600));
        let (at_3, at_7) = (since("20:46Z"), since("16:46Z"));
        // Each: the hour read, how long ago the run rested, in seconds,
        // then what the line says, its hours and whether it's a fault.
        let rows: [Rest; 8] = [
            (
                "a rest half an hour old",
                Some(&nine),
                Some(1800),
                resting,
                0.5,
                false,
            ),
            (
                "a rest three hours old",
                Some(&nine),
                Some(10800),
                &at_3,
                3.0,
                false,
            ),
            (
                "a rest seven hours old",
                Some(&nine),
                Some(25200),
                &at_7,
                7.0,
                true,
            ),
            (
                "a rest with no hour ever",
                None,
                Some(1800),
                resting,
                0.5,
                false,
            ),
            (
                "a rest before the hour",
                Some(&three),
                Some(14400),
                NO_HOUR,
                3.0,
                false,
            ),
            (
                "a rest ahead of the clock",
                Some(&nine),
                Some(-60),
                NO_HOUR,
                9.0,
                true,
            ),
            ("no rest", Some(&nine), None, NO_HOUR, 9.0, true),
            (
                "an hour ahead of the clock",
                Some(&ahead),
                Some(1800),
                resting,
                0.5,
                false,
            ),
        ];
        for (case, text, ago, says, hours, fault) in rows {
            let (read, kept) = anew(text, ago.map(|ago| NOW - ago), NOW, Some(7));
            assert_eq!(read.len(), 1, "{case}: one line, {read:?}");
            assert_eq!(read[0].key, UNREAD, "{case}: its key");
            assert_eq!(read[0].says, says, "{case}: what it says");
            assert_eq!(
                (read[0].now, read[0].target),
                (hours, Some(LOST)),
                "{case}: the hours it counts, against six"
            );
            assert_eq!(
                read[0].past().is_some(),
                fault,
                "{case}: whether it's a fault"
            );
            assert_eq!(kept, Some(7), "{case}: an hour unread forgot the last read");
        }
    }

    #[test]
    fn a_rest_leaves_a_new_hour_s_figures_be_and_says_why_one_wasn_t_written_again() {
        let (new, _) = anew(Some(&hour(NOW - 600)), Some(NOW - 300), NOW, None);
        assert_eq!(
            new.len(),
            5,
            "a rest added a line to an hour newly read: {new:?}"
        );
        let written = NOW - 5820;
        let (again, kept) = anew(Some(&hour(written)), Some(NOW - 1800), NOW, Some(written));
        assert_eq!(
            again.len(),
            6,
            "the figures last known and one line: {again:?}"
        );
        assert_eq!(
            again[5].says,
            "his apps under load, no new reading: the hour written at 22:09Z wasn't written \
             again, this machine on battery at 23:16Z; hours since that rest",
            "an hour unwritten for a rest is laid to a call or a fault"
        );
        assert_eq!(
            (again[5].now, again[5].target),
            (0.5, Some(LOST)),
            "counted from the rest"
        );
        assert!(
            read_before(&again),
            "the card isn't told it was read before"
        );
        assert_eq!(kept, Some(written), "the hour read before is forgotten");
    }

    #[test]
    fn the_rest_is_read_from_beside_the_hour_and_one_torn_is_none() {
        let home = tempfile::tempdir().expect("a state home");
        let now = crate::now_ms() / 1000;
        let at = home.path().join(FILE);
        std::fs::create_dir_all(at.parent().expect("its folder")).expect("its folder");
        std::fs::write(&at, hour(now - 9 * 3600)).expect("an hour nine old");
        let rest = home.path().join("apps-under-load/on-battery.json");
        std::fs::write(&rest, format!(r#"{{"at":{}}}"#, now - 1800)).expect("a rest");
        let (read, _) = super::read(home.path(), None);
        assert!(
            read.len() == 1
                && read[0]
                    .says
                    .contains("resting: this machine was on battery"),
            "a rest written beside the hour went unread: {read:?}"
        );
        assert_eq!(read[0].past(), None, "a night on battery is a fault");
        std::fs::write(&rest, "{").expect("a rest torn");
        let (read, _) = super::read(home.path(), None);
        assert_eq!(read[0].says, NO_HOUR, "a rest torn was taken as one");
        assert!(
            read[0].past().is_some(),
            "nine hours with no rest is no fault"
        );
    }

    #[test]
    fn a_figure_written_with_no_reading_is_said_unread_not_dropped() {
        let text = serde_json::json!({"at": NOW, "measures": [
            {"measure": "call fps p10", "now": null, "target": 30.0, "lower_is_better": false},
        ]})
        .to_string();
        let read = apps(Some(&text), NOW);
        assert_eq!(read.len(), 1, "the figure is kept, not the hour's one line");
        assert_eq!(read[0].key, "apps:call fps p10");
        assert_eq!(read[0].target, None, "unjudged, so a drag on it stays open");
        assert!(read[0].says.contains("unread"), "{}", read[0].says);
    }

    /// On 24 November core #6313's round found the card said only that
    /// Chrome's time blocked was unread, dropping why its hour gave.
    #[test]
    fn a_figure_unread_says_why_its_hour_gave() {
        let why = "Joel's Chrome: unread, since the kernel keeps no time blocked without \
                   kernel.sched_schedstats";
        let text = serde_json::json!({"at": NOW, "measures": [
            {"measure": "Chrome most blocked per 10 s p99 ms", "now": null, "target": 50.0,
                "lower_is_better": true, "behind": [why]},
        ]})
        .to_string();
        let read = apps(Some(&text), NOW);
        assert_eq!(
            read[0].says,
            format!("Chrome most blocked per 10 s p99 ms, unread: {why}"),
            "an unread figure dropped why its hour said it was unread"
        );
        assert_eq!(read[0].behind, [why], "its hour's lines weren't kept");
    }

    #[test]
    fn an_hour_read_at_a_fraction_or_a_moment_is_as_fresh() {
        let mut read: Value = serde_json::from_str(&hour(0)).expect("an hour");
        read["at"] = serde_json::json!(1_794_699_399.5);
        assert_eq!(
            apps(Some(&read.to_string()), NOW).len(),
            5,
            "seconds with a fraction"
        );
        let moment = jiff::Timestamp::from_second(NOW - 600).expect("a moment");
        read["at"] = serde_json::json!(moment.to_string());
        assert_eq!(
            apps(Some(&read.to_string()), NOW).len(),
            5,
            "an RFC 3339 moment"
        );
    }

    #[test]
    fn his_apps_lead_the_drag_ahead_of_his_misses() {
        let mut miss = apps(None, NOW).remove(0);
        miss.class = Class::Miss;
        miss.target = Some(0.0);
        miss.now = 3.0;
        let read = apps(Some(&hour(NOW - 600)), NOW);
        let mut all = vec![miss];
        all.extend(read);
        let drag = super::super::drag(&all).expect("two past their targets");
        assert_eq!(drag.class, Class::Apps, "his apps come before every class");
        // Six frames short of a target of nought is six times past it, and
        // the launcher's 180 against 120 half again: a call he can see
        // stutter leads, as it led his list.
        assert_eq!(drag.key, "apps:call fps p10", "the furthest past");
    }
}
