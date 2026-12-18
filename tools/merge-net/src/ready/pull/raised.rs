//! The head that raises a held count, whose raise is read before it
//! merges.
//!
//! A stand-in, which reads no figure and says no line: the cases
//! beside it are asked of it first, and fail by what they assert.

use std::path::Path;

/// Where a tree keeps the figures its counts are held at.
const FIGURES: &str = "tests/rules/held-counts.nix";

/// The file of figures as the head holds it, as origin's main does,
/// and as the commit they parted at did.
#[derive(Debug, Default)]
struct Held {
    head: String,
    main: String,
    parted: String,
}

/// Each count the head raises: none, here.
fn raised(_: &Held) -> Vec<(&str, u64, u64)> {
    Vec::new()
}

/// The file of figures at the three commits: empty at each, here.
fn kept(_: &Path, _: &str, _: &str) -> Result<Held, String> {
    Ok(Held::default())
}

/// What follows the yes on a head: nothing, here.
fn told(_: &str, _: &[String], _: &dyn Fn() -> Result<Held, String>) -> Option<String> {
    None
}

/// Says what follows the yes on the head at `commit`: nothing, here.
pub fn beside(commit: &str, main: &str, files: &[String]) {
    if let Some(told) = told(commit, files, &|| kept(Path::new("."), commit, main)) {
        eprintln!("merge-net: {told}");
    }
}

#[cfg(test)]
#[path = "raised_tests.rs"]
mod tests;
