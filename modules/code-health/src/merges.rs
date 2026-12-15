//! How long the changes a repository merged took from their last commit
//! to their merge, the speed half of its health: a gate or a review that
//! grows slower shows here the day it does, as a file grown long shows in
//! measure.rs. A change's last commit is the latest made of those its
//! merge brought, by the time it was made and not its author's, so one
//! a rebase or a replay onto the line made anew counts from then; its
//! merge is the merge commit's own time. That is the wait a gate and a
//! merge can shorten, and what a writer's landing line says of its own
//! change. Read from the first commit's author time, which a rebase
//! keeps, it said how long a change was in the writing too, and the
//! three changes the gate's owner was asked of on 13 December were
//! none of them slow to merge (G9XNTT 2b2aafa3): a head a day in the
//! writing; a pull merged in 28 minutes whose one commit a rebase had
//! kept, read as 1,608.9; and a merge of another repository's history,
//! 104 minutes from its last commit, read as that history's age. What
//! it no longer says: a head mended after a review counts from its
//! mend, so the rounds before it aren't read.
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
/// alone, the other two being put already. Each measure left out is
/// also said in `health` as unread, with why, so the hour carries it:
/// a measure merely absent from an hour that holds the repository's
/// others reads, a day on, as one its source dropped, and the ask
/// open on it closes with no fix shown. One with nothing to judge, as
/// on a day nothing merged, is still absent, and its ask closes so.
pub fn put(
    health: &mut Health,
    now: i64,
    read: impl Fn(i64, i64, usize) -> Result<Vec<Merged>, String>,
) -> Result<(), String> {
    let (since, back) = (now - DAY, now - WEEK);
    let merged = read(since, back, FEWEST_READ).map_err(|error| {
        for measure in MEASURES {
            health.left(measure, &error);
        }
        format!("merges left out: {error}")
    })?;
    let mut keep = |measure: &'static str, found: Option<(f64, Vec<Named>)>| {
        if let Some((figure, named)) = found {
            let entries = named.iter().map(|one| one.entry.clone()).collect();
            health.figures.insert(measure, figure);
            health.named.insert(measure, entries);
            health.placed.insert(measure, named);
        }
    };
    keep(EDIT_TO_MERGE, edit_to_merge(&merged));
    keep(SHARED_FILES, shared_files(&merged));
    match files_per_change(&merged, since, || read(back, back, 0)) {
        Ok(wide) => keep(FILES_PER_CHANGE, wide),
        Err(error) => {
            health.left(FILES_PER_CHANGE, &format!("its week unread: {error}"));
            return Err(format!(
                "files-per-change left out, its week unread: {error}"
            ));
        }
    }
    Ok(())
}

/// The measures of a repository's merges, as the hour names them.
const EDIT_TO_MERGE: &str = "edit-to-merge";
const SHARED_FILES: &str = "shared-files";
const FILES_PER_CHANGE: &str = "files-per-change";

/// Each of them, which a day of merges unread leaves out together.
/// The hour keeps, by name, the two whose entries are changes (its
/// `owing::OF_CHANGES`), as it closes their asks otherwise than a
/// file's: one added here whose entries are changes is added there.
pub const MEASURES: [&str; 3] = [EDIT_TO_MERGE, FILES_PER_CHANGE, SHARED_FILES];

/// A change merged into the line read: its merge commit, its title, when
/// the last of its commits was made and when it merged, in Unix seconds,
/// and the files it changed.
#[derive(Debug, Clone, PartialEq)]
pub struct Merged {
    pub merge: String,
    pub title: String,
    pub written: i64,
    pub landed: i64,
    pub files: Vec<String>,
}

/// An entry a measure of the merges names, with what says whose it is:
/// its own figure, which the hour holds to the measure's target, and the
/// files that place it. A change's are its files of behaviour, or all
/// it touched where none is; a shared file's is its own path, and it
/// has no figure of its own, each being one of its measure's count. A
/// change is named by its merge and title, which no folder holds, so
/// without these every one went to the measure's owner.
#[derive(Debug, Clone, PartialEq)]
pub struct Named {
    pub entry: String,
    pub own: Option<f64>,
    pub files: Vec<String>,
}

/// The most of a change's title its entry says, in characters: a title
/// is its author's words, of any length, and the hour tells each entry
/// whole to its owner.
const TITLE_AT_MOST: usize = 100;

