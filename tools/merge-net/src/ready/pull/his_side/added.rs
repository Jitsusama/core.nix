//! What main has added to the list of the person's side that names a
//! path a head moves.
//!
//! A yes GitHub holds on a head was let go for any move of the list
//! on main (`still/judge.rs`), whatever the head moved. The list
//! moved seven times in ten hours of 17 and 18 December, and each
//! move sent every head that held a yes to be weighed again, on
//! machines that kept no run of them. A move of the list bears on a
//! head in one way: a line main adds can make a read owed for a path
//! the head moves, which its yes was said without. A line main takes
//! out makes none owed, nor does one that names a path the head
//! leaves alone, nor a mark put on a line or struck from one.
//!
//! So the lines are read at the main the yes was said at and at main
//! as it is, by the reading and the matching the read itself is asked
//! by, and a head is named a path only where a line that is new
//! names it.

use std::path::Path;

use super::{listed, on, read};

/// The first of `files` named by a line `now` holds whose path no
/// line of `then` gives: each a list of the person's side as a main
/// kept it. A mark put on a line or struck from one makes it no new
/// line.
fn newly<'a>(then: &str, now: &str, files: &'a [String]) -> Option<&'a String> {
    let then = listed(then);
    let held = |line: &str| then.iter().any(|(was, _)| *was == line);
    let added: Vec<(&str, bool)> = listed(now)
        .into_iter()
        .filter(|&(line, _)| !held(line))
        .collect();
    files.iter().find(|file| on(&added, file))
}

/// The first of `files`, the paths a head moves, that a line names
/// which origin's main has added to the list of the person's side
/// between its commits `at` and `is`, in the repository at `repo`:
/// nothing where it added none that names one. A main that keeps no
/// list holds no line. `Err` where git couldn't read a list.
pub fn names(
    repo: &Path,
    (at, is): (&str, &str),
    files: &[String],
) -> Result<Option<String>, String> {
    let then = read(repo, at)?.unwrap_or_default();
    let now = read(repo, is)?.unwrap_or_default();
    Ok(newly(&then, &now, files).cloned())
}
