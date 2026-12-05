//! The loop's open findings on each axis, from the ledger `cadence day`
//! keeps as findings.jsonl (findings.rs): what a day found worse, with its
//! owner and whether the day found its owner not on it, never a date,
//! since Joel's order says what's taken first (4 December); only a must's
//! outside time is read by the clock, as the day reads it. Each axis's
//! page lists its own beside
//! its readings, so what's out of spec and what's being done about it sit
//! together. It only reads the ledger; the daily run alone writes it.

use std::fs;
use std::path::Path;

use super::Axis;
use crate::findings::Entry;
use crate::owe::beats_an_outside_time;

/// An open finding as its axis keeps it: said, and whether its owner
/// isn't on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Open {
    pub late: bool,
    pub said: String,
}

/// Gives each of `axes` its open findings from `all` at `now`, those whose
/// owner isn't on it or past an outside time first, each said with `sep`
/// between its parts.
pub fn attach(axes: &mut [Axis], all: &[Entry], now: i64, sep: &str) {
    for axis in axes {
        axis.findings = on(all, axis.name, now)
            .iter()
            .map(|entry| Open {
                late: marked(entry, now),
                said: said(entry, now, sep),
            })
            .collect();
    }
}

/// Whether `entry` is past an outside time at `now`: said so by the day,
/// or a must whose outside time has gone by since, read by the clock as
/// the security count reads a must it counts (holes aside), so the two
/// agree on it before the day's next run.
fn past(entry: &Entry, now: i64) -> bool {
    entry.said_past == Some(entry.due) || (beats_an_outside_time(entry) && entry.due < now)
}

/// Whether `entry` is marked at `now`: its owner not on it, as the day
/// last found, or past an outside time.
fn marked(entry: &Entry, now: i64) -> bool {
    entry.late || past(entry, now)
}

/// The open findings in the ledger in `folder`. A line that isn't an entry
/// is left out, as the daily run leaves it out, and no ledger is none.
pub fn gather(folder: &Path) -> Vec<Entry> {
    fs::read_to_string(folder.join(crate::findings::KEPT))
        .map(|text| open(&text))
        .unwrap_or_default()
}

fn open(text: &str) -> Vec<Entry> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<Entry>(line).ok())
        .filter(|entry| entry.open)
        .collect()
}

/// The open findings on `axis` at `now`, those marked first, then by key.
fn on(all: &[Entry], axis: &str, now: i64) -> Vec<Entry> {
    let mut on: Vec<Entry> = all.iter().filter(|e| e.axis == axis).cloned().collect();
    on.sort_by(|a, b| {
        marked(b, now)
            .cmp(&marked(a, now))
            .then_with(|| a.key.cmp(&b.key))
    });
    on
}

/// One finding as its axis's page says it: what the day said, who has it,
/// when it was found, and whether the day found its owner not on it or
/// it's past an outside time at `now`.
fn said(entry: &Entry, now: i64, sep: &str) -> String {
    let owner = entry.owner.as_deref().unwrap_or("no owner yet");
    let on_it = if past(entry, now) {
        format!("{sep}past its outside time")
    } else if entry.late {
        format!("{sep}its owner not on it")
    } else {
        String::new()
    };
    format!(
        "{}{sep}{owner}{sep}found {}{on_it}",
        entry.words, entry.first
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(key: &str, axis: &str, late: bool, open: bool) -> String {
        format!(
            concat!(
                r#"{{"key":"{}","owner":"80ECO2","first":"2026-11-12","last":"2026-11-12","#,
                r#""last_to":0,"due":0,"words":"{} rose","axis":"{}","evidence":"","#,
                r#""fell_when":"","open":{},"told":null,"late":{}}}"#
            ),
            key, key, axis, open, late
        )
    }

    #[test]
    fn only_open_entries_are_read_and_a_bad_line_is_left_out() {
        let text = [
            line("crashes:chrome", "quality", false, true),
            "not an entry".to_owned(),
            line("crashes:nix", "quality", false, false),
        ]
        .join("\n");
        let keys: Vec<String> = open(&text).into_iter().map(|e| e.key).collect();
        assert_eq!(keys, ["crashes:chrome"]);
    }

    #[test]
    fn an_axis_has_its_own_findings_those_not_on_it_first() {
        let text = [
            line("crashes:chrome", "quality", false, true),
            line("units", "quality", true, true),
            line("crashes:biome", "quality", false, true),
            line("merge-to-on", "time to done", true, true),
        ]
        .join("\n");
        let all = open(&text);
        let keys: Vec<String> = on(&all, "quality", 0).into_iter().map(|e| e.key).collect();
        assert_eq!(keys, ["units", "crashes:biome", "crashes:chrome"]);
        assert!(on(&all, "stress", 0).is_empty(), "stress has no findings");
    }

    #[test]
    fn a_finding_says_who_has_it_and_whether_they_are_on_it_with_no_date() {
        let mut entry = open(&line("units", "quality", false, true)).remove(0);
        entry.due = 1_794_506_400;
        let now = entry.due + 1;
        assert_eq!(
            said(&entry, now, " · "),
            "units rose · 80ECO2 · found 2026-11-12",
            "a finding its owner may be on was said with a date or as not on it"
        );
        entry.owner = None;
        entry.late = true;
        assert_eq!(
            said(&entry, now, " · "),
            "units rose · no owner yet · found 2026-11-12 · its owner not on it",
            "a finding the day found its owner not on wasn't said so"
        );
        entry.said_past = Some(entry.due - 1);
        assert_eq!(
            said(&entry, now, " · "),
            "units rose · no owner yet · found 2026-11-12 · its owner not on it",
            "a must filed again with a new outside time read as past it from its old one"
        );
        entry.said_past = Some(entry.due);
        assert_eq!(
            said(&entry, now, " · "),
            "units rose · no owner yet · found 2026-11-12 · past its outside time",
            "a must past its outside time was said as its owner not on it"
        );
    }

    /// A must whose outside time has gone by reads past it, and first, as
    /// the security count reads it, before the day says so; one just
    /// before it doesn't.
    #[test]
    fn a_must_past_its_outside_time_is_marked_before_the_day_says_it() {
        let mut must = open(&line("security:s1", "safety", false, true)).remove(0);
        must.kind = Some("must".to_owned());
        "filed by S with `cadence owe`".clone_into(&mut must.evidence);
        must.due = 1_794_506_400;
        let other = open(&line("a-first-by-key", "safety", false, true)).remove(0);
        let all = [must.clone(), other];
        let clean = "security:s1 rose · 80ECO2 · found 2026-11-12";
        let order = |now: i64| -> Vec<String> {
            on(&all, "safety", now).into_iter().map(|e| e.key).collect()
        };
        assert_eq!(
            (
                said(&must, must.due + 1, " · "),
                order(must.due + 1),
                said(&must, must.due, " · "),
                order(must.due),
            ),
            (
                format!("{clean} · past its outside time"),
                vec!["security:s1".to_owned(), "a-first-by-key".to_owned()],
                clean.to_owned(),
                vec!["a-first-by-key".to_owned(), "security:s1".to_owned()],
            ),
            "a must past its outside time read clean or below the rest until the day ran"
        );
    }

    #[test]
    fn no_ledger_is_no_findings() {
        assert!(
            gather(Path::new("/nonexistent")).is_empty(),
            "no ledger, no findings"
        );
    }
}
