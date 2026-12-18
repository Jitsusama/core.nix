//! The cases of a row that says its act's word is a path
//! (`takes.path`): read as an act where it names the folders a path
//! from the root may be under, and run for no ask, its asker told
//! what mends it, where it names none, what is no folder's path from
//! the root, or the hosts of an https address beside them.

use serde_json::json;

use super::tests::{declarers, declaring};
use super::{TELLS, asked};

/// The act these cases declare.
const ACT: &str = "opens-a-file";

/// What refuses every ask of a row whose folders are none or no
/// folder's path from the root.
fn names_no_folder() -> String {
    format!(
        "kestrel's act opens-a-file names the folders its word may be under, and what it \
         names is none or no folder's path from the root, so it is run for no ask. What \
         mends it is its declaration naming each folder from the root, with no `.` or `..` \
         part, no space, quote or backslash and no slash at its end, or leaving \"takes\" \
         out, in kestrel's configuration, which is for whoever keeps kestrel to bring \
         about. No ask runs opens-a-file there until then: {TELLS}"
    )
}

// A session shows the person a file of the machine he sits at, so an
// act there is told which file. A word that is an https address
// names none: a row now says the folders a path from the root may
// be under, and stays an act.
#[test]
fn a_row_that_names_the_folders_its_word_may_be_under_is_read_as_an_act() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let longest = format!("/{}", "a".repeat(2047));
    for (roots, case) in [
        (json!(["/srv/notes"]), "one folder"),
        (
            json!(["/srv/notes", "/home/someone/work", "/srv/.kept/a-1_b"]),
            "several, one whose part opens with a dot",
        ),
        (json!(["/srv/..."]), "a part of three dots, which is a name"),
        (json!([longest]), "one of 2048 bytes, the longest a word is"),
    ] {
        let file = declaring(
            folder.path(),
            &json!({ACT: {"runs": ["/bin/true"], "takes": {"path": roots}}}),
        );
        assert_eq!(
            asked(&file, ACT, &declarers(), "kestrel").map(|act| act.runs),
            Ok(vec!["/bin/true".to_owned()]),
            "{case}: a row naming the folders its word may be under is an act"
        );
    }
    let fed = declaring(
        folder.path(),
        &json!({ACT: {"runs": ["/bin/true"], "takes": {"path": ["/srv/notes"], "input": 1024}}}),
    );
    assert!(
        asked(&fed, ACT, &declarers(), "kestrel").is_ok(),
        "and one that is fed beside its path is an act too"
    );
}

// A row that says the key and names no folder by it would take any
// path, or none, if the key were read past. A folder said in part,
// or with a part that climbs, is under nothing a reader can tell by
// its text, so it names none either. It runs for no ask, and says so.
#[test]
fn a_row_whose_path_names_no_whole_folder_runs_for_no_ask_and_says_what_mends_it() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    for (roots, case) in [
        (json!([]), "none named"),
        (json!("/srv/notes"), "a word in the list's place"),
        (json!(["/"]), "the root alone, which every path is under"),
        (json!([""]), "a folder of no letters"),
        (json!(["srv/notes"]), "one not from the root"),
        (json!(["~/notes"]), "one from a home no node reads"),
        (json!(["/srv/notes/"]), "a slash at its end"),
        (json!(["/srv//notes"]), "an empty part"),
        (json!(["/srv/./notes"]), "a part that is one dot"),
        (json!(["/srv/../notes"]), "a part that climbs"),
        (json!(["/srv/notes/.."]), "one that ends climbing"),
        (json!(["/srv/my notes"]), "a space"),
        (json!(["/srv/it's"]), "a quote"),
        (json!(["/srv/a\\b"]), "a backslash"),
        (json!(["/srv/caf\u{e9}"]), "a letter past ASCII"),
        (json!([format!("/{}", "a".repeat(2048))]), "2049 bytes"),
        (json!([7]), "a number"),
        (
            json!(["/srv/notes", "notes"]),
            "one that is none among those that are",
        ),
    ] {
        let file = declaring(
            folder.path(),
            &json!({ACT: {"runs": ["/bin/true"], "takes": {"path": roots}}}),
        );
        assert_eq!(
            asked(&file, ACT, &declarers(), "kestrel"),
            Err(names_no_folder()),
            "{case}"
        );
    }
}

// An act is handed one word, and its row says what kind: a row that
// says both kinds would leave the node to choose which a word is.
#[test]
fn a_row_that_says_an_address_and_a_path_runs_for_no_ask_and_says_what_mends_it() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({ACT: {
            "runs": ["/bin/true"],
            "takes": {"https": ["pages.example"], "path": ["/srv/notes"]},
        }}),
    );
    assert_eq!(
        asked(&file, ACT, &declarers(), "kestrel"),
        Err(format!(
            "kestrel's act opens-a-file says its word is an https address and says it is \
             a path too, and an act takes one word of one kind, so it is run for no ask. \
             What mends it is its declaration leaving out the \"https\" or the \"path\" \
             of its \"takes\", in kestrel's configuration, which is for whoever keeps \
             kestrel to bring about. No ask runs opens-a-file there until then: {TELLS}"
        )),
        "a row that says both kinds of word runs for no ask"
    );
}
