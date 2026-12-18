//! The checks a run before a merge leaves to the run on the merge's own
//! tree, each with the twin it builds in its place, unless the change
//! moves what says how the crate is built.
//!
//! Where the writers' gate doesn't speak for the checks that build
//! mycelium's crate again to run its tests (`left.rs`), a run built
//! each of them: the tests compiled optimised, in a debug build and
//! linked statically, the longest chains it has.
//! `tools/merge-net/left-to-the-merge.txt` says what that cost. Its
//! lines are pairs, as the net's list's are (`net.rs`): the check left,
//! and its twin, the debug build of the same tests, which the run
//! builds.
//!
//! A check is left so only where nothing the change moves can part
//! the two builds otherwise than as every change of the crate's lines
//! does: the tree is its commit, and the change moves no manifest,
//! lock, build script, toolchain file or cargo configuration, wherever
//! it lies, no `flake.lock`, no Nix file under mycelium/, no line of
//! conditional compilation in the crate's Rust but `#[cfg(test)]`, and
//! not the list itself. A change that moves one has both built, as
//! before. So has one whose twin this run leaves to the writers' gate,
//! since the twin is then built by no run before the merge.
//!
//! The list is read from the change's merge base, as the others are,
//! and only by a run of the checks the writers' gate builds for. A
//! run that only names leaves nothing, so the net, which builds each
//! check a merge moved, builds these at the main that holds the merge,
//! and is all that does at each main: the set mycelium's keeper lays
//! builds them too, but at the newest main that moved the crate,
//! which may hold several merges.
//!
//! What is left is said on standard output in the line the net's list
//! is said by, so `merge-net ready` says it again with its yes
//! (`tools/merge-net/src/ready/own/left.rs`).
//!
//! What this gives up: a fault only the optimised or the static build
//! of the tests shows, in a change that moved none of the above, is
//! found on what merged and by no run before it, where it is the
//! merge's writer's to take back.

use super::net::{Pair, SAID, pairs};
use super::{GATED, list_at};

/// The list of the checks left to the merge's own tree, as the tree
/// keeps it.
pub const LIST: &str = "tools/merge-net/left-to-the-merge.txt";

/// The pairs the list at `base` names in the repository at `root`,
/// for a run of `system`'s checks: none where the base holds no such
/// list, git can't read it, or the run is of a system the writers'
/// gate builds nothing for, whose every check is built.
pub fn read(root: &str, base: &str, system: &str) -> Vec<Pair> {
    (system == GATED)
        .then(|| list_at(root, base, LIST))
        .flatten()
        .map(|text| pairs(&text))
        .unwrap_or_default()
}

/// What is said of `left`, a check left to the merge's own tree with
/// `twin` built here.
pub fn said_left(left: &str, twin: &str) -> String {
    format!(
        "{SAID}{left}; its twin {twin} is built here, and the change moves nothing that says \
         how the crate is built: no manifest, lock, mycelium/nix/ or cfg line"
    )
}

#[cfg(test)]
mod tests {
    use super::said_left;

    #[test]
    fn what_is_left_to_the_merge_is_said_in_the_line_ready_says_again() {
        assert_eq!(
            said_left("tests-as-shipped", "tests-in-dev"),
            "left to the net at main: tests-as-shipped; its twin tests-in-dev is built here, \
             and the change moves nothing that says how the crate is built: no manifest, \
             lock, mycelium/nix/ or cfg line",
            "the line opens as the net's does, which is the one ready reads"
        );
    }
}
