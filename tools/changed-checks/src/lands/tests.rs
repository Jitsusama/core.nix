//! Which checks a tree's run lets fail, asked of a repository of each
//! case's own: a main that lists two checks as judged at the merge, a
//! branch cut from the main before it, and what the branch's tree is
//! at when the run asks.

use std::collections::BTreeSet;
use std::fs;

use super::{LIST, WHY, beside};
use crate::quarantine::{self, Held};
use crate::scratch::{Scratch, git_in};

/// The name main goes by in a case's repository.
const MAIN: &str = "main";

/// Commits `text` as `path` in `repo`, on the branch checked out.
fn committed(repo: &Scratch, path: &str, text: &str) {
    let file = repo.join(path);
    fs::create_dir_all(file.parent().expect("under the repo")).expect("made");
    fs::write(file, text).expect("written");
    git_in(repo, &["add", "."]);
    git_in(repo, &["commit", "-qm", path]);
}

/// A repository whose main lists `counted` and then, a commit on,
/// `sized` too, with a branch `head` cut from the first of those and
/// checked out, a commit of its own on it.
fn cut_before(test: &str) -> Scratch {
    let repo = Scratch::new(test);
    fs::create_dir_all(&repo).expect("made");
    git_in(&repo, &["init", "-q", "-b", MAIN]);
    committed(&repo, LIST, "# why each is here\ncounted\n");
    git_in(&repo, &["branch", "head"]);
    committed(&repo, LIST, "# why each is here\ncounted\n\nsized\n");
    git_in(&repo, &["checkout", "-q", "head"]);
    committed(&repo, "change", "the head's own\n");
    repo
}

/// The checks `held` names, in the order held.
fn names(held: &[Held]) -> Vec<&str> {
    held.iter().map(|held| held.test.as_str()).collect()
}

// As on 16 December: a head cut while main failed a check that judges
// the whole tree failed it too, whatever its change, and its run kept
// no pass though main had been mended. Main's list as it is now names
// what ready builds at the merge, so a check main has listed since
// the head was cut is among them.
#[test]
fn a_tree_that_doesnt_hold_main_has_each_check_main_lists_fail_and_block_nothing() {
    let repo = cut_before("lands-behind");
    let root = repo.to_str().expect("text");

    let held = beside(Vec::new(), root, MAIN);

    assert_eq!(
        names(&held),
        ["counted", "sized"],
        "the checks main lists now weren't each held for a tree cut before it"
    );
    let failed = BTreeSet::new();
    for check in &held {
        assert!(
            check.excuses(&failed) && check.said(&failed) == WHY,
            "a failure of {} naming no test blocked, or wasn't said to be judged at what \
             the head lands as: {}",
            check.test,
            check.said(&failed)
        );
    }
}

// A tree that holds main is what lands, and on a machine where ready
// weighs nothing at the merge this run is all that judges it before
// then. A head that took main in by a merge holds it as one cut from
// it does.
#[test]
fn a_tree_that_holds_main_is_held_to_every_check() {
    let repo = cut_before("lands-holds");
    let root = repo.to_str().expect("text");
    git_in(&repo, &["merge", "-q", "--no-edit", MAIN]);

    assert!(
        beside(Vec::new(), root, MAIN).is_empty(),
        "a head that took main in was let fail a check judged at the merge"
    );

    git_in(&repo, &["checkout", "-q", MAIN]);
    assert!(
        beside(Vec::new(), root, MAIN).is_empty(),
        "main's own tree was let fail a check judged at the merge"
    );
}

// The list that excuses is main's, so a head can't add the check it
// fails to its own copy, and one that drops a name from its copy is
// still let fail what ready will build.
#[test]
fn the_list_read_is_mains_and_never_the_trees_own() {
    let repo = cut_before("lands-own-list");
    let root = repo.to_str().expect("text");
    committed(&repo, LIST, "its-own\n");

    assert_eq!(
        names(&beside(Vec::new(), root, MAIN)),
        ["counted", "sized"],
        "the head's own copy of the list was read, where main's is the one ready builds by"
    );
}

// Where git can't say the tree is behind main, as of a main it doesn't
// know, or main keeps no such list, as a repository built on this one
// may not, nothing is let fail.
#[test]
fn a_main_git_doesnt_know_or_one_with_no_list_lets_nothing_fail() {
    let repo = cut_before("lands-unknown");
    let root = repo.to_str().expect("text");

    assert!(
        beside(Vec::new(), root, "refs/remotes/origin/main").is_empty(),
        "a main git doesn't know let a check fail"
    );

    git_in(&repo, &["checkout", "-q", MAIN]);
    git_in(&repo, &["rm", "-q", LIST]);
    git_in(&repo, &["commit", "-qm", "no list"]);
    git_in(&repo, &["checkout", "-q", "head"]);
    assert!(
        beside(Vec::new(), root, MAIN).is_empty(),
        "a main that keeps no list let a check fail"
    );
}

// Main's quarantine comes first, so a check it holds by subtests is
// judged by that entry, and what is added is added after it.
#[test]
fn mains_quarantine_stands_before_what_is_judged_at_the_merge() {
    let repo = cut_before("lands-quarantined");
    let root = repo.to_str().expect("text");
    let listed = r#"[{"test": "vm-a", "reason": "r", "subtests": ["test_p"]}]"#;
    let quarantined = quarantine::parse(listed).expect("it reads");

    let held = beside(quarantined, root, MAIN);

    assert_eq!(names(&held), ["vm-a", "counted", "sized"]);
    assert!(
        !held[0].excuses(&BTreeSet::new()),
        "an entry of main's quarantine that names subtests excused a failure naming none"
    );
}
