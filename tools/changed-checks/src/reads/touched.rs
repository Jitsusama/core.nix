//! What a change touched, as git says and the lock moved, and whether that
//! reaches a record of what was read (`reads.rs`).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;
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
/// both. Where git can't say whether a side holds it, it is taken as
/// having moved, which evaluates a check where sparing it could miss
/// what the change did to it, and that is said (`say_unasked`).
pub fn came_or_went(root: &str, base: &str, to: Option<&str>, folder: &str) -> bool {
    let at = |commit: Option<&str>| {
        commit
            .map_or_else(
                || tracked(root, folder),
                |commit| held(root, commit, folder),
            )
            .inspect_err(|why| say_unasked(commit, folder, why))
            .ok()
    };
    // A base git couldn't be asked of settles it, so the other side
    // isn't asked.
    let Some(before) = at(Some(base)) else {
        return true;
    };
    at(to) != Some(before)
}

/// Whether `commit` holds `folder`, as git says at `root`, or why it
/// couldn't say.
///
/// `ls-tree -d` names the folder where the commit holds it and says
/// nothing where it doesn't, ending 0 either way, so a failure is git
/// failing to say. Asked with `cat-file -e`, a commit lacking the folder
/// was a failure too: its "fatal: path ... exists on disk, but not in
/// ..." was said by each run that passed until it was dropped, and then
/// every failure read as the commit lacking the folder, unsaid.
///
/// Saying nothing is an answer, then, so the ask leaves git no other
/// reading of it. The folder is asked of by its name alone
/// (`--literal-pathspecs`), since git reads a path opening with a colon
/// as more than a name, and asked `:held` of as `held`. And it is asked
/// from the commit's root (`--full-tree`), since git otherwise lists
/// from the folder it is run in, and says nothing of one not under it.
fn held(root: &str, commit: &str, folder: &str) -> Result<bool, String> {
    let asked = [
        "-C",
        root,
        "--literal-pathspecs",
        "ls-tree",
        "-d",
        "--full-tree",
        commit,
        "--",
        folder,
    ];
    git(&asked).map(|named| !named.trim().is_empty())
}

/// Whether the working tree at `root` holds `folder`, as Nix reads a
/// tree with changes in it: by the files git tracks there that the disk
/// still has. Asked of the disk alone, a folder that only untracked or
/// ignored files keep was still a folder, so one whose tracked files
/// all went read as having stayed, and one only such files make read as
/// having come.
fn tracked(root: &str, folder: &str) -> Result<bool, String> {
    let listed = |which: &[&str]| {
        let mut asked = vec!["-C", root, "--literal-pathspecs", "ls-files", "-z"];
        asked.extend(which);
        asked.extend(["--", folder]);
        git(&asked).map(|said| under(&said, folder))
    };
    let kept = listed(&[])?;
    if kept.is_empty() {
        return Ok(false);
    }
    // A file the disk lost is tracked until its going is staged.
    let gone = listed(&["--deleted"])?;
    Ok(kept.difference(&gone).next().is_some())
}

/// The files under `folder` among those `said` names, each ended by a
/// NUL: a file of the folder's own name is none of them.
fn under(said: &str, folder: &str) -> BTreeSet<String> {
    said.split('\0')
        .filter(|file| {
            file.strip_prefix(folder)
                .is_some_and(|rest| rest.starts_with('/'))
        })
        .map(str::to_owned)
        .collect()
}

/// What git printed, asked with `arguments`, or how it ended and what it
/// said of that: its reason is kept for the one line a failed probe is
/// said by, rather than left to come apart from it, once for each
/// asker.
fn git(arguments: &[&str]) -> Result<String, String> {
    let ran = Command::new("git")
        .args(arguments)
        .output()
        .map_err(|error| format!("git didn't run: {error}"))?;
    if !ran.status.success() {
        let said = String::from_utf8_lossy(&ran.stderr);
        return Err(match said.trim() {
            "" => format!("git ended with {}, saying nothing", ran.status),
            said => format!("git ended with {}, saying: {said}", ran.status),
        });
    }
    String::from_utf8(ran.stdout).map_err(|_| "git printed what isn't text".to_owned())
}

/// Say that git couldn't say whether `commit`, or with none the working
/// tree, holds `folder`, why, and what that is taken as. Git's own line,
/// where it leaves one, names no folder and nothing of what its failure
/// cost, and a git that never started or was killed leaves none, so a
/// gate that evaluated every VM test for it had nothing to be traced by.
/// Several ask of one folder in a run, so each side and folder is said
/// once.
fn say_unasked(commit: Option<&str>, folder: &str, why: &str) {
    static SAID: Mutex<BTreeSet<(String, String)>> = Mutex::new(BTreeSet::new());
    let of = commit.map_or_else(|| "the working tree".to_owned(), short);
    // A thread that panicked holding the set left it whole: it only adds.
    let first = SAID
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert((of.clone(), folder.to_owned()));
    if first {
        eprintln!(
            "changed-checks: git couldn't say whether {of} holds {folder}, so it is taken as \
             having come or gone, and what looked it up is evaluated: {why}"
        );
    }
}

/// The first twelve characters of a commit, as a run's lines name one.
fn short(commit: &str) -> String {
    commit.chars().take(12).collect()
}

/// Each file the change from `base` to `to`, a commit or, when none, the
/// working tree at `root`, touched, and how; nothing when git can't say.
/// A changed `flake.lock` that moved only where inputs are locked is
/// given as each input it moved instead, by its source's store path.
///
/// Git is asked to end each name with a NUL (`-z`), since it otherwise
/// quotes a path with a character outside ASCII, a tab or a quote in it,
/// and such a file and the folders above it were asked of by names no
/// commit holds.
pub fn touched_since(root: &str, base: &str, to: Option<&str>) -> Option<Vec<(String, Touched)>> {
    let mut asked = vec![
        "-C",
        root,
        "diff",
        "--name-status",
        "--no-renames",
        "-z",
        base,
    ];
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
        let to = to.map_or_else(|| "the working tree".to_owned(), short);
        eprintln!(
            "changed-checks: {LOCK}'s change from {} to {to} reaches every check, since {why}",
            short(base)
        );
    }
}

/// Each file `git diff --name-status -z` names, and how: a status and a
/// name, each ended by a NUL. Nothing when what it said isn't that.
fn touched(said: &str) -> Option<Vec<(String, Touched)>> {
    let said = said.strip_suffix('\0').unwrap_or(said);
    if said.is_empty() {
        return Some(Vec::new());
    }
    let each: Vec<&str> = said.split('\0').collect();
    each.chunks(2)
        .map(|change| {
            let [status, file] = change else {
                return None;
            };
            let how = match *status {
                "A" => Touched::Added,
                // A change of kind takes the entry a listing gave away.
                "D" | "T" => Touched::Removed,
                "M" => Touched::Changed,
                _ => return None,
            };
            Some(((*file).to_owned(), how))
        })
        .collect()
}

#[cfg(test)]
mod tests;
