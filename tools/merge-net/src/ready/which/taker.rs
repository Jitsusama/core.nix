//! Whether any Rust under mycelium's folder is read to take a
//! folder's note in for the compiler, which holds every note to the
//! id made with the lines around its change (`mod.rs`).

use std::path::Path;
use std::process::Command;

use super::{JUDGED, NOTE, rust};
use crate::ready::plainly;
use crate::state::short;

/// The first Rust file under the folder in `tree`, in the repository
/// at `repo`, read to take a folder's note in for the compiler: one
/// that holds both an `include` macro and the note's name, which
/// reads more files so than take one in, and sees none that spells
/// the name in parts. What git said where it couldn't search or read
/// a file.
pub(super) fn rust_taking_a_note(repo: &Path, tree: &str) -> Result<Option<String>, String> {
    taking_by(crate::gits::git(), repo, tree)
}

/// [`rust_taking_a_note`], asked of `git`.
///
/// The words are searched for as they are written, with no colour,
/// and the files named by a pattern that says its own kind, which
/// [`crate::gits::git`] has git heed, so neither the asker's
/// `grep.patternType` or colour nor a word in its shell on how git
/// reads a path changes what is found.
pub(super) fn taking_by(
    mut git: Command,
    repo: &Path,
    tree: &str,
) -> Result<Option<String>, String> {
    let asked = [
        "grep",
        "--no-color",
        "-z",
        "-l",
        "-F",
        "-e",
        "include_str!",
        "-e",
        "include_bytes!",
        "-e",
        "include!",
        tree,
        "--",
        ":(glob)mycelium/**/*.rs",
    ];
    let failed = |why: &str| format!("git {} failed: {why}", asked.join(" "));
    let ran = git
        .arg("-C")
        .arg(repo)
        .args(asked)
        .output()
        .map_err(|error| failed(&error.to_string()))?;
    // Git's grep leaves with 1 where no file holds a word of them,
    // and says nothing: any other end is a search it couldn't make.
    match ran.status.code() {
        Some(0) => {}
        Some(1) if ran.stderr.is_empty() => return Ok(None),
        _ => return Err(failed(String::from_utf8_lossy(&ran.stderr).trim())),
    }
    let found = String::from_utf8_lossy(&ran.stdout);
    let within = format!("{tree}:");
    for named in found.split('\0').filter(|named| !named.is_empty()) {
        let file = named.strip_prefix(&within).unwrap_or(named);
        let text = crate::said_at(repo, &["cat-file", "blob", &format!("{tree}:{file}")])?;
        if text.contains(NOTE) {
            return Ok(Some(file.to_owned()));
        }
    }
    Ok(None)
}

/// What `commit`, cut at `base` and moving `moves`, is told besides
/// where it lays the first Rust under the folder read to take a
/// folder's note in, since from its merge no note keeps its road by
/// its own lines: nothing where it moves no Rust there, lays none
/// such, or its base held one already.
pub(super) fn lays_a_taker(
    repo: &Path,
    base: &str,
    commit: &str,
    moves: &[&str],
) -> Option<String> {
    if !moves.iter().copied().any(rust) {
        return None;
    }
    let laid = rust_taking_a_note(repo, commit).and_then(|at_head| match at_head {
        Some(file) => Ok(rust_taking_a_note(repo, base)?.is_none().then_some(file)),
        None => Ok(None),
    });
    let head = short(commit);
    match laid {
        Ok(None) => None,
        Ok(Some(file)) => Some(format!(
            "{}, as {head} has it, holds both an `include` macro and the name `{NOTE}`, \
             which no Rust under {JUDGED} did at its base: once it is main, no folder's \
             note is read by its own lines alone, and a head whose note main laid a row \
             beside is remade; a file that takes no note in keeps the name `{NOTE}` out of \
             it, and one that does is said to mycelium's lead before it lands",
            plainly(&file)
        )),
        Err(why) => Some(format!(
            "whether {head} lays Rust read to take a folder's note in wasn't read: {}",
            plainly(&why)
        )),
    }
}
