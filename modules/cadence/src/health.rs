//! Each repository's figures for the day, from the file code-health
//! writes (modules/code-health), so a repository getting messier is said
//! with the rest of the day. Core names no repository built on it: the
//! file says them, and a measure with `*` for the repository holds each.
//!
//! The day keeps them and says them, but files nothing for them: since
//! code-health's own hour judges each with a target set against it and
//! asks each folder's owner, the day asked the loop owner again of the same
//! figures against the days before, 20 asks on 30 November, and of rises
//! the targets accept, as WCJQSG ruled the suppressions' held where they
//! stood that day.

use std::collections::BTreeMap;

use crate::day::{Measure, measures};
use crate::findings::Entry;
use crate::judge::Finding;

/// Why the day asks nothing of a repository's figures, as a finding it
/// filed before is closed with.
pub const LEFT: &str = "expected: code-health's hour judges each repository's figure with a \
                        target set against it and asks each folder's owner, so the day no \
                        longer asks of them; a figure with none is judged once one is set";

/// The day's findings the ledger files: all but a repository's figures.
#[must_use]
pub fn to_file(worse: &[Finding]) -> Vec<Finding> {
    worse
        .iter()
        .filter(|f| !left_to_its_hour(&f.key))
        .cloned()
        .collect()
}

/// Whether `key` is a repository's figure, which the day files nothing for.
#[must_use]
pub fn left_to_its_hour(key: &str) -> bool {
    MEASURES.iter().any(|measure| measure.holds(key))
}

/// Closes each finding the day filed for a repository's figure while it
/// still did, saying why it's expected, or keeping the fix its owner
/// already said.
pub fn leave_to_its_hour(ledger: &mut [Entry]) {
    let filed = |e: &&mut Entry| e.open && e.kind.is_none() && left_to_its_hour(&e.key);
    for entry in ledger.iter_mut().filter(filed) {
        entry.open = false;
        entry.fixed.get_or_insert_with(|| LEFT.to_owned());
    }
}

/// Where each repository's figures are read from.
pub const HEALTH: &str = "code-health's ~/.local/state/code-health/<date>.json and its -named.json";

