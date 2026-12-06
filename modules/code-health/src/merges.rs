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
//! wrote aren't counted where their names leave no doubt (see
//! `behaves`): a repository that asks for a test and a note beside every
//! change was read as wider than its own rule allows, mycelium at four
//! files against its three of behaviour (KP0L6A, 6 December). Core's 300
//! merges to 6 December touched a median of 6 files of any kind and 5 of
//! behaviour, a tenth of them 11 or more. Mycelium's `PROTOCOL.md`, in
//! 162 of its 200, is the contract its programs are held to and so
//! behaviour, by its owner's ruling that day: a note is one by a name
//! every repository gives its notes, never by its capitals.
//!
//! A day is its merges, or the newest `FEWEST_READ` of the week when it had
//! some but fewer, and none when it had none: on 1 December a quiet
//! repository's one slow merge stood for its day, read 154.2 minutes to
//! merge against 2.8 (WCJQSG 2c00afee). So "the day's" below means those,
//! but for files of behaviour, whose day is sized in the changes that
//! touched any (see `files_per_change`).

use std::collections::BTreeMap;

use crate::measure::Health;

/// The merges timed: those of the last day, so an hour's few merges don't
/// swing their medians.
const DAY: i64 = 24 * 60 * 60;
/// How far back a day of a few merges reads its newest `FEWEST_READ`, so
/// one doesn't stand for the day and none long gone still speaks.
const WEEK: i64 = 7 * DAY;

/// Puts each measure of a repository's merges into `health`, where it
/// has any, as of `now`: the last day's, or a day of few's newest
/// `FEWEST_READ` of the last week, as `read` gives the merges since a
/// time, widened to a fewest count no further back than another (see
/// `git::merged`). Its files of behaviour size their own day, which may
/// ask for the week whole (see `files_per_change`).
///
/// What couldn't be read is the error, in words that say which
/// measures it left out: a week unread leaves out files-per-change
/// alone, the other two being put already.
pub fn put(
    health: &mut Health,
    now: i64,
    read: impl Fn(i64, i64, usize) -> Result<Vec<Merged>, String>,
) -> Result<(), String> {
    let (since, back) = (now - DAY, now - WEEK);
    let merged =
        read(since, back, FEWEST_READ).map_err(|error| format!("merges left out: {error}"))?;
    let mut keep = |measure: &'static str, found: Option<(f64, Vec<String>)>| {
        if let Some((figure, named)) = found {
            health.figures.insert(measure, figure);
            health.named.insert(measure, named);
        }
    };
    keep("edit-to-merge", edit_to_merge(&merged));
    keep("shared-files", shared_files(&merged));
    let wide = files_per_change(&merged, since, || read(back, back, 0))
        .map_err(|error| format!("files-per-change left out, its week unread: {error}"))?;
    keep("files-per-change", wide);
    Ok(())
}

/// A change merged into the line read: its merge commit, its title, when
/// its first commit was authored and when it merged, in Unix seconds, and
/// the files it changed.
#[derive(Debug, Clone, PartialEq)]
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

