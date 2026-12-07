//! What a change touched, as git says and the lock moved, and whether that
//! reaches a record of what was read (`reads.rs`).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;

use crate::reads::{self, Reads, Touched};

/// The flake's lock.
pub const LOCK: &str = "flake.lock";

/// Whether the change from `base` to `to`, a commit or, when none, the
/// working tree at `root`, reaches
/// nothing the record at `at` says the base's VM tests read: no when
/// there's no record, it was made from another tree, or git can't say.
pub fn untouched(at: &Path, root: &str, base: &str, to: Option<&str>) -> bool {
    // No record, or one that can't be read, is one that can't say the
    // change reached nothing, so the VM tests are evaluated.
    let Ok(text) = fs::read_to_string(at) else {
        return false;
    };
    let Some(reads) = reads::tree(root, base)
        .ok()
        .and_then(|tree| Reads::from_kept(&text, &tree))
    else {
        return false;
    };
    let moved = |folder: &str| came_or_went(root, base, to, folder);
    touched_since(root, base, to).is_some_and(|touched| {
        touched
            .iter()
            .all(|(file, how)| !reads.reached_by(file, *how, &moved))
    })
}

/// Whether `folder` came or went in the change from `base` to `to`, a
/// commit or, when none, the working tree at `root`: it's on one side, not
/// both.
pub fn came_or_went(root: &str, base: &str, to: Option<&str>, folder: &str) -> bool {
    // Git says a side that lacks the folder on its standard error, which
    // is the answer asked for here and no part of what a run says: let
    // through, a run that passed said git's "fatal: path ... exists on
    // disk, but not in ..." for each folder its change brought.
    let at = |commit: &str| {
        let named = format!("{commit}:{folder}");
        Command::new("git")
            .args(["-C", root, "cat-file", "-e", &named])
            .stderr(Stdio::null())
            .output()
            .is_ok_and(|asked| asked.status.success())
    };
    at(base) != to.map_or_else(|| Path::new(root).join(folder).is_dir(), at)
}

/// Each file the change from `base` to `to`, a commit or, when none, the
/// working tree at `root`, touched, and how; nothing when git can't say.
/// A changed `flake.lock` that moved only where inputs are locked is
/// given as each input it moved instead, by its source's store path.
pub fn touched_since(root: &str, base: &str, to: Option<&str>) -> Option<Vec<(String, Touched)>> {
    let mut asked = vec!["-C", root, "diff", "--name-status", "--no-renames", base];
    asked.extend(to);
    let touched = touched(&crate::run("git", &asked).ok()?)?;
    let moved = inputs_apart(touched, || super::inputs::moved_since(root, base, to));
    Some(moved.unwrap_or_else(|(touched, why)| {
        say_whole(base, to, &why);
        touched
    }))
}

/// Each file a change touched, and how.
type Files = Vec<(String, Touched)>;

/// `touched`, with a changed `flake.lock` given as each input `moved`
/// says it moved, or whole with why when it says the change reaches every
/// check.
fn inputs_apart(
    mut touched: Files,
    moved: impl FnOnce() -> Result<BTreeSet<String>, String>,
) -> Result<Files, (Files, String)> {
    let locked = (LOCK.to_owned(), Touched::Changed);
    let Some(at) = touched.iter().position(|change| *change == locked) else {
        return Ok(touched);
    };
    match moved() {
        Ok(moved) => {
            touched.remove(at);
            touched.extend(moved.into_iter().map(|path| (path, Touched::Input)));
            Ok(touched)
        }
        Err(why) => Err((touched, why)),
    }
}

/// Say why the lock's change from `base` to `to`, a commit or the working
/// tree, reaches every check, since a bump costing every check again looks
/// otherwise like one that reached them all. A run measures one change
/// from several places, and from the recorded head too, which is main's
/// change rather than the gate's, so each is named and said once.
fn say_whole(base: &str, to: Option<&str>, why: &str) {
    static SAID: Mutex<BTreeSet<(String, Option<String>)>> = Mutex::new(BTreeSet::new());
    let span = (base.to_owned(), to.map(str::to_owned));
    // A thread that panicked holding the set left it whole: it only adds.
    let first = SAID
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(span);
    if first {
        let short = |commit: &str| commit.chars().take(12).collect::<String>();
        let to = to.map_or_else(|| "the working tree".to_owned(), short);
        eprintln!(
            "changed-checks: {LOCK}'s change from {} to {to} reaches every check, since {why}",
            short(base)
        );
    }
}

/// Each file `git diff --name-status` names, and how; nothing when a line
/// isn't one it gives.
fn touched(said: &str) -> Option<Vec<(String, Touched)>> {
    said.lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (status, file) = line.split_once('\t')?;
            let how = match status {
                "A" => Touched::Added,
                // A change of kind takes the entry a listing gave away.
                "D" | "T" => Touched::Removed,
                "M" => Touched::Changed,
                _ => return None,
            };
            Some((file.to_owned(), how))
        })
        .collect()
}

#[cfg(test)]
mod tests;
