//! The head whose merge is the keeper of main's: one that moves what
//! the merge tools are built from.
//!
//! A stand-in, which reads no list and says no line: the cases beside
//! it are asked of it first, and fail by what they assert.

use std::path::Path;

/// The list, as the tree keeps it.
const LIST: &str = "tools/merge-net/tools-built-from.txt";

/// What the list reads as at origin's `main`: nothing, here.
fn kept(_: &Path, _: &str) -> Result<Option<String>, String> {
    Ok(None)
}

/// What follows the yes on a head: nothing, here.
fn line(_: &str, _: &Result<Option<String>, String>, _: &[String]) -> Option<String> {
    None
}

/// Says what follows the yes on the head at `commit`: nothing, here.
pub fn beside(commit: &str, main: &str, files: &[String]) {
    if let Some(told) = line(commit, &kept(Path::new("."), main), files) {
        eprintln!("merge-net: {told}");
    }
}

#[cfg(test)]
#[path = "tools_tests.rs"]
mod tests;
