//! A machine declares the program that takes down a tree its `cut`
//! made, beside the cut and the maker of a sprout's own folder.

use std::fs;

use super::super::read;

/// What a machine declaring `trees` says of itself when it is
/// written out again, as a node says it to its realm.
fn said_with(trees: &str) -> serde_json::Value {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("declared.json");
    fs::write(
        &file,
        format!(
            r#"{{"reach": ["internet"], "outlives": [], "costs_money": true,
                "taints": [], "trees": {trees}}}"#
        ),
    )
    .expect("the declaration is written");
    serde_json::to_value(read(&file).expect("it reads")).expect("it says itself")
}

// A tree cut for a start that began no session stood until its
// machine was remade: 621 MB on one worker, for a start its
// launcher refused. The tree stands in the home of the session's
// account, which the node can't write, so the machine declares the
// program that takes one down, as it declares the one that cuts it.
#[test]
fn a_machine_declares_what_takes_a_tree_down_beside_its_cut() {
    let said = said_with(
        r#"{"cut": "/nix/store/cut/bin/cut", "own": "/nix/store/own/bin/own",
            "fell": "/nix/store/fell/bin/fell"}"#,
    );
    assert_eq!(
        said["trees"]["fell"], "/nix/store/fell/bin/fell",
        "the program reads as declared, and is said again when written out"
    );
    assert_eq!(
        said["trees"]["cut"], "/nix/store/cut/bin/cut",
        "beside the way to cut a tree"
    );
    assert_eq!(
        said["trees"]["own"], "/nix/store/own/bin/own",
        "and the maker of a sprout's own folder"
    );
}
