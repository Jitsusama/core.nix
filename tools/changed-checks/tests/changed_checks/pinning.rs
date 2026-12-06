//! A working tree that is its commit, read at that commit: what is
//! evaluated and what the change reaches name the tree the run builds
//! and keeps, whatever the checkout does while the run goes.

use std::fs;

use super::alone::vm_alone;
use super::{BASE, MOVED, RECORDED, StandIn, WORKING, kept_alone, kept_behind, text};

/// A comparison of one system's checks that builds nothing.
const COMPARING: [&str; 2] = ["--system", "x86_64-linux"];

/// The commit the stand-in's tree is, once it has no change in it.
const COMMIT: &str = "fedcba9876543210fedc";

/// What the run says of a tree read at its commit.
const READ_AT_IT: &str = "changed-checks: the working tree is its commit, fedcba987654, and \
                          is read at it: what is saved or committed in the checkout while this \
                          run goes is no part of it\n";

/// Each flake the stand-in Nix was asked to evaluate, in order.
fn evaluated(stand_in: &StandIn) -> Vec<String> {
    fs::read_to_string(stand_in.path("evaluated"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Where each change git was asked for ran to, in order.
fn changes_to(stand_in: &StandIn) -> Vec<String> {
    fs::read_to_string(stand_in.path("diffs"))
        .unwrap_or_default()
        .lines()
        .filter_map(|asked| Some(asked.split_once(' ')?.1.to_owned()))
        .collect()
}

// The commit a clean tree is was read once, and the tree then
// evaluated as it stood, a chunk at a time over minutes. A file saved
// or a commit made meanwhile gave the later chunks another tree's
// derivations: they were kept by the commit, built beside flake words
// pinned to the commit, and sent to a lent builder under its name. So
// a tree that is its commit is evaluated at it, names and derivations
// both, as the base is at its own, and the run says so.
#[test]
fn a_tree_that_is_its_commit_is_evaluated_at_that_commit() {
    let stand_in = StandIn::new("pinning-evaluated-at-it");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("clean"), "").expect("written");

    let ran = stand_in.run(&COMPARING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let repo = stand_in.path("repo").display().to_string();
    let at = |commit: &str| format!("git+file://{repo}?rev={commit}#checks.x86_64-linux");
    let evaluated = evaluated(&stand_in);
    let at_it = evaluated
        .iter()
        .filter(|flake| **flake == at(COMMIT))
        .count();
    assert!(
        at_it >= 2
            && evaluated
                .iter()
                .all(|flake| *flake == at(COMMIT) || *flake == at("0123456789abcdef0123")),
        "a tree that is its commit was evaluated as it stood: {evaluated:?}"
    );
    assert_eq!(
        said.matches(READ_AT_IT).count(),
        1,
        "the run didn't say once that it reads the tree at its commit: {said}"
    );
}

// A tree with changes no commit holds can only be read as it stands,
// and is told nothing of a commit.
#[test]
fn a_tree_with_changes_in_it_is_evaluated_as_it_stands() {
    let stand_in = StandIn::new("pinning-as-it-stands");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);

    let ran = stand_in.run(&COMPARING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let as_it_stands = format!(
        "git+file://{}#checks.x86_64-linux",
        stand_in.path("repo").display()
    );
    let evaluated = evaluated(&stand_in);
    assert!(
        evaluated
            .iter()
            .filter(|flake| **flake == as_it_stands)
            .count()
            >= 2
            && !evaluated.iter().any(|flake| flake.contains(COMMIT))
            && !said.contains("is its commit"),
        "a tree with changes in it wasn't evaluated as it stands: {evaluated:?}\n{said}"
    );
}

// What the change reaches decides which checks keep a recorded
// derivation unevaluated, and git was asked of the change to the tree
// as it stood, which a checkout worked in under a run answers for
// another tree than the one evaluated. Of a tree that is its commit
// git is asked the change to that commit; of one with changes in it,
// to the tree, as before.
#[test]
fn what_a_change_reaches_is_asked_of_the_commit_a_clean_tree_is() {
    let stand_in = kept_alone("pinning-reaches", MOVED, "M\ta.nix\n");
    let asked_of = |clean: bool| {
        let _ = fs::remove_file(stand_in.path("diffs"));
        if clean {
            fs::write(stand_in.path("clean"), "").expect("written");
        }
        let ran = stand_in.run(&COMPARING);
        assert!(ran.status.success(), "{}", text(&ran.stderr));
        changes_to(&stand_in)
    };

    let with_changes = asked_of(false);
    assert!(
        !with_changes.is_empty() && with_changes.iter().all(|to| to == "the tree"),
        "a tree with changes in it wasn't asked of as it stands: {with_changes:?}"
    );
    let at_its_commit = asked_of(true);
    assert!(
        !at_its_commit.is_empty() && at_its_commit.iter().all(|to| to == COMMIT),
        "a tree that is its commit was asked of as it stood: {at_its_commit:?}"
    );
}

// Two more ask what a change reaches, and no case ran either on a tree
// that is its commit: the VM tests judged each by what it read alone,
// where the change reaches what they read together, and those judged
// by what they read at a head of main recorded before the base. Asked
// of the tree as it stood, either keeps a derivation unevaluated for a
// tree the run never read.
#[test]
fn what_a_change_reaches_of_the_vm_tests_is_asked_of_the_commit_too() {
    let alone = vm_alone("pinning-vm-alone", "M\ttests/x.nix\n");
    let behind = kept_behind("pinning-vm-behind", RECORDED, "M\ta.nix\n", "M\ta.nix\n");
    for (stand_in, judged) in [
        (&alone, "evaluates 1 of x86_64-linux's 2 VM tests"),
        (
            &behind,
            "the change reaches nothing x86_64-linux's 1 VM tests read at 9876543210fe",
        ),
    ] {
        let _ = fs::remove_file(stand_in.path("diffs"));
        fs::write(stand_in.path("clean"), "").expect("written");

        let ran = stand_in.run(&COMPARING);

        let said = text(&ran.stderr);
        assert!(ran.status.success(), "{said}");
        assert!(
            said.contains(judged),
            "the VM tests weren't judged by what they read: {said}"
        );
        // What main changed from the recorded head runs to the base.
        let asked = changes_to(stand_in);
        assert!(
            asked.iter().any(|to| to == COMMIT)
                && asked
                    .iter()
                    .all(|to| to == COMMIT || to == "0123456789abcdef0123"),
            "a tree that is its commit was asked of as it stood, the run having said \
             \"{judged}\": {asked:?}"
        );
    }
}
