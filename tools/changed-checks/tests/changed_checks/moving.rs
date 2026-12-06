//! A checkout that leaves its commit while the run evaluates it: the
//! run then has no commit, for what it builds or for what it keeps.

use std::fs;

use super::building::kept_as_files;
use super::{StandIn, text};

/// The commit the stand-in's tree is when a run begins.
const BEGAN_AT: &str = "fedcba9876543210fedc";

/// A stand-in whose tree is its commit when the run begins and another
/// commit once its derivations were evaluated, with a check, `new`,
/// whose file the store doesn't hold, so it is built from the flake.
fn leaves_its_commit(test: &str) -> StandIn {
    let stand_in = kept_as_files(test, &[]);
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(
        stand_in.path("head-once-evaluated"),
        "0000111122223333aaaa\n",
    )
    .expect("written");
    let invalid = format!("{}\n", stand_in.path("n.drv").display());
    fs::write(stand_in.path("invalid"), invalid).expect("written");
    stand_in
}

/// Whether a run of `stand_in` said its tree left its commit, built
/// `new` from the tree as it stands and no check at a commit, and kept
/// what it evaluated by neither the commit nor its tree.
fn had_no_commit(stand_in: &StandIn, said: &str) -> bool {
    let repo = stand_in.path("repo");
    let as_it_stands = format!(" git+file://{}#checks.x86_64-linux.new", repo.display());
    let built = stand_in.built();
    let kept = |by: &str| {
        let file = format!("cache/changed-checks/{by}-x86_64-linux.json");
        stand_in.path(&file).exists()
    };
    said.contains(
        "changed-checks: the working tree was fedcba987654 when this run began to compare it \
         and is 000011112222 now, so this run has no commit: what it builds from the flake is \
         built from the tree as it stands, and what it evaluated is kept by no commit\n",
    ) && built.contains(&as_it_stands)
        && !built.contains("?rev=")
        && !kept(BEGAN_AT)
        && !kept(&format!("trees/tree-of-{BEGAN_AT}"))
}

// The tree's commit is read before the tree is evaluated, and the
// evaluation reads the tree as it stands, over minutes. A checkout
// that moved meanwhile gave derivations of another tree, which were
// kept under the first commit's name, where a later run at that commit
// evaluates nothing, and handed to one build beside flake words pinned
// to that commit: one build of two trees, under a line saying it was
// the commit the run compared. The commit is read again before the
// build beside the VM tests' evaluation begins: a tree no longer at it
// has no commit for this run.
#[test]
fn a_tree_that_left_its_commit_before_the_build_beside_is_built_as_it_stands() {
    let stand_in = leaves_its_commit("moving-before-beside");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build", "--no-vm"]);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert!(
        had_no_commit(&stand_in, &said),
        "a tree that left its commit was built or kept at it: {said}\n{}",
        stand_in.built()
    );
}

// And again once the whole evaluation ends, for the build after it.
#[test]
fn a_tree_that_left_its_commit_while_evaluated_is_built_as_it_stands_after() {
    let stand_in = leaves_its_commit("moving-while-evaluated");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--build"]);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert!(
        had_no_commit(&stand_in, &said),
        "a tree that left its commit was built or kept at it: {said}\n{}",
        stand_in.built()
    );
}
