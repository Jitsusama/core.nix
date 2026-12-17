//! The cases of the commit a run compares with, found in a tree a fenced
//! session can write: what the tree replaces or lacks moves no base and
//! starts no program.

use super::*;
use crate::testing::{fired_in_its_own, git_does, git_in, promisor, ran};

/// An empty commit in the git tree `top` that says `what`: its id.
fn committed(top: &Path, what: &str) -> String {
    git_in(top, &["commit", "-q", "--allow-empty", "-m", what]);
    git_in(top, &["rev-parse", "HEAD"])
}

/// A git tree in `folder` whose main has one commit: its top and that
/// commit.
fn tree_in(folder: &Path) -> (PathBuf, String) {
    git_in(folder, &["init", "-q", "-b", "main", "tree"]);
    let top = folder.join("tree");
    let start = committed(&top, "start");
    (top, start)
}

// A session can have its tree replace a commit with one of other
// parents, and the base read was then nearer the change than the true
// one: fewer files read as changed, so fewer checks ran.
#[test]
fn a_runs_base_is_found_whatever_commit_the_tree_replaces() {
    let folder = tempfile::tempdir().expect("a folder");
    let (top, start) = tree_in(folder.path());
    let theirs = committed(&top, "main moves");
    git_in(&top, &["checkout", "-q", "-b", "change", &start]);
    let change = committed(&top, "a change");
    git_in(&top, &["replace", "--graft", &change, &theirs]);
    assert_eq!(
        base_of(&words(&format!("--base {theirs}")), &top, &change),
        Some(start),
        "the base was moved by a commit the tree replaces"
    );
    assert_eq!(
        git_in(&top, &["merge-base", &change, &theirs]),
        theirs,
        "git in the tree's own repository never read the commit replaced"
    );
}

// A base that names a commit the tree lacks had git fetch it from the
// promisor remote the tree's config names, by the program that config
// names for the far side, as the person, outside the fence of the
// session that wrote it.
#[test]
fn a_base_the_tree_lacks_starts_no_promisor_remote_for_it() {
    let folder = tempfile::tempdir().expect("a folder");
    let here = folder.path();
    let (top, _) = tree_in(here);
    promisor(here, &top);
    let lacked = "1".repeat(40);
    assert_eq!(
        base_of(&words(&format!("--base {lacked}")), &top, "HEAD"),
        None,
        "a base the tree lacks was found"
    );
    let ran = ran(here);
    assert!(ran.is_empty(), "the repository's {ran:?} ran");
    assert!(
        !git_does(&top, &["merge-base", "HEAD", &lacked]),
        "git in the tree's own repository found a commit it lacks"
    );
    fired_in_its_own(here, &["promisor"]);
}