/// A change's `title` as its entry says it: whole to [`TITLE_AT_MOST`]
/// characters, and a longer one cut at its last word within them and
/// marked ` ...`, so its owner can tell a cut title from a whole one. One
/// with no word to cut at is cut where the characters run out.
fn titled(title: &str) -> String {
    if title.chars().count() <= TITLE_AT_MOST {
        return title.to_owned();
    }
    // One character past the cut says whether it fell inside a word.
    let cut: String = title.chars().take(TITLE_AT_MOST + 1).collect();
    let kept = cut.rsplit_once(' ').map_or_else(
        || cut.chars().take(TITLE_AT_MOST).collect(),
        |(kept, _)| kept.trim_end().to_owned(),
    );
    format!("{kept} ...")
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
pub fn shared_files(merged: &[Merged]) -> Option<(f64, Vec<Named>)> {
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
    let named: Vec<Named> = shared
        .iter()
        .map(|(file, times)| Named {
            entry: format!("{file}: {times} of {} changes", merged.len()),
            own: None,
            files: vec![(*file).to_owned()],
        })
        .collect();
    let count = u32::try_from(shared.len()).unwrap_or(u32::MAX);
    Some((f64::from(count), named))
}

/// Whether a change to `path` changes what the repository does, read
/// from its name alone, and so only where the name leaves no doubt: a
/// test or a note read as behaviour asks its owner a question, where
/// behaviour read as either hides the drift this is kept for.
///
/// Its tests don't: a file under a folder named `tests`, `__tests__`
/// or `__snapshots__`, where a test kept beside its code has its
/// snapshot written, Go's `x_test.go`, which the language builds for
/// tests alone, and `x.test.ts` or `x.spec.ts`, with any of `SCRIPTS`
/// for its `ts`. So too a program's file (see `PROGRAMS`) named `tests`
/// before its dot. `test` alone, as a folder or a name, is no such
/// mark: it also names an environment and a command, and the folder
/// is one or the other for every file in it, so its script or its
/// `test.rs` would be behaviour read as a test (G9XNTT, 6 December);
/// an interface's `openapi.spec.yaml` is behaviour likewise. Nor do
/// its notes, a `.md` whose whole name before that is `README`, in any
/// case, or one of `NOTES` in capitals, as a repository writes its own
/// documents. A `README.md` is set aside though code-health's own
/// measures and an agent's digest read one: it is prose about the
/// work far more often than what a program is run by. Nor a check's
/// note of what it proves, any file under a folder named
/// `CHECK_NOTES`: core asks for one beside every check, in prose, and
/// of its 621 changes of behaviour in the day to 10:40 UTC on 15
/// December 157 brought one. Nor does a lock
/// a tool wrote: any `.lock`, and one of `LOCKS` by its whole name.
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
/// are a check's wiring in `checks.nix`, its notes under `docs`, a
/// file named for a check's notes that is no folder of them
/// (`check-descriptions.nix`), a note about the work that a
/// repository names in small letters (`changelog.md`), and the tests
/// of a repository that keeps them under a folder named `test`, with
/// their fixtures; a file a program ships from under `tests` isn't,
/// nor the rules core hands other repositories from there, nor a
/// `README.md` a measure reads. A file a change moved is two, the path
/// it left and the one it took (see `git::merged`), so a change that
/// only moves five reads ten wide.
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
    let tests = folders.any(|folder| matches!(folder, "tests" | "__tests__" | "__snapshots__"))
        || (program && stem == "tests")
        || name.ends_with("_test.go")
        || (script && matches!(marked, Some("test" | "spec")));
    // The three bytes of its `.md`, in whatever case, end its name.
    let whole = name.get(..name.len().saturating_sub(3)).unwrap_or(name);
    let described = path
        .split('/')
        .rev()
        .skip(1)
        .any(|folder| folder == CHECK_NOTES);
    let note = described
        || (extension == "md" && (whole.eq_ignore_ascii_case(README) || NOTES.contains(&whole)));
    let lock = extension == "lock" || LOCKS.contains(&name);
    !tests && !note && !lock
}

/// The folder a repository keeps each check's note in, of what the
/// check proves, a file for each check: prose, whatever the file's
/// kind, so a change that adds a check isn't read a file wider for
/// saying what it proves.
const CHECK_NOTES: &str = "check-descriptions";

/// The locks a tool writes under a name that doesn't end in `.lock`,
/// each by its whole name: a bump that moved one alone was read as a
/// change of behaviour one file wide, so a day of them read as a
/// design grown narrow.
const LOCKS: [&str; 4] = [
    ".terraform.lock.hcl",
    "package-lock.json",
    "pnpm-lock.yaml",
    "go.sum",
];

/// The extensions a `.test.` or `.spec.` before them marks a test by.
const SCRIPTS: [&str; 6] = ["ts", "tsx", "js", "jsx", "mjs", "cjs"];

/// The extensions of a program's own files, which one named `tests`
/// before its dot holds tests in: under any other, as `tests.toml`,
/// the name says what the file is about. They are those `measure`
/// reads as code, with `java`, `kt` and `jsx`, less `tf`, `nix` and
/// `qml`, where a file named `tests` is as likely settings as tests.
const PROGRAMS: [&str; 19] = [
    "rs", "go", "py", "rb", "sh", "bash", "lua", "java", "kt", "c", "cc", "cpp", "h", "ts", "tsx",
    "js", "jsx", "mjs", "cjs",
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
) -> Result<Option<(f64, Vec<Named>)>, String> {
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

/// The day's median minutes from last commit to merge, and each change
/// with its minutes, slowest first; none when nothing merged.
pub fn edit_to_merge(merged: &[Merged]) -> Option<(f64, Vec<Named>)> {
    let all: Vec<&Merged> = merged.iter().collect();
    ranked(
        &all,
        |change| minutes(change.landed - change.written),
        |_, took| format!("{took} min"),
    )
}

/// The median of what `measure` gives each of `merged`, and each change
/// with its own as `said` says it, most first; none when there are
/// none, as when nothing merged. Each is placed by its files of
/// behaviour, or by all it touched where it has none.
fn ranked(
    merged: &[&Merged],
    measure: impl Fn(&Merged) -> f64,
    said: impl Fn(&Merged, f64) -> String,
) -> Option<(f64, Vec<Named>)> {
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
            let behaving = || change.files.iter().filter(|file| behaves(file));
            let files: Vec<String> = if behaving().next().is_some() {
                behaving().cloned().collect()
            } else {
                change.files.clone()
            };
            let title = titled(&change.title);
            Named {
                entry: format!("{short} {title}: {}", said(change, *figure)),
                own: Some(*figure),
                files,
            }
        })
        .collect();
    Some((median, named))
}

/// Seconds as minutes to a tenth; a merge its last commit's clock put
/// before that commit took none.
fn minutes(seconds: i64) -> f64 {
    let tenths = i32::try_from(seconds.max(0) / 6).unwrap_or(i32::MAX);
    f64::from(tenths) / 10.0
}

#[cfg(test)]
mod tests;
