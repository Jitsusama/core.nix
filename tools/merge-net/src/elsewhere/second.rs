//! A failure counted where it was made, and its second run.
//!
//! Where the plan gives `alone`, a failure on another machine that says
//! all a pass must is the first of the two that make a test red, and
//! the test's second run goes to another machine too, under the comment
//! lines `alone` names. By them the keeper of the machines asks for a
//! machine that runs nothing else: a failure among tests run side by
//! side says less than one made alone. A second failure there is the
//! red, and a pass there is a pass on a second run. A second run not
//! back within its bound is made here and rests nothing, since it
//! waited for a machine to stand empty, which says nothing of whether
//! machines take runs.
//!
//! Without `alone` a failure counts only as made here, as it always
//! did. With it, a failure that was the other machine's own, a full
//! disk or a builder lost, is counted as the test's: the second run,
//! on another machine, is what tells the two apart. So a second
//! failure from the machine that made the first is not counted, since
//! it tells them apart no better than the first did, and the run is
//! made here, its log left where it was carried: it puts no line in
//! the log the run made here is judged by. Which machine takes a run is its
//! keeper's to say, not the net's, where the plan pins none; where it
//! pins, a second run is pinned as any other is, and may go to the
//! machine that made the first failure.

use std::fs;
use std::io::Write as _;
use std::path::Path;

use super::note;

/// The folder in the net's state folder that keeps, for a commit and a
/// test, that its second run was asked of another machine.
const SECONDS: &str = "elsewhere-second";

/// What a note's line opens with where its run failed on a machine and
/// was counted. It opens as no line `again.rs` reads does.
const FAILED: &str = "failed on ";

/// Whether a run of `check` at `commit` failed on another machine and
/// was counted there, by the notes kept under `state`.
pub fn failed_at(state: &Path, commit: &str, check: &str) -> bool {
    // A note that doesn't read holds no failure counted: the next run
    // is made here, as every second run was.
    fs::read_to_string(note(state, commit, check))
        .is_ok_and(|kept| kept.lines().any(|line| line.starts_with(FAILED)))
}

/// The machine the first failure of `check` at `commit` counted on
/// another machine was made on, by the notes kept under `state`.
pub(super) fn failed_on(state: &Path, commit: &str, check: &str) -> Option<String> {
    // A note that doesn't read names no machine, and holds no failure
    // counted either (`failed_at`), so no second run was sent to come
    // back and be held against it.
    fs::read_to_string(note(state, commit, check))
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix(FAILED))
        .map(str::to_owned)
}

/// Keep that the run of `check` at `commit` failed on `machine` and was
/// counted.
pub(super) fn keep_failure(state: &Path, commit: &str, check: &str, machine: &str) {
    // A line not kept leaves the second run to be made here.
    let _ = fs::OpenOptions::new()
        .append(true)
        .open(note(state, commit, check))
        .and_then(|mut note| writeln!(note, "{FAILED}{machine}"));
}

/// Keep that the second run of `check` at `commit` was asked of another
/// machine at the second `now`: whether it may go, which it may once,
/// and only after a failure counted there.
pub(super) fn claimed(state: &Path, commit: &str, check: &str, now: u64) -> bool {
    if !failed_at(state, commit, check) {
        return false;
    }
    let folder = state.join(SECONDS);
    // As with a first run's note, a folder that can't be made leaves
    // the note unwritten and the run here.
    let _ = fs::create_dir_all(&folder);
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(folder.join(format!("{commit}-{check}")))
        .and_then(|mut note| writeln!(note, "asked {now}"))
        .is_ok()
}

/// `script` with `lines` set under its first line, among the first
/// lines of a `run.sh`, where what takes the folder reads them.
pub(super) fn under_first(script: &str, lines: &[String]) -> String {
    let (first, rest) = script.split_once('\n').unwrap_or((script, ""));
    let mut whole = format!("{first}\n");
    for line in lines {
        whole.push_str(line);
        whole.push('\n');
    }
    whole + rest
}
