//! How long the changes a repository merged took from their first edit to
//! their merge, the speed half of its health: a gate or a review that
//! grows slower shows here the day it does, as a file grown long shows in
//! measure.rs. A change's first edit is its first commit's author time,
//! which a rebase keeps, and its merge the merge commit's own time.
//!
//! And which files many of the day's changes had to touch: a file a tenth
//! of them changed is one every change queues on, rebasing over the
//! others' edits and waiting on their gates, so one becoming shared is
//! named the day it does, before it's felt in every change's wait.
//!
//! And how many files of behaviour a change had to touch: a design whose
//! pieces each stand alone lets a change touch few, so the median rising
//! is drift the day it starts. Its tests, its notes and the locks a tool
//! wrote aren't counted (see `behaves`): a repository that asks for a
//! test beside every change was read as wider than its own rule allows,
//! mycelium at four files against its three of behaviour (KP0L6A, 6
//! December). Core's 300 merges to 6 December touched a median of 6
//! files of any kind and 4 of behaviour, a tenth of them 10 or more.
//!
//! A day is its merges, or the newest `FEWEST_READ` of the week when it had
//! some but fewer, and none when it had none: on 1 December a quiet
//! repository's one slow merge stood for its day, read 154.2 minutes to
//! merge against 2.8 (WCJQSG 2c00afee). So "the day's" below means those.

use std::collections::BTreeMap;

/// A change merged into the line read: its merge commit, its title, when
/// its first commit was authored and when it merged, in Unix seconds, and
/// the files it changed.
#[derive(Debug, PartialEq)]
pub struct Merged {
    pub merge: String,
    pub title: String,
    pub first: i64,
    pub landed: i64,
    pub files: Vec<String>,
}

/// The fewest merges a day is read as, so one merge on a quiet day is a
/// tenth of its figure rather than all of it.
pub const FEWEST_READ: usize = 10;

/// A file is shared when at least this many of the day's changes touched
/// it, one in ten,
const SHARE: usize = 10;
/// and at least this many, so a day of three merges shares no file.
const FEWEST: usize = 5;

/// How many files the day's changes shared, and each with how many of
/// them touched it, most first; none when nothing merged.
pub fn shared_files(merged: &[Merged]) -> Option<(f64, Vec<String>)> {
    if merged.is_empty() {
        return None;
    }
    let mut touched: BTreeMap<&str, usize> = BTreeMap::new();
    for change in merged {
        for file in &change.files {
            *touched.entry(file).or_insert(0) += 1;
        }
    }
    let mut shared: Vec<(&str, usize)> = touched
        .into_iter()
        .filter(|(_, times)| *times >= FEWEST && times * SHARE >= merged.len())
        .collect();
    shared.sort_by_key(|(_, times)| std::cmp::Reverse(*times));
    let named: Vec<String> = shared
        .iter()
        .map(|(file, times)| format!("{file}: {times} of {} changes", merged.len()))
        .collect();
    let count = u32::try_from(shared.len()).unwrap_or(u32::MAX);
    Some((f64::from(count), named))
}

/// Whether a change to `path` changes what the repository does, read
/// from its name alone. Its tests don't: a file under a folder named
/// `tests`, `test` or `__tests__`, or one whose name says so, as
/// `tests.rs`, `x_tests.rs`, `x_test.go`, `test_x.py`, `x.test.ts` and
/// `x.spec.ts` do. Nor do its notes (`.md`) or a lock a tool wrote
/// (`.lock`). A file that keeps its tests beside its code is behaviour
/// whichever of the two a change touched: what was changed inside a
/// file isn't read.
pub fn behaves(path: &str) -> bool {
    let mut folders = path.split('/');
    let name = folders.next_back().unwrap_or(path);
    let stem = name.split('.').next().unwrap_or(name);
    let tests = folders.any(|folder| matches!(folder, "tests" | "test" | "__tests__"))
        || matches!(stem, "tests" | "test")
        || stem.ends_with("_tests")
        || stem.ends_with("_test")
        || stem.starts_with("test_")
        || name.contains(".test.")
        || name.contains(".spec.");
    let written = matches!(crate::measure::extension(path), "md" | "lock");
    !tests && !written
}

