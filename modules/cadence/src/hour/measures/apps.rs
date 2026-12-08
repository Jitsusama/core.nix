//! How Joel's apps answer while the machine is under every pressure at
//! once, from apps-under-load's hourly read: a call's frames and freezes,
//! Chrome's and Slack's input to paint, and how fast the launcher opens.
//! Joel ranked these above everything else on 19 November ("have
//! everything be very quick to respond ... run insanely high quality
//! video and audio while the machine is totally under all the
//! pressures"), so the card leads with them and their drag comes first.

use std::path::Path;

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

/// What each figure's key opens with, before its name in the hour.
pub const FIGURE: &str = "apps:";

/// The key the one line takes when there's no hour to read.
pub const UNREAD: &str = "apps-under-load";

/// How many hours unread before it's a fault of its own: apps-under-load
/// leaves its hour unwritten while a call is on, and a working day of
/// calls runs no longer, so six hours with none is one that stopped.
pub const LOST: f64 = 6.0;

/// His apps' figures from apps-under-load's hour beside `state_home`, judged
/// by the clock as it's read, not as cadence's hour began: apps-under-load
/// may write it meanwhile, as cadence's ran 17 minutes at 03:10 on 26
/// November, and an hour dated after the clock it's judged by is unread.
#[must_use]
pub fn read(state_home: &Path) -> Vec<Measure> {
    // An hour unread is not taken as his apps fine: `apps` says there's no
    // hour, unjudged, when none comes.
    let text = std::fs::read_to_string(state_home.join(FILE)).ok();
    apps(text.as_deref(), crate::now_ms() / 1000)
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
#[must_use]
pub fn apps(text: Option<&str>, now: i64) -> Vec<Measure> {
    let read: Value = text
        .and_then(|text| serde_json::from_str(text).ok())
        .unwrap_or_default();
    let at = when(&read["at"]);
    let fresh = at.is_some_and(|at| at > now - STALE && at <= now);
    let figures: Vec<Measure> = if fresh {
        read["measures"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(figure)
            .collect()
    } else {
        Vec::new()
    };
    if figures.is_empty() {
        let says = if fresh {
            "his apps under load, unread: this hour holds no figure to read"
        } else {
            // apps-under-load leaves its hour unwritten while a call is on.
            "his apps under load, unread: no hour in 2 h, a call or a fault; hours since one"
        };
        let since = at.map(|at| super::hours_of((now - at).max(0)));
        return vec![Measure {
            key: UNREAD.to_owned(),
            class: Class::Apps,
            says: says.to_owned(),
            now: since.unwrap_or(0.0),
            target: since.map(|_| LOST),
            owner: OWNER.to_owned(),
            behind: Vec::new(),
        }];
    }
    figures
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
            read(home.path()).len(),
            5,
            "an hour written just before it was read went unread"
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