/// The fewest changes of behaviour a figure of their files is given
/// for: a week that holds one or two is no design to read, and one
/// wide change would be its whole figure each hour of its day.
const FEWEST_JUDGED: usize = 3;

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
/// from its name alone, and so only where the name leaves no doubt: a
/// test or a note read as behaviour asks its owner a question, where
/// behaviour read as either hides the drift this is kept for.
///
/// Its tests don't: a file under a folder named `tests` or
/// `__tests__`, Go's `x_test.go`, which the language builds for tests
/// alone, and `x.test.ts` or `x.spec.ts`, with any of `SCRIPTS` for
/// its `ts`. So too, where the file is a program's (see `PROGRAMS`),
/// one under a folder named `test` and one named `tests` or `test`
/// before its dot: `test` alone also names an environment, so
/// `environments/test/main.tf` and `test.tfvars` are behaviour, as an
/// interface's `openapi.spec.yaml` is. Nor do its notes, a `.md`
/// whose whole name before that is `README`, in any case, or one of
/// `NOTES` in capitals, as a repository writes its own documents, or a
/// lock a tool wrote (`.lock`).
///
/// Everything else is behaviour. A name that only mentions tests is:
/// code-health's own `terraform_tests.rs` measures them, and nothing in
/// `x_tests.rs`, `x_test.py` or `test_x.py` tells tests of x from x
/// about tests. So is every other `.md`: one an agent is run by
/// (`SKILL.md`, `AGENTS.md`), a contract programs are held to
/// (mycelium's `PROTOCOL.md`), a prompt a program holds, which is
/// named for its subject in small letters, so `prompts/security.md`
/// is one, and so is a name with more before its `.md`, as
/// `TODO.prompt.md` and `security.instructions.md`. What that
/// costs is known: core's `x_tests.rs` and `x-test.sh` are counted, as
/// are a check's wiring in `checks.nix`, what it proves, kept in a
/// `.nix` file, its notes under `docs`, and a note about the work
/// that a repository names in small letters (`changelog.md`); a file
/// a program ships from under `tests` isn't, nor the rules core hands
/// other repositories from there, nor a `README.md` a measure reads.
/// A file that keeps its tests beside its
/// code is behaviour whichever of the two a change touched: what was
/// changed inside a file isn't read.
pub fn behaves(path: &str) -> bool {
    let mut folders = path.split('/');
    let name = folders.next_back().unwrap_or(path);
    let mut dotted = name.split('.');
    let stem = dotted.next().unwrap_or(name);
    let extension = crate::measure::extension(path).to_ascii_lowercase();
    let extension = extension.as_str();
    let program = PROGRAMS.contains(&extension);
    let script = SCRIPTS.contains(&extension);
    let marked = dotted.rev().nth(1);
    let tests = folders.any(|folder| match folder {
        "tests" | "__tests__" => true,
        "test" => program,
        _ => false,
    }) || (program && matches!(stem, "tests" | "test"))
        || name.ends_with("_test.go")
        || (script && matches!(marked, Some("test" | "spec")));
    // The three bytes of its `.md`, in whatever case, end its name.
    let whole = name.get(..name.len().saturating_sub(3)).unwrap_or(name);
    let note = extension == "md" && (whole.eq_ignore_ascii_case(README) || NOTES.contains(&whole));
    !tests && !note && extension != "lock"
}

/// The extensions a `.test.` or `.spec.` before them marks a test by.
const SCRIPTS: [&str; 6] = ["ts", "tsx", "js", "jsx", "mjs", "cjs"];

/// The extensions of a program's own files, which a folder or a file
/// named `test` holds tests in: under any other, `test` may name an
/// environment.
const PROGRAMS: [&str; 15] = [
    "rs", "go", "py", "rb", "sh", "java", "kt", "c", "h", "ts", "tsx", "js", "jsx", "mjs", "cjs",
];

/// A folder's own note, before `.md`, which is written in any case.
const README: &str = "README";

/// The other names a repository gives its notes about the work,
/// before `.md`, as it writes them, in capitals: in small letters each
/// is an ordinary word for a prompt or a lens (`security.md`,
/// `todo.md`), which a program or an agent is run by.
const NOTES: [&str; 11] = [
    "CHANGELOG",
    "CHANGES",
    "HISTORY",
    "LICENSE",
    "LICENCE",
    "NOTICE",
    "AUTHORS",
    "CONTRIBUTING",
    "CODE_OF_CONDUCT",
    "SECURITY",
    "TODO",
];

/// How many files of behaviour `change` touched (see `behaves`).
fn reach(change: &Merged) -> usize {
    change.files.iter().filter(|file| behaves(file)).count()
}

/// The median count of files of behaviour a change touched (see
/// `behaves`), and each change read with its count out of all the files
/// it touched, widest first. A change of tests, notes or locks alone
/// says nothing of how far a change of behaviour has to reach, so it
/// isn't read: counted as none, a day of lock moves would read as a
/// design grown narrow.
///
/// So the day is sized in changes of behaviour: those of `merged` that
/// landed since `since`, or, where they are some but fewer than
/// `FEWEST_READ`, the newest `FEWEST_READ` of `week`, the week's merges
/// newest first, which is asked for only then. One wide change among a
/// day's lock moves is then up to a tenth of its figure and not all of
/// it, as one slow merge is of a quiet day's time to merge. None when
/// no change that landed since `since` touched any behaviour, as on a
/// day nothing merged: a week's older changes don't speak for a day
/// that has none of its own. None too where the week holds fewer than
/// `FEWEST_JUDGED` of them, the day's among them. A `week` that can't
/// be read fails the whole, so no figure of the day's few stands in
/// unsaid.
pub fn files_per_change(
    merged: &[Merged],
    since: i64,
    week: impl FnOnce() -> Result<Vec<Merged>, String>,
) -> Result<Option<(f64, Vec<String>)>, String> {
    let behaving = |change: &&Merged| reach(change) > 0;
    let day: Vec<&Merged> = merged
        .iter()
        .filter(|change| change.landed >= since)
        .filter(behaving)
        .collect();
    let few = !day.is_empty() && day.len() < FEWEST_READ;
    let older = if few { week()? } else { Vec::new() };
    let read: Vec<&Merged> = if few {
        older.iter().filter(behaving).take(FEWEST_READ).collect()
    } else {
        day
    };
    if read.len() < FEWEST_JUDGED {
        return Ok(None);
    }
    Ok(ranked(
        &read,
        |change| f64::from(u32::try_from(reach(change)).unwrap_or(u32::MAX)),
        |change, wide| format!("{wide} of {} files", change.files.len()),
    ))
}

