//! The cases of the line that follows a yes for a head that moves
//! what the merge tools are built from: which paths bring it, what it
//! says, and whose copy of the list is read.

use std::fs;

use super::*;
use crate::ready::weighed::tests::put;
use crate::tests::{git_in, scratch};

/// A head, by its whole name.
const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// A list as main keeps one: a comment, a blank line, a file, a
/// folder, and a file with blanks about its line.
const KEPT: &str = "# What the merge tools are built from.\n\nflake.lock\n\
                    tools/merge-net/src/\n  modules/crate-reach/Cargo.toml  \n";

/// The paths a case's head moves.
fn moved(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| (*file).to_owned()).collect()
}

/// What follows a yes for [`HEAD`] where main's list reads as `text`
/// and the head moves `files`.
fn follows(text: &str, files: &[&str]) -> Option<String> {
    line(HEAD, &Ok(Some(text.to_owned())), &moved(files))
}

#[test]
fn a_yes_for_a_head_that_moves_what_the_merge_tools_are_built_from_sends_it_to_the_keeper() {
    for (files, file) in [
        (&["docs/net.md", "flake.lock"][..], "flake.lock"),
        (
            &["tools/merge-net/src/ready/pull/tools.rs"][..],
            "tools/merge-net/src/ready/pull/tools.rs",
        ),
        (
            &["modules/crate-reach/Cargo.toml"][..],
            "modules/crate-reach/Cargo.toml",
        ),
    ] {
        assert_eq!(
            follows(KEPT, files),
            Some(format!(
                "the machine that merges runs merge tools built from {file}, which \
                 0123456789ab moves, so a merge by another hand leaves them behind main \
                 until they are rebuilt: the keeper of main merges this head and rebuilds \
                 them at the merge; do not merge it yourself, whatever is said above, and \
                 send the keeper the head whole, {HEAD}, by a question"
            )),
            "a yes for a head that moves {file}, which the merge tools are built from, \
             doesn't send it to the keeper of main, or names another path, or not the \
             head whole"
        );
    }
}

#[test]
fn a_yes_for_a_head_that_moves_nothing_the_merge_tools_are_built_from_has_no_line_after_it() {
    let apart = [
        "tools/merge-net/his-side.txt",
        "tools/merge-net/quarantine/vm-a.json",
        "tools/merge-net/srcs/a.rs",
        "flake.lock.md",
        "docs/flake.lock",
        "modules/crate-reach/Cargo.toml.orig",
    ];
    assert_eq!(
        follows(KEPT, &apart),
        None,
        "a head that moves no path the list names, only paths beside them, is sent to \
         the keeper of main"
    );
    assert_eq!(
        follows("# flake.lock\n\n", &["flake.lock"]),
        None,
        "a comment of the list was read as a path it names"
    );
    assert_eq!(
        line(HEAD, &Ok(None), &moved(&["flake.lock"])),
        None,
        "a main that keeps no list sent a head to the keeper of main"
    );
}

#[test]
fn a_list_of_what_the_merge_tools_are_built_from_that_git_cant_read_is_said_after_the_yes() {
    assert_eq!(
        line(HEAD, &Err("git said no".to_owned()), &moved(&["docs/a.md"])),
        Some(format!(
            "git didn't read what the merge tools are built from at origin's main, so \
             whether 0123456789ab moves any of it isn't known: git said no; before merging \
             it, ask the keeper of main by a question that names the head whole, {HEAD}"
        )),
        "a list that couldn't be read let a head by with no word, or with no way to take"
    );
}

#[test]
fn what_the_merge_tools_are_built_from_is_read_from_main_and_never_from_the_head() {
    let repo = scratch("tools-built-from");
    put(&repo, "flake.lock", "1\n");
    assert_eq!(
        kept(&repo, "main"),
        Ok(None),
        "a main that keeps no list was read as keeping one"
    );
    put(&repo, LIST, "flake.lock\n");
    // The head takes its path off the list, and moves it.
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    put(&repo, LIST, "# Nothing.\n");
    put(&repo, "flake.lock", "2\n");
    let read = kept(&repo, "main");
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        read,
        Ok(Some("flake.lock\n".to_owned())),
        "the list was read from the head's tree, where a head takes itself off it, or \
         not read at all"
    );
}