/// The day's median count of files of behaviour a change touched (see
/// `behaves`), and the widest changes with theirs, widest first. A
/// change of tests, notes or locks alone says nothing of how far a
/// change of behaviour has to reach, so it's left out: counted as none,
/// a day of lock moves would read as a design grown narrow. None when
/// no change merged touched any.
pub fn files_per_change(merged: &[Merged]) -> Option<(f64, Vec<String>)> {
    ranked(merged, " files", |change| {
        let behaving = change.files.iter().filter(|file| behaves(file)).count();
        (behaving > 0).then(|| f64::from(u32::try_from(behaving).unwrap_or(u32::MAX)))
    })
}

/// The day's median minutes from first edit to merge, and each change
/// with its minutes, slowest first; none when nothing merged.
pub fn edit_to_merge(merged: &[Merged]) -> Option<(f64, Vec<String>)> {
    ranked(merged, " min", |change| {
        Some(minutes(change.landed - change.first))
    })
}

/// The median of what `measure` gives each change it gives any for, and
/// those changes with theirs in `unit`, most first; none when it gave
/// none, as when nothing merged.
fn ranked(
    merged: &[Merged],
    unit: &str,
    measure: impl Fn(&Merged) -> Option<f64>,
) -> Option<(f64, Vec<String>)> {
    let mut each: Vec<(f64, &Merged)> = merged
        .iter()
        .filter_map(|change| Some((measure(change)?, change)))
        .collect();
    each.sort_by(|one, other| other.0.total_cmp(&one.0));
    let middle = each.len() / 2;
    let median = match each.len() {
        0 => return None,
        count if count % 2 == 1 => each[middle].0,
        _ => f64::midpoint(each[middle - 1].0, each[middle].0),
    };
    let named = each
        .iter()
        .map(|(figure, change)| {
            let short = change.merge.get(..12).unwrap_or(&change.merge);
            format!("{short} {}: {figure}{unit}", change.title)
        })
        .collect();
    Some((median, named))
}