/// The day's median minutes from first edit to merge, and each change
/// with its minutes, slowest first; none when nothing merged.
pub fn edit_to_merge(merged: &[Merged]) -> Option<(f64, Vec<String>)> {
    let all: Vec<&Merged> = merged.iter().collect();
    ranked(
        &all,
        |change| minutes(change.landed - change.first),
        |_, took| format!("{took} min"),
    )
}

/// The median of what `measure` gives each of `merged`, and each change
/// with its own as `said` says it, most first; none when there are
/// none, as when nothing merged.
fn ranked(
    merged: &[&Merged],
    measure: impl Fn(&Merged) -> f64,
    said: impl Fn(&Merged, f64) -> String,
) -> Option<(f64, Vec<String>)> {
    let mut each: Vec<(f64, &Merged)> = merged
        .iter()
        .map(|change| (measure(change), *change))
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
            format!("{short} {}: {}", change.title, said(change, *figure))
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

    /// A change touching `files` that landed at `landed`.
    fn landing(landed: i64, files: &[&str]) -> Merged {
        Merged {
            landed,
            ..touching(files)
        }
    }

    /// The figure of a day whose week holds it alone.
    fn alone(day: &[Merged]) -> Option<(f64, Vec<String>)> {
        files_per_change(day, 0, || Ok(day.to_vec())).expect("the week couldn't be read")
    }

    /// A week that mustn't be asked for.
    fn unasked() -> Result<Vec<Merged>, String> {
        Err("the week was asked for".to_owned())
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
        let (median, named) = alone(&day).expect("three merges said nothing");
        assert!(
            (median - 2.0).abs() < f64::EPSILON,
            "the median was {median}"
        );
        assert_eq!(
            named.first().map(String::as_str),
            Some("bbbbbbbbbbbb Wide: 4 of 4 files"),
            "the widest change wasn't named first: {named:?}"
        );
        assert_eq!(alone(&[]), None, "no merges gave a figure");
    }

    /// The paths of `paths` read otherwise than `behaviour` says.
    fn misread(paths: &[&str], behaviour: bool) -> Vec<String> {
        paths
            .iter()
            .filter(|path| behaves(path) != behaviour)
            .map(|path| (*path).to_owned())
            .collect()
    }

    /// The tests that prove a change, the notes that say it and a lock
    /// a tool wrote beside it are none of its behaviour, where their
    /// names leave no doubt of what they are.
    #[test]
    fn a_file_named_beyond_doubt_a_test_a_note_or_a_lock_is_no_behaviour() {
        let aside = [
            "tests/vm/launcher.py",
            "modules/cadence/tests/hour.rs",
            "node/test/carry.rs",
            "panels/__tests__/guard.ts",
            "modules/cadence/src/hour/stuck/tests.rs",
            "tools/reader/test.py",
            "node/carry_test.go",
            "panels/guard.test.ts",
            "panels/guard.spec.tsx",
            "panels/guard.test.mjs",
            "README.md",
            "modules/cadence/README.md",
            "docs/Readme.md",
            "readme.md",
            "README.MD",
            "CHANGELOG.md",
            "CHANGES.md",
            "HISTORY.md",
            "LICENSE.md",
            "LICENCE.md",
            "NOTICE.md",
            "AUTHORS.md",
            "CONTRIBUTING.md",
            "CODE_OF_CONDUCT.md",
            "docs/SECURITY.md",
            "TODO.md",
            "tests/rules/held-counts.nix",
            "modules/quickshell/tests/notice.qml",
            "panels/__tests__/guard.snap",
            "flake.lock",
            "modules/cadence/Cargo.lock",
        ];
        assert_eq!(
            misread(&aside, false),
            Vec::<String>::new(),
            "a test, a note or a lock was read as behaviour"
        );
    }

    /// A name that only mentions tests, a `test` that may name an
    /// environment, a `.md` by any name but a note's, and a name that
    /// looks like one set aside are behaviour: read as tests or notes,
    /// their drift would go unseen.
    #[test]
    fn a_name_that_leaves_doubt_is_behaviour() {
        let behaviour = [
            "modules/cadence/src/hour.rs",
            "modules/cadence/checks.nix",
            "modules/code-health/src/terraform_tests.rs",
            "modules/code-health/src/attributes_tests.rs",
            "node/src/speed_test.rs",
            "tools/load_test.py",
            "tools/test_reader.py",
            "modules/reader/src/test_folder.rs",
            "src/test_support/mod.rs",
            "src/testing.rs",
            "modules/mpv/keys-test.sh",
            "node/carry_test.go.orig",
            "modules/theme/SKILL.md",
            "AGENTS.md",
            "CLAUDE.md",
            "node/PROTOCOL.md",
            "GEMINI.md",
            "prompts/SYSTEM.md",
            "modules/neovim/KEYBINDINGS.md",
            "docs/Design.md",
            "README-dev.md",
            "README.tmpl.md",
            "TODO.prompt.md",
            ".github/instructions/security.instructions.md",
            "modules/review/prompts/security.md",
            "prompts/todo.md",
            "skills/release/changelog.md",
            "Changelog.md",
            "jobs/load.test.py",
            "rules/guard.spec.rb",
            "docs/\u{8a2d}\u{8a08}.md",
            "api/openapi.spec.yaml",
            "deploy/values.test.yaml",
            "rpm/tool.spec.in",
            ".env.test.local",
            "settings.test.toml",
            "environments/test/main.tf",
            "overlays/test/kustomization.yaml",
            "test.tfvars",
            "tests.toml",
            "panels/guard.test.d.ts",
            "modules/review/prompts/good.md",
            "docs/glossary.md",
            "node/src/attest.rs",
            "node/src/contests.rs",
            "tools/latest_reader.py",
            "tools/testbed/run.sh",
            "panels/inspect.ts",
            "panels/spec.ts",
            "docs/protocol.txt",
            "README",
            "2026.md",
            "Cargo.toml",
            "lock",
            "md",
        ];
        assert_eq!(
            misread(&behaviour, true),
            Vec::<String>::new(),
            "behaviour was read as a test, a note or a lock"
        );
    }

    #[test]
    fn a_change_is_as_wide_as_its_behaviour_and_named_with_all_it_touched() {
        let mut day = vec![
            touching(&["src/a.rs", "src/a/tests.rs", "README.md", "Cargo.lock"]),
            touching(&["flake.lock"]),
            touching(&["tests/a.rs", "README.md"]),
            touching(&["src/a.rs", "src/b.rs", "src/c.rs", "tests/c.rs"]),
            touching(&["src/a.rs", "PROTOCOL.md", "README.md"]),
        ];
        day[0].title = "One".to_owned();
        day[3].title = "Three".to_owned();
        day[4].title = "Two".to_owned();
        let (median, named) = alone(&day).expect("three changes of behaviour said nothing");
        assert!(
            (median - 2.0).abs() < f64::EPSILON,
            "the median of one file, two and three was {median}"
        );
        assert_eq!(
            named,
            [
                "a Three: 3 of 4 files",
                "a Two: 2 of 3 files",
                "a One: 1 of 4 files"
            ],
            "a change wasn't named with its files of behaviour out of all it touched, or one \
             of none was named"
        );
        // A week of two changes of behaviour is no design to read: the
        // wider would be half its figure, and alone all of it.
        assert_eq!(
            (alone(&day[..4]), alone(&day[3..4])),
            (None, None),
            "a week of one change of behaviour, or of two, gave a figure"
        );
        assert_eq!(
            files_per_change(&day[1..3], 0, unasked),
            Ok(None),
            "a day whose changes touched no behaviour gave a figure, or asked for its week"
        );
    }

    /// A day of two changes of behaviour among ten lock moves: read
    /// alone, the wide one and the narrow one are its whole figure.
    #[test]
    fn a_day_of_few_changes_of_behaviour_reads_the_weeks_newest_ten_of_them() {
        let since = 1_000;
        let mut day = vec![
            landing(
                2_100,
                &[
                    "a.rs", "b.rs", "c.rs", "d.rs", "e.rs", "f.rs", "g.rs", "h.rs",
                ],
            ),
            landing(2_000, &["a.rs", "README.md"]),
        ];
        day.extend((0..10).map(|each| landing(1_900 - each, &["flake.lock"])));
        let mut week = day.clone();
        week.extend((0..12).map(|each| landing(900 - each, &["a.rs", "b.rs", "tests/a.rs"])));
        week.last_mut()
            .expect("a week")
            .files
            .push("c.rs".to_owned());
        let (median, named) = files_per_change(&day, since, || Ok(week.clone()))
            .expect("the week wasn't read")
            .expect("two changes of behaviour said nothing");
        assert!(
            (median - 2.0).abs() < f64::EPSILON,
            "a day of two changes of behaviour wasn't read as the week's newest ten: {median}"
        );
        assert_eq!(
            (named.len(), named.first().map(String::as_str)),
            (10, Some("a Merge a: 8 of 8 files")),
            "not the newest ten of behaviour, the day's widest first: {named:?}"
        );
        assert_eq!(
            files_per_change(&day, since, unasked),
            Err("the week was asked for".to_owned()),
            "a week that couldn't be read left the day's few to stand for it"
        );
        // Ten of the day's own are read as they are, the week unasked.
        let busy: Vec<Merged> = (0..10)
            .map(|each| landing(2_000 + each, &["a.rs"]))
            .collect();
        let whole = files_per_change(&busy, since, unasked).expect("its week was asked for");
        assert!(
            whole.is_some_and(
                |(median, named)| (median - 1.0).abs() < f64::EPSILON && named.len() == 10
            ),
            "a day of ten changes of behaviour wasn't read as itself"
        );
        // What git widened a quiet day to is older than the day: a day
        // whose own change touched no behaviour has no figure.
        let quiet = [landing(2_000, &["flake.lock"]), landing(500, &["a.rs"])];
        assert_eq!(
            files_per_change(&quiet, since, unasked),
            Ok(None),
            "an older change spoke for a day with none of behaviour"
        );
    }

    /// What `put` asks for: the day, widened to its fewest no further
    /// back than a week, and the week whole only for a day of few
    /// changes of behaviour, which is then read by it.
    #[test]
    fn a_day_of_few_is_given_its_week_and_a_week_unread_leaves_out_its_measure_alone() {
        let now = 10 * WEEK;
        let (since, back) = (now - DAY, now - WEEK);
        let day = vec![
            landing(now - 10, &["a.rs", "b.rs", "c.rs", "d.rs"]),
            landing(now - 20, &["flake.lock"]),
        ];
        let mut week = day.clone();
        week.extend((0..9).map(|each| landing(since - 10 - each, &["a.rs", "tests/a.rs"])));
        let asked = std::cell::RefCell::new(Vec::new());
        let read = |from: i64, to: i64, fewest: usize| {
            asked.borrow_mut().push((from, to, fewest));
            Ok(if from == since {
                day.clone()
            } else {
                week.clone()
            })
        };
        let mut health = Health::default();
        assert_eq!(put(&mut health, now, read), Ok(()), "a read failed");
        assert_eq!(
            *asked.borrow(),
            [(since, back, FEWEST_READ), (back, back, 0)],
            "not the day first and then the week whole"
        );
        let wide = health.figures.get("files-per-change");
        assert!(
            wide.is_some_and(|files| (files - 1.0).abs() < f64::EPSILON),
            "a day of one wide change wasn't read by its week's ten: {wide:?}"
        );
        let unread = |from: i64, _: i64, _: usize| {
            if from == since {
                Ok(day.clone())
            } else {
                Err("git said no".to_owned())
            }
        };
        let mut health = Health::default();
        assert_eq!(
            put(&mut health, now, unread),
            Err("files-per-change left out, its week unread: git said no".to_owned()),
            "a week unread wasn't said as the one measure left out"
        );
        let kept: Vec<&str> = health.figures.keys().copied().collect();
        assert_eq!(
            kept,
            ["edit-to-merge", "shared-files"],
            "a week unread took the day's other measures with it"
        );
        let mut health = Health::default();
        assert_eq!(
            put(&mut health, now, |_, _, _| Err("git said no".to_owned())),
            Err("merges left out: git said no".to_owned()),
            "a day unread wasn't said as every measure of its merges left out"
        );
        assert!(health.figures.is_empty(), "a day unread gave a figure");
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
