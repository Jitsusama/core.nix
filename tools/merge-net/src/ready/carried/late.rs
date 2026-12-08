//! Which of the VM tests main's moves reach a revert comes too late
//! for, so that its pass at a head behind main doesn't stand.
//!
//! `tools/merge-net/must-run.txt` names the areas a revert comes too
//! late for and the tests each runs first. A head whose own change
//! touches one has those tests named whole, and each holds the head
//! to main. A test named by its subtests is named for a file it owns
//! that is no such area, and its pass stands (`carried.rs`), but not
//! where it is a test of an area main itself moved since the head
//! parted from it. The change that moved the area ran the test
//! without this head's change, and this head ran it without main's,
//! so nothing has run the two together, where a machine that can't
//! boot or unlock is the cost.
//!
//! What this refusal gives: a head that changes what the lock's test
//! runs over, landing on a main that moved the lock's own files,
//! isn't merged on a pass made without them. A move of main's to any
//! other file, the shell's pages among them, holds no head by it.

use std::path::Path;

use crate::gated::Named;
use crate::rules::{self, Area};

/// The VM tests whose pass at a head stands whatever names them or
/// moved: those `tools/merge-net/must-run.txt` runs before a merge
/// though a revert mends what they find.
const A_REVERT_MENDS: [&str; 1] = ["vm-desktop-keeps-pace"];

/// The files merging main into `commit` changes of it, in the repo at
/// `repo`, `lands` being the commit that merge makes: each file main
/// moved since the head parted from it, by whatever name it had.
pub(super) fn mains_moves(repo: &Path, commit: &str, lands: &str) -> Result<Vec<String>, String> {
    let asked = ["diff", "--name-only", "-z", "--no-renames", commit, lands];
    let moved = crate::git_at(repo, &asked)?;
    let files = moved.split('\0').filter(|file| !file.is_empty());
    Ok(files.map(str::to_owned).collect())
}

/// Why a revert comes too late for one of `moved`, the tests main's
/// moves reach, of those `named` for a head, where main moved the
/// files `mains` and the list holds `areas`: none where each one's
/// pass may stand. A test named whole is one, and so is a test of an
/// area main moved.
pub(super) fn late(
    areas: &[Area],
    named: &Named,
    moved: &[&str],
    mains: &[String],
) -> Option<String> {
    let mended = |test: &&str| !A_REVERT_MENDS.contains(test);
    let moved: Vec<&str> = moved.iter().copied().filter(mended).collect();
    let whole = |test: &&&str| named.whole.iter().any(|whole| whole == **test);
    if let Some(test) = moved.iter().find(whole) {
        return Some(format!("a revert comes too late for {test}"));
    }
    areas.iter().find_map(|area| {
        let runs = |test: &&&str| area.tests.iter().any(|named| rules::matches(named, test));
        let test = moved.iter().find(runs)?;
        let by = area.paths.iter().find_map(|path| touched(path, mains))?;
        Some(format!(
            "a revert comes too late for {test}, a test of the area {:?}, {by}",
            area.name
        ))
    })
}

/// How main's moves, the files `mains`, touch an area's `path`, if
/// they do. A check an area names may have moved with any file, and
/// which did isn't read here, so it counts as moved. An input's lock
/// let through alone is no file: main moved the lock's own file with
/// it, which the lock's area names every test for.
fn touched(path: &str, mains: &[String]) -> Option<String> {
    if path.starts_with(rules::CHECK) {
        return Some(format!(
            "which main may have moved, as whether {path} moved isn't read here"
        ));
    }
    if path.starts_with(rules::LOCK_OF) {
        return None;
    }
    let file = mains.iter().find(|file| rules::matches(path, file))?;
    Some(format!("which main moved ({file})"))
}