/// Each repository's measures, `*` standing for the repository.
pub const MEASURES: &[Measure] = &[
    Measure {
        key: "code.*.long-files",
        axis: "organization",
        evidence: HEALTH,
        says: "long files that don't say why",
        unit: "",
        bar: None,
        floor: 1.0,
    },
    Measure {
        key: "code.*.crowded-folders",
        axis: "organization",
        evidence: HEALTH,
        says: "crowded folders that don't say why",
        unit: "",
        bar: None,
        floor: 1.0,
    },
    Measure {
        key: "code.*.suppressions",
        axis: "quality",
        evidence: HEALTH,
        says: "lint suppressions",
        unit: "",
        bar: None,
        floor: 1.0,
    },
    Measure {
        key: "code.*.duplicated-lines",
        axis: "quality",
        evidence: HEALTH,
        says: "lines repeated from elsewhere",
        unit: "",
        bar: None,
        floor: 20.0,
    },
    Measure {
        key: "code.*.quarantined-tests",
        axis: "quality",
        evidence: HEALTH,
        says: "tests in quarantine",
        unit: "",
        bar: None,
        floor: 1.0,
    },
    Measure {
        key: "code.*.daemons-waiting",
        axis: "organization",
        evidence: HEALTH,
        says: "points of docs/daemons.md daemons still break",
        unit: "",
        bar: None,
        floor: 1.0,
    },
    // What a machine repository holds that core should, from the waiting
    // lists of the two rules core gives it (modules/code-health/src/owed.rs).
    Measure {
        key: "code.*.modules-for-core",
        axis: "organization",
        evidence: HEALTH,
        says: "modules any machine could use, waiting to come to core",
        unit: "",
        bar: None,
        floor: 1.0,
    },
    Measure {
        key: "code.*.module-lines-for-core",
        axis: "organization",
        evidence: HEALTH,
        says: "lines in the modules waiting to come to core",
        unit: "",
        bar: None,
        floor: 200.0,
    },
    Measure {
        key: "code.*.paths-into-core",
        axis: "organization",
        evidence: HEALTH,
        says: "lines reading inside core by a path",
        unit: "",
        bar: None,
        floor: 1.0,
    },
    Measure {
        key: "code.*.names-held",
        axis: "organization",
        evidence: HEALTH,
        says: "lines its lists let name what builds on it",
        unit: "",
        bar: None,
        floor: 1.0,
    },
    Measure {
        key: "code.*.edit-to-merge",
        axis: "time to done",
        evidence: HEALTH,
        says: "median time from a change's last commit to its merge",
        unit: " min",
        bar: None,
        floor: 5.0,
    },
    // A file a tenth of the day's changes touched is one each queues on.
    Measure {
        key: "code.*.shared-files",
        axis: "organization",
        evidence: HEALTH,
        says: "files a tenth of the day's changes, or the week's newest ten, touched",
        unit: "",
        bar: None,
        floor: 1.0,
    },
    // A design whose pieces stand alone lets a change touch few files;
    // its tests, notes and locks aren't counted, nor a change of those
    // alone (code-health's merges.rs). Counted so, a repository reads 2
    // to 5 files, so the floor is one file; a move is a fifth over its
    // median as well, which one file more is from 2 to 4 and not from 5.
    // The days before 6 December counted every file, so a week from
    // then is held against figures about a file higher. The count then
    // rose for some: a contract named in capitals, a file under a folder
    // named `test` and both paths of a move are behaviour, so for a few
    // days a repository of those reads a file over its own week, which
    // is the recount and no drift.
    Measure {
        key: "code.*.files-per-change",
        axis: "organization",
        evidence: HEALTH,
        says: "median count of files of behaviour among merged changes that touched any",
        unit: " files",
        bar: None,
        floor: 1.0,
    },
];

