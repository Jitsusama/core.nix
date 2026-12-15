//! The cases of what the machine knows of the landings: how core's
//! merges and his looks are read, from git itself and a look's file as
//! the harness writes one, and what an unread source leaves unknown.

use std::fs;

use super::super::tests::{TEN, landing};
use super::*;
use crate::axes::landings::mirror::tests::merged as repository;

/// The files known as moved, by change.
fn moved(known: &Known) -> Vec<(&str, Vec<&str>)> {
    known
        .moved
        .iter()
        .map(|(change, files)| (change.as_str(), files.iter().map(String::as_str).collect()))
        .collect()
}

#[test]
fn each_merge_of_cores_main_is_read_with_the_files_it_moved() {
    let root = tempfile::tempdir().expect("a scratch folder");
    // The first rewrites a file main held, the second adds two, one with
    // a space in its name, and the third moves nothing.
    let changes: [&[&str]; 3] = [&["x/a.rs"], &["x/b.rs", "y/b c.rs"], &[]];
    repository(
        root.path(),
        "core.git",
        &[("x/a.rs", "as it was")],
        &changes,
    );
    let landed = [landing(0, "WRITER1", "core.nix#1", None)];
    let now = crate::now_ms() / 1000;
    let known = read(root.path(), root.path(), now, &landed);
    assert_eq!(
        moved(&known),
        [
            ("core.nix#1", vec!["x/a.rs"]),
            ("core.nix#2", vec!["x/b.rs", "y/b c.rs"]),
            ("core.nix#3", vec![]),
        ],
        "git's log of a main wasn't read as each merge and its files"
    );
    assert!(
        known.reached.is_empty() && known.opened.is_empty(),
        "with no look opened something reached him, or a look was read from nowhere"
    );
}

#[test]
fn a_log_is_read_by_its_records_whatever_blank_lines_git_lays_between() {
    let log = "\u{1}aaa Merge pull request #7 from J/b\n\nx/a.rs\nx/b.rs\n\n\u{1}bbb A squash \
               (#8)\n\ny/c.rs\n\u{1}ccc the first\n\nz\n\u{1}ddd Merge pull request #7 from \
               J/older\n\nw\n";
    let merged = merged(log);
    let files =
        |change: &str| -> Vec<&str> { merged[change].1.iter().map(String::as_str).collect() };
    assert_eq!(merged.len(), 2, "a commit that merged no change was kept");
    assert_eq!(
        merged["core.nix#7"].0, "aaa",
        "an older merge of a change won"
    );
    assert_eq!(
        (files("core.nix#7"), files("core.nix#8")),
        (vec!["x/a.rs", "x/b.rs"], vec!["y/c.rs"]),
        "a merge's files weren't its own, or a squash's subject named no change"
    );
}

#[test]
fn a_look_he_opened_is_read_with_whose_it_was_and_when() {
    let look = |address: &str, more: &str| {
        format!(
            r#"{{"v":1,"id":"a","at":"2026-12-06T09:00:00.000Z","session":"s",
                "address":"{address}","state":"opened"{more}}}"#
        )
    };
    let texts = [
        look("WRITER1", r#","openedAt":"2026-12-06T10:00:00.000Z""#),
        look("WRITER1", ""),
        look("OTHER01", r#","openedAt":"2026-12-06T10:00:00.000Z""#),
        look("WRITER1", r#","openedAt":"ten""#),
        "not a look".to_owned(),
    ];
    let sessions = BTreeSet::from(["WRITER1"]);
    assert_eq!(
        opened(&texts, &sessions),
        [Opened {
            by: "WRITER1".to_owned(),
            at: TEN / 1000,
        }],
        "only the look he opened, of a session asked of, with a time that reads, is one"
    );
}

#[test]
fn a_machine_that_reads_nothing_knows_nothing_and_says_no_piece_seen() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let landed = [landing(0, "WRITER1", "core.nix#1", None)];
    assert_eq!(
        read(root.path(), root.path(), TEN / 1000, &landed),
        Known::default(),
        "with no mirror and no looks something was known"
    );
    // A day whose landings each gave him something asks nothing of the
    // machine, so a look laid there is never read.
    let looks = root.path().join("pi/agentic-harness.pi/looks");
    fs::create_dir_all(&looks).expect("a folder of looks");
    fs::write(
        looks.join("a.json"),
        r#"{"id":"a","address":"WRITER1","openedAt":"2026-12-06T10:00:00Z"}"#,
    )
    .expect("a look written");
    let gave = [landing(0, "WRITER1", "core.nix#1", Some("a page"))];
    assert_eq!(
        read(root.path(), root.path(), TEN / 1000, &gave),
        Known::default(),
        "a day with no quiet landing read the machine all the same"
    );
    assert_eq!(
        read(root.path(), root.path(), TEN / 1000, &landed).opened,
        [Opened {
            by: "WRITER1".to_owned(),
            at: TEN / 1000,
        }],
        "a look in the folder wasn't read for a session with a quiet landing"
    );
}