/// Seconds as minutes to a tenth; a merge its edit's clock put before the
/// edit took none.
fn minutes(seconds: i64) -> f64 {
    let tenths = i32::try_from(seconds.max(0) / 6).unwrap_or(i32::MAX);
    f64::from(tenths) / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(merge: &str, first: i64, landed: i64) -> Merged {
        Merged {
            merge: merge.to_owned(),
            title: format!("Merge {merge}"),
            first,
            landed,
            files: Vec::new(),
        }
    }

    fn touching(files: &[&str]) -> Merged {
        Merged {
            files: files.iter().map(|file| (*file).to_owned()).collect(),
            ..change("a", 0, 0)
        }
    }

    #[test]
    fn a_file_a_tenth_of_the_days_changes_touched_is_shared() {
        let mut day: Vec<Merged> = (0..40)
            .map(|each| touching(&[&format!("own-{each}.rs")]))
            .collect();
        day.extend((0..5).map(|_| touching(&["table.nix", "list.json"])));
        day.extend((0..5).map(|_| touching(&["table.nix"])));
        day.extend((0..4).map(|_| touching(&["rare.md"])));
        let (shared, named) = shared_files(&day).expect("54 merges said nothing");
        assert!(
            (shared - 1.0).abs() < f64::EPSILON,
            "not only table.nix, 10 of 54, was shared: {shared}, {named:?}"
        );
        assert_eq!(
            named,
            ["table.nix: 10 of 54 changes"],
            "the shared file wasn't named with its count"
        );
    }

    #[test]
    fn a_few_changes_share_no_file() {
        let day: Vec<Merged> = (0..4).map(|_| touching(&["main.rs"])).collect();
        let (shared, _) = shared_files(&day).expect("four merges said nothing");
        assert!(shared.abs() < f64::EPSILON, "four changes shared {shared}");
        assert_eq!(shared_files(&[]), None, "no merges gave a figure");
    }

    #[test]
    fn the_figure_is_the_middle_change_and_each_is_named_slowest_first() {
        let day = [
            change("aaaaaaaaaaaaaaaa", 0, 600),
            change("bbbbbbbbbbbbbbbb", 0, 3600),
            change("cccccccccccccccc", 0, 1200),
        ];
        let (median, named) = edit_to_merge(&day).expect("three merges said nothing");
        assert!(
            (median - 20.0).abs() < f64::EPSILON,
            "the median was {median}"
        );
        assert_eq!(
            named,
            [
                "bbbbbbbbbbbb Merge bbbbbbbbbbbbbbbb: 60 min",
                "cccccccccccc Merge cccccccccccccccc: 20 min",
                "aaaaaaaaaaaa Merge aaaaaaaaaaaaaaaa: 10 min",
            ],
            "the changes weren't named slowest first"
        );
    }

    #[test]
    fn an_even_day_takes_the_two_middle_changes_mean() {
        let day = [change("a", 0, 600), change("b", 0, 1800)];
        let (median, _) = edit_to_merge(&day).expect("two merges said nothing");
        assert!(
            (median - 20.0).abs() < f64::EPSILON,
            "the median was {median}"
        );
    }

    #[test]
    fn the_figure_is_the_middle_changes_files_and_the_widest_are_named() {
        let mut day = vec![
            touching(&["a.rs"]),
            touching(&["a.rs", "b.rs", "c.rs", "d.rs"]),
            touching(&["a.rs", "b.rs"]),
        ];
        day[1].merge = "bbbbbbbbbbbbbbbb".to_owned();
        day[1].title = "Wide".to_owned();
        let (median, named) = files_per_change(&day).expect("three merges said nothing");
        assert!(
            (median - 2.0).abs() < f64::EPSILON,
            "the median was {median}"
        );
        assert_eq!(
            named.first().map(String::as_str),
            Some("bbbbbbbbbbbb Wide: 4 files"),
            "the widest change wasn't named first: {named:?}"
        );
        assert_eq!(files_per_change(&[]), None, "no merges gave a figure");
    }

    /// A change is as wide as the behaviour it touched: the tests that
    /// prove it, the notes that say it and a lock a tool wrote beside
    /// it widen none, whichever way the repository names them.
    #[test]
    fn a_changes_tests_notes_and_locks_are_no_files_of_its_behaviour() {
        let aside = [
            "tests/vm/launcher.py",
            "modules/cadence/tests/hour.rs",
            "node/test/carry.rs",
            "panels/__tests__/guard.ts",
            "modules/cadence/src/hour/stuck/tests.rs",
            "modules/code-health/src/attributes_tests.rs",
            "node/carry_test.go",
            "tools/test_reader.py",
            "panels/guard.test.ts",
            "panels/guard.spec.tsx",
            "README.md",
            "node/PROTOCOL.md",
            "flake.lock",
            "modules/cadence/Cargo.lock",
        ];
        let behaviour = [
            "modules/cadence/src/hour.rs",
            "modules/cadence/checks.nix",
            "node/src/attest.rs",
            "node/src/contests.rs",
            "tools/latest_reader.py",
            "tools/testbed/run.sh",
            "docs/protocol.txt",
            "Cargo.toml",
            "lock",
            "md",
        ];
        let read =
            |paths: &[&str]| -> Vec<bool> { paths.iter().map(|path| behaves(path)).collect() };
        assert_eq!(
            (read(&aside), read(&behaviour)),
            (vec![false; aside.len()], vec![true; behaviour.len()]),
            "a test, a note or a lock was read as behaviour, or behaviour as one of them"
        );
        let mut day = vec![
            touching(&["src/a.rs", "src/a/tests.rs", "README.md", "Cargo.lock"]),
            touching(&["flake.lock"]),
            touching(&["tests/a.rs", "README.md"]),
            touching(&["src/a.rs", "src/b.rs", "src/c.rs", "tests/c.rs"]),
        ];
        day[0].title = "One".to_owned();
        day[3].title = "Three".to_owned();
        let (median, named) =
            files_per_change(&day).expect("two changes of behaviour said nothing");
        assert!(
            (median - 2.0).abs() < f64::EPSILON,
            "the median of one file and three was {median}"
        );
        assert_eq!(
            named,
            ["a Three: 3 files", "a One: 1 files"],
            "a change wasn't named with its files of behaviour alone, or one of none was named"
        );
        assert_eq!(
            files_per_change(&day[1..3]),
            None,
            "a day whose changes touched no behaviour gave a figure"
        );
    }

    #[test]
    fn a_day_with_no_merge_has_no_figure() {
        assert_eq!(edit_to_merge(&[]), None, "no merges gave a figure");
    }

    #[test]
    fn a_merge_before_its_edit_took_no_time() {
        let (median, _) = edit_to_merge(&[change("a", 900, 600)]).expect("one merge said nothing");
        assert!(median.abs() < f64::EPSILON, "the median was {median}");
    }
}
