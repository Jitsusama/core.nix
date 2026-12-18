//! The cases of the line that follows a yes for a head that raises a
//! held count: which figures bring it, what it says, and which
//! commits' copies of the file are read.

use std::fs;

use super::*;
use crate::ready::weighed::tests::put;
use crate::tests::{git_in, scratch};

/// The head the cases ask of, by its whole name.
const ASKED: &str = "89abcdef0123456789abcdef0123456789abcdef";

/// A file of figures as a tree keeps one, with repeated lines held
/// at `repeats` and VM tests' lines at `vm`: a comment that reads as
/// a figure, the figures, and the days they were set on.
fn figures_at(repeats: u64, vm: u64) -> String {
    format!(
        "# vm-test-lines = 1;\n{{\n  held = {{\n    duplicated-lines = {repeats};\n    \
         vm-test-lines = {vm};\n  }};\n  setOn = {{\n    vm-test-lines = \"2026-12-18\";\n  \
         }};\n}}\n"
    )
}

/// The file as a head holds it, where main and the commit they parted
/// at both hold repeated lines at 10 and VM tests' lines at 20.
fn over_ten_and_twenty(head: String) -> Held {
    Held {
        head,
        main: figures_at(10, 20),
        parted: figures_at(10, 20),
    }
}

/// What follows a yes for [`ASKED`], which moves the file of figures,
/// where the file reads as `held` at the three commits.
fn after_yes(held: &Held) -> Option<String> {
    told(ASKED, &[FIGURES.to_owned()], &|| {
        Ok(Held {
            head: held.head.clone(),
            main: held.main.clone(),
            parted: held.parted.clone(),
        })
    })
}

/// The line that sends [`ASKED`] to the reader of raises for `each`.
fn to_reader(each: &str) -> String {
    format!(
        "89abcdef0123 raises a held count ({each}), and a raise is read by the reader of \
         what the gates let by before it merges: send that reader the head whole, {ASKED}, \
         by a question, and merge at its yes"
    )
}

#[test]
fn a_yes_for_a_head_that_raises_a_held_count_sends_it_to_the_reader_of_raises() {
    assert_eq!(
        after_yes(&over_ten_and_twenty(figures_at(10, 25))),
        Some(to_reader("vm-test-lines from 20 to 25")),
        "a yes for a head that raises one held count doesn't send it to the reader of \
         raises, or names another count or figure, or not the head whole"
    );
    assert_eq!(
        after_yes(&over_ten_and_twenty(figures_at(12, 25))),
        Some(to_reader(
            "duplicated-lines from 10 to 12, vm-test-lines from 20 to 25"
        )),
        "a yes for a head that raises two held counts doesn't name each of them"
    );
}

#[test]
fn a_yes_for_a_head_that_lowers_a_held_count_or_brings_one_has_no_line_after_it() {
    assert_eq!(
        after_yes(&over_ten_and_twenty(figures_at(10, 15))),
        None,
        "a head that lowers a held count is sent to the reader of raises"
    );
    let brought = figures_at(10, 20).replace("  held = {\n", "  held = {\n    suppressions = 5;\n");
    assert_eq!(
        after_yes(&over_ten_and_twenty(brought)),
        None,
        "a head that brings a count main holds at no figure is sent to the reader of raises"
    );
    let said = figures_at(10, 20).replace("# vm-test-lines = 1;", "# vm-test-lines = 99;");
    assert_eq!(
        after_yes(&over_ten_and_twenty(said)),
        None,
        "a comment of the file was read as a figure it holds"
    );
    assert_eq!(
        after_yes(&Held {
            head: figures_at(10, 20),
            main: figures_at(10, 18),
            parted: figures_at(10, 20),
        }),
        None,
        "a figure main lowered after the head was cut is read as the head's raise"
    );
}

#[test]
fn a_yes_for_a_head_that_leaves_the_held_counts_as_they_were_has_no_line_after_it() {
    assert_eq!(
        after_yes(&over_ten_and_twenty(figures_at(10, 20))),
        None,
        "a head that moves the file of figures and no figure in it is sent to the reader \
         of raises"
    );
    let apart = ["docs/net.md".to_owned(), format!("{FIGURES}.orig")];
    assert_eq!(
        told(ASKED, &apart, &|| Err("asked".to_owned())),
        None,
        "git was asked of the figures for a head that doesn't move their file"
    );
}

#[test]
fn held_counts_that_git_cant_read_are_said_after_the_yes() {
    assert_eq!(
        told(ASKED, &[FIGURES.to_owned()], &|| Err(
            "git said no".to_owned()
        )),
        Some(format!(
            "git didn't read the held counts at origin's main and at 89abcdef0123, so \
             whether it raises one isn't known: git said no; before merging it, ask the \
             reader of what the gates let by, by a question that names the head whole, \
             {ASKED}"
        )),
        "figures that couldn't be read let a head by with no word, or with no way to take"
    );
}

#[test]
fn the_held_counts_are_read_by_git_at_the_head_at_main_and_where_they_parted_never_a_tree() {
    let repo = scratch("raised-counts");
    put(&repo, FIGURES, &figures_at(10, 20));
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    let head = put(&repo, FIGURES, &figures_at(10, 25));
    // Main lowers a figure after the head was cut, and the tree asked
    // in holds both higher than any commit does.
    git_in(&repo, &["checkout", "-q", "main"]);
    put(&repo, FIGURES, &figures_at(8, 20));
    fs::write(repo.join(FIGURES), figures_at(99, 99)).unwrap();
    let read = kept(&repo, &head, "main");
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        read.as_ref().map(raised),
        Ok(vec![("vm-test-lines", 20, 25)]),
        "the figures were read from the tree asked in, or not at the head, at main and \
         at the commit they parted at"
    );
}
