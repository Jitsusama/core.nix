//! Whether a kept pass already stands for a candidate, so the train lands
//! it with no run. Not yet: none stands, and every candidate runs, which
//! `stood_tests.rs` fails on until the rule is here.

use std::path::{Path, PathBuf};

/// The kept pass that stands for a candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Stood {
    /// The candidate's tree, as git names it.
    pub tree: String,
    /// The commit that holds the same tree, whose pass stands.
    pub commit: String,
}

/// Where a kept pass is read from.
pub(super) struct Kept<'a> {
    /// The net's state folder.
    pub root: &'a Path,
    /// The train's checkout, which holds the candidate and its riders.
    pub checkout: &'a Path,
    /// nix-offload's folder of passes, a file a commit, where the
    /// machine keeps one.
    pub passed: Option<PathBuf>,
    /// What the merge-net asked was built from, as `build.rs` lists it.
    pub built: &'a str,
}

/// The kept pass that stands for `candidate`, cut on main at `base`
/// from the riders at `merged`, by what is `kept`, or nothing when the
/// candidate runs.
pub(super) fn stood(
    _kept: &Kept,
    _base: &str,
    _candidate: &str,
    _merged: &[String],
) -> Option<Stood> {
    None
}

/// What the train says as it lands `candidate` on the pass that
/// `stood` for it.
pub(super) fn said(_candidate: &str, _stood: &Stood) -> String {
    String::new()
}

#[cfg(test)]
#[path = "stood_tests.rs"]
mod tests;
