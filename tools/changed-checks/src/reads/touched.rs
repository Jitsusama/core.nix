//! What a change touched, as git says and the lock moved, and whether that
//! reaches a record of what was read (`reads.rs`).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::reads::{self, Reads, Touched};

/// The flake's lock.
pub const LOCK: &str = "flake.lock";

/// Whether the change from `base` to the working tree at `root` reaches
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
    let at = |commit: &str| {
        let named = format!("{commit}:{folder}");
        crate::run("git", &["-C", root, "cat-file", "-e", &named]).is_ok()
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
    Some(inputs_apart(touched, || {
        super::inputs::moved_since(root, base, to)
    }))
}

/// `touched`, with a changed `flake.lock` given as each input `moved`
/// says it moved, unless it says the change reaches every check.
fn inputs_apart(
    mut touched: Vec<(String, Touched)>,
    moved: impl FnOnce() -> Option<BTreeSet<String>>,
) -> Vec<(String, Touched)> {
    let locked = (LOCK.to_owned(), Touched::Changed);
    let Some(at) = touched.iter().position(|change| *change == locked) else {
        return touched;
    };
    let Some(moved) = moved() else {
        // Said, since a bump costing every check again looks otherwise
        // like one that reached them all.
        eprintln!(
            "changed-checks: {LOCK} moved more than where its inputs are locked, or an input \
             that moved can't be placed, so it reaches every check"
        );
        return touched;
    };
    touched.remove(at);
    touched.extend(moved.into_iter().map(|path| (path, Touched::Input)));
    touched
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
