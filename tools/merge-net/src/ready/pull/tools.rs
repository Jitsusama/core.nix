//! The head whose merge is the keeper of main's: one that moves what
//! the merge tools are built from.
//!
//! The machine that merges asks `ready` with a merge-net and a
//! changed-checks built from main. A head that moves what they are
//! built from leaves them behind main from its merge until they are
//! rebuilt. On 18 December #14946 moved two files of merge-net's and
//! was merged by its writer at ready's yes: the merge tools stood
//! 508 s behind main, and the keeper's line asked `ready` of nothing
//! meanwhile. The keeper merges such a head under a hold of its own
//! and rebuilds the tools at the merge.
//!
//! So where a yes is said for such a head, one more line follows it,
//! which sends the head to the keeper. It refuses nothing: the yes,
//! its status and the answer kept stand as they are, on the machine
//! that merges as on any other, where the keeper's own line merges
//! under that hold whatever is said.
//!
//! What the tools are built from is a list,
//! `tools/merge-net/tools-built-from.txt`, a path or a folder a line,
//! read from origin's main and never from the head's tree, so a head
//! can't take itself off it. The keeper's check of whether the tools
//! stand behind main reads the same file. A main that keeps no list
//! says nothing, and a list git can't read is said, with whom to ask.

use std::path::Path;

use crate::ready::plainly;
use crate::state::short;

/// The list, as the tree keeps it.
const LIST: &str = "tools/merge-net/tools-built-from.txt";

/// The first of `files` that `text`, such a list, names: whole by a
/// line, or under a folder a line names with its slash. A blank line
/// and one that opens with `#` are passed over.
fn named<'a>(text: &str, files: &'a [String]) -> Option<&'a String> {
    let listed: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|path| !path.is_empty() && !path.starts_with('#'))
        .collect();
    let on = |file: &str| {
        listed.iter().any(|path| {
            if path.ends_with('/') {
                file.starts_with(*path)
            } else {
                *path == file
            }
        })
    };
    files.iter().find(|file| on(file.as_str()))
}

/// What the list reads as at origin's `main`, in the repository at
/// `repo`: nothing where main keeps none, and why where git couldn't
/// read the one it keeps.
fn kept(repo: &Path, main: &str) -> Result<Option<String>, String> {
    let at = format!("{main}:{LIST}");
    if crate::git_at(repo, &["cat-file", "-e", &at]).is_err() {
        return Ok(None);
    }
    crate::said_at(repo, &["cat-file", "blob", &at]).map(Some)
}

/// What follows the yes on the head at `commit`, by its whole name,
/// which moves `files`, where main's list was `read` so: nothing
/// where main keeps no list or the head moves no path of it.
fn line(commit: &str, read: &Result<Option<String>, String>, files: &[String]) -> Option<String> {
    match read {
        Ok(None) => None,
        Ok(Some(text)) => named(text, files).map(|file| {
            format!(
                "the machine that merges runs merge tools built from {}, which {} moves, \
                 so a merge by another hand leaves them behind main until they are \
                 rebuilt: the keeper of main merges this head and rebuilds them at the \
                 merge; do not merge it yourself, whatever is said above, and send the \
                 keeper the head whole, {commit}, by a question",
                plainly(file),
                short(commit)
            )
        }),
        Err(why) => Some(format!(
            "git didn't read what the merge tools are built from at origin's main, so \
             whether {} moves any of it isn't known: {}; before merging it, ask the \
             keeper of main by a question that names the head whole, {commit}",
            short(commit),
            plainly(why)
        )),
    }
}

/// Says, after the yes on the head at `commit`, by its whole name,
/// which moves `files`, what [`line`] gives of the list at origin's
/// `main` in the repository asked in.
pub fn beside(commit: &str, main: &str, files: &[String]) {
    if let Some(told) = line(commit, &kept(Path::new("."), main), files) {
        eprintln!("merge-net: {told}");
    }
}

#[cfg(test)]
#[path = "tools_tests.rs"]
mod tests;