/// The figures in code-health's `{repo: {measure: figure}}`, as
/// `code.<repo>.<measure>`, those of a measure the day holds; a file
/// missing or unread gives none, as any unread source does.
#[must_use]
pub fn figures(json: &str) -> BTreeMap<String, f64> {
    let repos: BTreeMap<String, BTreeMap<String, f64>> =
        serde_json::from_str(json).unwrap_or_default();
    let mut figures = BTreeMap::new();
    for (repo, measures) in repos {
        for (measure, figure) in measures {
            figures.insert(format!("code.{repo}.{measure}"), figure);
        }
    }
    figures.retain(|key, _| {
        let one = BTreeMap::from([(key.clone(), 0.0)]);
        measures().any(|measure| !measure.read(&one).is_empty())
    });
    figures
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::Day;
    use crate::judge::judge;

    #[test]
    fn each_repositorys_figures_are_kept_by_its_name() {
        let figures = figures(
            r#"{"core.nix": {"long-files": 99, "unheard-of": 3},
                "harness": {"suppressions": 12, "shared-files": 2}}"#,
        );
        assert_eq!(
            figures,
            BTreeMap::from([
                ("code.core.nix.long-files".to_owned(), 99.0),
                ("code.harness.shared-files".to_owned(), 2.0),
                ("code.harness.suppressions".to_owned(), 12.0),
            ]),
            "a repository's figure was lost, or one no measure holds was kept"
        );
        assert!(
            super::figures("not json").is_empty(),
            "a file that isn't code-health's gave figures"
        );
    }

    #[test]
    fn a_repository_is_held_against_its_own_days_by_any_rise() {
        let day = |long: f64, other: f64| Day {
            figures: figures(&format!(
                r#"{{"core.nix": {{"long-files": {long}}}, "harness": {{"long-files": {other}}}}}"#
            )),
            ..Day::default()
        };
        let before: Vec<Day> = (0..3).map(|_| day(99.0, 5.0)).collect();
        let judged = judge(&day(101.0, 5.0), &before);
        let words: Vec<&str> = judged.worse.iter().map(|f| f.words.as_str()).collect();
        assert_eq!(
            words,
            ["core.nix's long files that don't say why went from 99 to 101"],
            "a repository's rise wasn't found, or another's level was"
        );
        assert_eq!(
            judged.read, 2,
            "each repository's figure wasn't read as one of its own: {judged:?}"
        );
        assert!(
            to_file(&judged.worse).is_empty(),
            "a repository's rise was filed, though its hour asks of it"
        );
        let oom = Finding {
            key: "oom.machine".to_owned(),
            bar: Some(0.0),
            before: None,
            now: 1.0,
            words: "a kill".to_owned(),
        };
        assert_eq!(
            to_file(&[judged.worse[0].clone(), oom.clone()]),
            [oom],
            "a finding of the machine's own wasn't filed"
        );
    }

    /// One file more per change is a move where it is a fifth over the
    /// days before as well, from 2 to 4 files and not from 5; half a
    /// file isn't one anywhere.
    #[test]
    fn a_file_more_per_change_is_a_move_where_it_is_a_fifth_over_too() {
        let day = |files: f64| Day {
            figures: figures(&format!(
                r#"{{"core.nix": {{"files-per-change": {files}}}}}"#
            )),
            ..Day::default()
        };
        let moved = |before: f64, now: f64| -> Vec<(String, f64)> {
            let days: Vec<Day> = (0..3).map(|_| day(before)).collect();
            let judged = judge(&day(now), &days);
            judged
                .worse
                .iter()
                .map(|f| (f.key.clone(), f.now))
                .collect()
        };
        let rise = |now: f64| vec![("code.core.nix.files-per-change".to_owned(), now)];
        assert_eq!(
            (moved(2.0, 3.0), moved(4.0, 5.0)),
            (rise(3.0), rise(5.0)),
            "one file more from two files, or from four, wasn't a move"
        );
        assert!(
            moved(2.0, 2.5).is_empty(),
            "half a file more, a fifth over two, was a move"
        );
        assert!(
            moved(5.0, 6.0).is_empty(),
            "one file more from five, no fifth over it, was a move"
        );
        assert_eq!(
            moved(5.0, 6.5),
            rise(6.5),
            "a file and a half more from five wasn't a move"
        );
    }

    fn entry(key: &str, kind: Option<&str>) -> Entry {
        serde_json::from_value(serde_json::json!({
            "key": key, "owner": "CGFUHT", "first": "2026-11-29", "last": "2026-11-30",
            "last_to": 0, "due": 0, "words": "went up", "axis": "quality",
            "evidence": HEALTH, "fell_when": "", "open": true, "told": null,
            "late": false, "kind": kind
        }))
        .expect("an entry")
    }

    #[test]
    fn a_repository_s_finding_is_closed_as_its_hour_s_and_no_other() {
        let mut ledger = vec![
            entry("code.core.nix.suppressions", None),
            entry("code.queued-on:modules/cadence", None),
            entry("code.mycelium.long-files", Some("must")),
            entry("oom.machine", None),
        ];
        leave_to_its_hour(&mut ledger);
        let open: Vec<(&str, bool, Option<&str>)> = ledger
            .iter()
            .map(|e| (e.key.as_str(), e.open, e.fixed.as_deref()))
            .collect();
        assert_eq!(
            open,
            [
                ("code.core.nix.suppressions", false, Some(LEFT)),
                ("code.queued-on:modules/cadence", true, None),
                ("code.mycelium.long-files", true, None),
                ("oom.machine", true, None),
            ],
            "a repository's finding stayed open, or another's closed"
        );
        assert!(
            LEFT.starts_with("expected: "),
            "its reason isn't said as expected"
        );
    }
}
