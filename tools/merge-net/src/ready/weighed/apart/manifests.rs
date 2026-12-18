//! The cases of a head that moves a crate's manifest: its yes stands
//! past a main that moved files under the manifest's folder, says
//! which, and is kept under a word of its own; a lock the head
//! moves, and a manifest at the tree's top, still stop it.

use std::fs;

use serde_json::json;

use super::paths::kept;
use super::tests::{ONE, moved, stands, told};
use super::*;

/// What stops the yes of a head that moves `head` past a main that
/// moved `main`, by their names alone.
fn stop(head: &[&str], main: &[&str]) -> Option<String> {
    let names = |files: &[&str]| -> Vec<String> {
        let owned = files.iter().map(|file| (*file).to_owned());
        owned.collect()
    };
    stopped_by(&names(head), &names(main))
}

/// What stops a head that moves `own`, which main's file is built
/// from.
fn built(own: &str) -> Option<String> {
    Some(format!(
        "moved a file built from {own}, which the head moves"
    ))
}

// As on 18 December: #15193 moved the crate's manifest, and each
// of six weighings that passed every term was stopped by a file
// main moved elsewhere in the crate's folder.
#[test]
fn a_head_that_moves_a_manifest_in_a_folder_stands_by_its_names_past_files_under_it() {
    let manifest = ["modules/net/Cargo.toml"];
    let crates = ["mycelium/Cargo.toml", "mycelium/src/a.rs"];
    assert_eq!(
        [
            stop(&manifest, &["modules/net/deep/a.rs"]),
            stop(&manifest, &["modules/net/src/y.rs", "docs/b.md"]),
            stop(&crates, &["mycelium/src/b.rs", "mycelium/tests/c.rs"]),
        ],
        [None, None, None],
        "a head that moves a crate's manifest, and not its lock, is weighed again \
         past a main that moved other files under the manifest's folder"
    );
}

// The lock is the versions every line runs on, and a manifest at
// the top would be over every crate: neither is given up.
#[test]
fn a_lock_the_head_moves_or_a_manifest_at_the_top_still_stops_its_yes_past_files_under_it() {
    let both = ["modules/net/Cargo.toml", "modules/net/Cargo.lock"];
    assert_eq!(
        [
            stop(&["modules/net/Cargo.lock"], &["modules/net/src/y.rs"]),
            stop(&both, &["modules/net/src/y.rs"]),
            stop(&["Cargo.toml"], &["docs/b.md"]),
            stop(&["Cargo.lock"], &["docs/b.md"]),
        ],
        [
            built("modules/net/Cargo.lock"),
            built("modules/net/Cargo.lock"),
            built("Cargo.toml"),
            built("Cargo.lock"),
        ],
        "a head that moves a crate's lock, its lock beside its manifest, or a \
         manifest or lock at the tree's top isn't weighed again past a main that \
         moved a file under it, or isn't told which of its files stopped the yes"
    );
}

// What main moved of the pair the head was weighed with stops it
// as before: the manifest and the lock land as they were weighed.
#[test]
fn a_manifest_head_is_still_weighed_again_where_main_moved_the_manifest_or_its_lock() {
    let manifest = ["modules/net/Cargo.toml"];
    assert_eq!(
        [
            stop(&manifest, &["modules/net/Cargo.toml"]),
            stop(&manifest, &["modules/net/Cargo.lock"]),
            stop(&manifest, &["modules/Cargo.toml"]),
        ],
        [
            Some("moved modules/net/Cargo.toml, which the head moves too".to_owned()),
            Some(
                "moved modules/net/Cargo.lock, which a file the head moves is built from"
                    .to_owned()
            ),
            Some("moved modules/Cargo.toml, which a file the head moves is built from".to_owned()),
        ],
        "a head that moves a crate's manifest stands past a main that moved that \
         manifest, the crate's lock or a manifest above it"
    );
}

/// The sentence a yes says of `files` main moved under the folder
/// of `manifest`, which the head moves, `first` among them.
fn lands_built(files: &str, manifest: &str, first: &str, they: &str) -> String {
    format!(
        " It moved {files} under the folder of {manifest}, which the head moves \
         ({first}): {they} built by the head's manifest beside the lock that was \
         weighed, so build that crate on the merge once it lands."
    )
}

/// [`stands`] of a head of one file, with `said` laid before what
/// the yes says of paths taken away.
fn stands_with(said: &str) -> (Option<String>, Vec<String>) {
    let (line, told) = stands(ONE.0, ONE.1, "");
    let cut = ". No file either moved";
    (
        line.map(|line| line.replacen(cut, &format!(".{said} No file either moved"), 1)),
        told,
    )
}

