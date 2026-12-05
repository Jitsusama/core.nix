//! The loop's open findings on each axis, from the ledger `cadence day`
//! keeps as findings.jsonl (findings.rs): what a day found worse, with its
//! owner and whether the day found its owner not on it, never a date,
//! since Joel's order says what's taken first (4 December). Each axis's
//! page lists its own beside
//! its readings, so what's out of spec and what's being done about it sit
//! together. It only reads the ledger; the daily run alone writes it.

use std::fs;
use std::path::Path;

use super::Axis;
use crate::findings::Entry;

/// An open finding as its axis keeps it: said, and whether its owner
/// isn't on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Open {
    pub late: bool,
    pub said: String,
}

/// Gives each of `axes` its open findings from `all`, those whose owner
/// isn't on it first, each said with `sep` between its parts.
pub fn attach(axes: &mut [Axis], all: &[Entry], sep: &str) {
    for axis in axes {
        axis.findings = on(all, axis.name)
            .iter()
            .map(|entry| Open {
                late: entry.late,
                said: said(entry, sep),
            })
            .collect();
    }
}

/// The open findings in the ledger in `folder`. A line that isn't an entry
/// is left out, as the daily run leaves it out, and no ledger is none.
pub fn gather(folder: &Path) -> Vec<Entry> {
    fs::read_to_string(folder.join("findings.jsonl"))
        .map(|text| open(&text))
        .unwrap_or_default()
}

fn open(text: &str) -> Vec<Entry> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<Entry>(line).ok())
        .filter(|entry| entry.open)
        .collect()
}

/// The open findings on `axis`, those whose owner isn't on it first, then
/// by key.
fn on(all: &[Entry], axis: &str) -> Vec<Entry> {
    let mut on: Vec<Entry> = all.iter().filter(|e| e.axis == axis).cloned().collect();
    on.sort_by(|a, b| b.late.cmp(&a.late).then_with(|| a.key.cmp(&b.key)));
    on
}

/// One finding as its axis's page says it: what the day said, who has it,
/// when it was found, and whether the day found its owner not on it.
fn said(entry: &Entry, sep: &str) -> String {
    let owner = entry.owner.as_deref().unwrap_or("no owner yet");
    let on_it = if entry.said_past == Some(entry.due) {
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
        let keys: Vec<String> = on(&all, "quality").into_iter().map(|e| e.key).collect();
        assert_eq!(keys, ["units", "crashes:biome", "crashes:chrome"]);
        assert!(on(&all, "stress").is_empty(), "stress has no findings");
    }

    #[test]
    fn a_finding_says_who_has_it_and_whether_they_are_on_it_with_no_date() {
        let mut entry = open(&line("units", "quality", false, true)).remove(0);
        entry.due = 1_794_506_400;
        assert_eq!(
            said(&entry, " · "),
            "units rose · 80ECO2 · found 2026-11-12",
            "a finding its owner may be on was said with a date or as not on it"
        );
        entry.owner = None;
        entry.late = true;
        assert_eq!(
            said(&entry, " · "),
            "units rose · no owner yet · found 2026-11-12 · its owner not on it",
            "a finding the day found its owner not on wasn't said so"
        );
        entry.said_past = Some(entry.due - 1);
        assert_eq!(
            said(&entry, " · "),
            "units rose · no owner yet · found 2026-11-12 · its owner not on it",
            "a must filed again with a new outside time read as past it from its old one"
        );
        entry.said_past = Some(entry.due);
        assert_eq!(
            said(&entry, " · "),
            "units rose · no owner yet · found 2026-11-12 · past its outside time",
            "a must past its outside time was said as its owner not on it"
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
