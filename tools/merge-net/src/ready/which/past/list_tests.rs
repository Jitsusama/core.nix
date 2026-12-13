//! A run main has moved past, of a head that moves the old-words
//! list: the list is held by its own lines and by no nearness, and
//! its program is asked on the merge with the main read, whatever
//! run stood before.

use std::ffi::OsString;
use std::fs;

use super::super::tests::laid;
use super::{RAN_WITH, here};
use crate::state::short;
use crate::tests::{git_in, scratch};

/// The list, from the repository's root.
const LIST: &str = "mycelium/tests/old-words.txt";

/// A file main alone moves.
const MAINS: &str = "mycelium/src/b.rs";

/// What a head that moves the list hears after a run that stands.
const ASKED: &str = "; `cargo test --test sources` is run on the tree of the merge with this \
                     main all the same, the head moving the old-words list, which that \
                     program holds to files the head may never move";

/// Forty lines of the list, a line a file, each of `lowered` saying
/// none.
fn list(lowered: &[usize]) -> String {
    let lines: Vec<String> = (1..=40)
        .map(|line| {
            let most = if lowered.contains(&line) { 0 } else { line };
            format!("src/f{line:02}.rs {most}\n")
        })
        .collect();
    lines.concat()
}

#[test]
fn a_line_main_lowered_beside_the_heads_in_the_list_fails_no_term_and_its_program_is_asked() {
    let repo = scratch("past-list");
    let base = laid(&repo, &[(LIST, &list(&[])), (MAINS, "// b\n")]);
    let head = laid(&repo, &[(LIST, &list(&[30]))]);
    git_in(&repo, &["checkout", "-q", &base]);
    // The second line above the head's own: inside the ten of the
    // second term, and inside the three an id is made with.
    let main = laid(&repo, &[(LIST, &list(&[28]))]);
    let told = here(&repo, (&head, &main), &[LIST.to_owned()], &|_| None).unwrap_or_default();
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        told.contains(": (1) passed: git merges the two with no conflict as the tree ")
            && told.contains(
                "; (2) passed: in the 0 files both moved since, the old-words list aside, \
                 which stands by its own lines, no line main changed lies 10 lines or fewer \
                 from one the head changed, in the merged file; (3) passed: "
            )
            && told.ends_with(&format!(
                "a red there is its writer's revert inside ten minutes{ASKED}"
            )),
        "a head whose line of the list main lowered a line two above wasn't told each term \
         passed, the list aside, and its program asked on this main's merge: {told}"
    );
}

#[test]
fn a_run_past_which_main_moved_no_file_of_the_heads_still_asks_the_lists_program() {
    let repo = scratch("past-list-unmoved");
    let base = laid(&repo, &[(LIST, &list(&[])), (MAINS, "// b\n")]);
    let head = laid(&repo, &[(LIST, &list(&[30]))]);
    git_in(&repo, &["checkout", "-q", &base]);
    let ran = laid(&repo, &[(MAINS, "// b, once\n")]);
    let main = laid(&repo, &[(MAINS, "// b, twice\n")]);
    let named = |word: &str| (word == RAN_WITH).then(|| OsString::from(&ran));
    let told = here(&repo, (&head, &main), &[LIST.to_owned()], &named).unwrap_or_default();
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        told.ends_with(&format!(
            "main has moved to {} and with it none of the 1 file {} moves under mycelium/, \
             so a run made on that merge's tree stands{ASKED}",
            short(&main),
            short(&head)
        )),
        "a head that moves the list, past whose run main moved a file it never touches, \
         wasn't asked the list's program on this main's merge: {told}"
    );
}