#[test]
fn a_yes_that_stands_past_files_under_a_manifest_the_head_moves_says_how_many_and_the_first() {
    let on_main = ["docs/b.md", "modules/net/deep/b.rs", "modules/net/src/a.rs"];
    let two = told("apart-manifest-two", &on_main, &["modules/net/Cargo.toml"]);
    assert_eq!(
        two,
        stands_with(&lands_built(
            "2 files",
            "modules/net/Cargo.toml",
            "modules/net/deep/b.rs among them",
            "each lands"
        )),
        "the yes of a head that moves a crate's manifest doesn't stand past a main \
         that moved two files under its folder, or doesn't say how many it moved \
         there, the first of them and what the writer is to build once it lands"
    );
    let one = told(
        "apart-manifest-one",
        &["modules/net/src/a.rs"],
        &["modules/net/Cargo.toml"],
    );
    assert_eq!(
        one,
        stands_with(&lands_built(
            "1 file",
            "modules/net/Cargo.toml",
            "modules/net/src/a.rs",
            "it lands"
        )),
        "the yes that stands past one file under the head's manifest counts it as \
         several, or names it as one among others"
    );
}

// Two crates' manifests, a file under each: the count is of both,
// and the yes names the first manifest and how many more.
#[test]
fn a_yes_past_files_under_two_manifests_of_the_heads_counts_both_and_names_the_first() {
    let on_main = ["modules/far/x.rs", "modules/net/src/a.rs", "tools/kit/b.rs"];
    let on_head = [
        "modules/net/Cargo.toml",
        "modules/quiet/Cargo.toml",
        "tools/kit/Cargo.toml",
    ];
    let said = told("apart-manifest-several", &on_main, &on_head).0;
    let wanted = ". It moved 2 files under the folders of modules/net/Cargo.toml and 1 more \
                  of the manifests the head moves (modules/net/src/a.rs among them): each \
                  lands built by the head's manifest beside the lock that was weighed, so \
                  build those crates on the merge once it lands. No file either moved";
    assert!(
        said.as_ref().is_some_and(|line| line.contains(wanted)),
        "the yes of a head that moves three crates' manifests, past a main that moved \
         a file under two of them, doesn't count the files under both, or doesn't \
         name the first of the two and that one more was moved under: {said:?}"
    );
}

// A head whose manifest main moved nothing under says nothing of
// it, and names no lock it never moved.
#[test]
fn a_manifest_head_main_moved_nothing_under_says_no_file_lands_built_by_it() {
    let far = told(
        "apart-manifest-far",
        &["docs/b.md", "modules/network/x.rs"],
        &["modules/net/Cargo.toml"],
    );
    assert_eq!(
        far,
        stands(ONE.0, ONE.1, ""),
        "the yes of a head that moves a crate's manifest, past a main that moved no \
         file under its folder, says one lands built by it, or says main moved no \
         file under the folder of a lock the head never moved"
    );
}

// A red build on main after a merge is laid beside these lines.
#[test]
fn a_yes_that_stood_past_files_under_the_heads_manifest_is_kept_under_a_word_of_its_own() {
    let on = |name: &str, on_main: &[&str], on_head: &[&str]| {
        let case = moved(name, &[], on_main, on_head);
        let yes = kept(&case, ExitCode::SUCCESS);
        let _ = fs::remove_dir_all(&case.0);
        (yes.0, yes.2.map(|line| line["on"].clone()))
    };
    let crates = ["modules/net/src/a.rs"];
    assert_eq!(
        [
            on("apart-kept-manifest", &crates, &["modules/net/Cargo.toml"]),
            on(
                "apart-kept-gated-manifest",
                &crates,
                &["harness/b.ts", "modules/net/Cargo.toml"]
            ),
            // A manifest main moved nothing under is a plain yes.
            on(
                "apart-kept-manifest-far",
                &["docs/b.md"],
                &["modules/net/Cargo.toml"]
            ),
        ],
        [
            (true, Some(json!("yes-manifest"))),
            (true, Some(json!("yes-harness-manifest"))),
            (true, Some(json!("yes"))),
        ],
        "a yes that stood past files under a manifest the head moves isn't kept \
         under a word of its own, a harness head's isn't under one that says both, \
         or one main moved nothing under is kept as though it had"
    );
}
