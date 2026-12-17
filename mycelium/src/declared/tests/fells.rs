//! A machine declares the program that takes down a tree its `cut`
//! made, beside the cut and the maker of a sprout's own folder; and
//! the program that cuts a tree of a repository it has a checkout of.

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

// A cell whose work is in another repository names it, and the
// machine it begins on cuts a tree of its own checkout of that one:
// by a program of its own, since the one that cuts a zone's tree is
// given a path within one checkout. The machine declares it beside
// the others, and its node says it again to its realm, so a machine
// beside knows which machines cut one before it asks.
#[test]
fn a_machine_declares_what_cuts_a_tree_of_a_repository_beside_its_cut() {
    let said =
        said_with(r#"{"cut": "/nix/store/cut/bin/cut", "repository": "/nix/store/of/bin/cut-of"}"#);
    assert_eq!(
        said["trees"]["repository"], "/nix/store/of/bin/cut-of",
        "the program reads as declared, and is said again when written out"
    );
    assert_eq!(
        said["trees"]["cut"], "/nix/store/cut/bin/cut",
        "beside the way to cut a zone's tree"
    );
    for unsaid in [
        "",
        r#", "repository": 7"#,
        r#", "repository": "bin/cut-of""#,
    ] {
        let said = said_with(&format!(r#"{{"cut": "/nix/store/cut/bin/cut"{unsaid}}}"#));
        assert_eq!(
            (&said["trees"]["cut"], said["trees"].get("repository")),
            (&serde_json::json!("/nix/store/cut/bin/cut"), None),
            "one unsaid or no whole path is left out, and the cut stands beside{unsaid}"
        );
    }
}

// A build from before the word reads none, and a later one may be
// told one it can't run: either way the machine cuts its trees and
// makes its sprouts' folders still, and names no program that takes
// a tree down.
#[test]
fn what_takes_a_tree_down_misshapen_or_unsaid_leaves_the_rest_standing() {
    for fell in [
        "",
        r#", "fell": 7"#,
        r#", "fell": null"#,
        r#", "fell": """#,
        r#", "fell": "fell""#,
        r#", "fell": "bin/fell""#,
        r#", "fell": ["/nix/store/fell/bin/fell"]"#,
        r#", "fell": {"program": "/nix/store/fell/bin/fell"}"#,
    ] {
        let said = said_with(&format!(
            r#"{{"cut": "/nix/store/cut/bin/cut", "own": "/nix/store/own/bin/own"{fell}}}"#
        ));
        assert_eq!(
            said["trees"]["cut"], "/nix/store/cut/bin/cut",
            "the way to cut a tree stands beside{fell}"
        );
        assert_eq!(
            said["trees"]["own"], "/nix/store/own/bin/own",
            "and the maker of a sprout's own folder"
        );
        assert!(
            said["trees"].get("fell").is_none(),
            "and no program is named by{fell}"
        );
        assert_eq!(
            said["reach"][0], "internet",
            "nor is the rest spoiled by{fell}"
        );
    }
}
