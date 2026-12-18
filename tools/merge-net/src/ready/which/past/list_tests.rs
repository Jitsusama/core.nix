//! A run main has moved past, of a head that moves the old-words
//! list: the list is held by the first term and by no nearness, and
//! where main moved the list too its program is still to run on the
//! merge with the main read, as the road says beside it.

use std::fs;
use std::path::Path;

use super::super::tests::laid;
use super::tests::lays;
use super::{Checked, Merge, over};
use crate::state::short;
use crate::tests::{git_in, scratch};

/// The list, from the repository's root.
const LIST: &str = "mycelium/tests/old-words.txt";

/// A file of code the head moves beside the list.
const CODE: &str = "mycelium/src/a.rs";

/// A file main alone moves.
const MAINS: &str = "mycelium/src/b.rs";

/// Why the list's program is still to run.
const WHY: &str = "main having moved the old-words list, which that program holds to files \
                   the head may never move";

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

/// Forty lines of code, line `moved` said again.
pub(super) fn code(moved: usize) -> String {
    let lines: Vec<String> = (1..=40)
        .map(|line| {
            let again = if line == moved { ", again" } else { "" };
            format!("// line {line}{again}\n")
        })
        .collect();
    lines.concat()
}

/// What `head` is told in `repo` against `main`, `ran` named as the
/// main its run was made with, by an ask that says this machine
/// lints a merged tree.
pub(super) fn told(
    repo: &Path,
    head: &str,
    main: &str,
    ran: Option<&str>,
    moves: &[&str],
) -> String {
    let named = |word: &str| lays(word, ran);
    let moves: Vec<String> = moves.iter().map(|&file| file.to_owned()).collect();
    let passes = |_: &Merge| Checked::Passed(7);
    over(repo, (head, main), &moves, &named, &passes)
        .expect("a fourth term that passes owes nothing")
        .unwrap_or_default()
}

#[test]
fn a_line_main_lowered_beside_the_heads_in_the_list_fails_no_term_and_its_program_is_asked() {
    let repo = scratch("past-list");
    let stood = [
        (LIST, list(&[])),
        (CODE, code(0)),
        (MAINS, "// b\n".to_owned()),
    ];
    let stood = stood.each_ref().map(|(file, text)| (*file, text.as_str()));
    let base = laid(&repo, &stood);
    let head = laid(&repo, &[(LIST, &list(&[30])), (CODE, &code(30))]);
    git_in(&repo, &["checkout", "-q", &base]);
    // In the list, the second line above the head's own: inside the
    // ten of the second term, and inside the three an id is made
    // with. In the code, a line far from the head's.
    let main = laid(&repo, &[(LIST, &list(&[28])), (CODE, &code(5))]);
    let said = told(&repo, &head, &main, None, &[LIST, CODE]);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.contains(": (1) passed: git merges the two with no conflict as the tree ")
            && said.contains(
                "; (2) passed: in the 1 file both moved since, the old-words list aside, \
                 which the first term holds, no line main changed lies 10 lines or fewer \
                 from one the head changed, in the merged file; (3) passed: "
            )
            && said.contains(
                "; (4) passed: `lints-as-mycelium-passes-clippy --locked`, clippy over \
                 every target as main's check asks it, ended 0 in 7 s in mycelium/ on that \
                 tree, in the tree's own shell; so a green run of the library whole made on \
                 that merge's tree stands, and the head may land once its writer has run \
                 `cargo test --test sources` on the tree "
            )
            && said.ends_with(&format!(
                " of the merge with this main as well, {WHY}: the library's tests are laid \
                 whole on the landed merge at once, their counts said with the landing, and \
                 a red there is its writer's revert inside ten minutes"
            )),
        "a head whose line of the list main lowered a line two above, its code moved far \
         from main's, wasn't told each term passed, the list aside, with the list's \
         program to run before it lands: {said}"
    );
}

#[test]
fn a_run_that_stands_leaves_the_lists_program_to_run_only_past_a_main_that_moved_the_list() {
    let repo = scratch("past-list-stands");
    let base = laid(&repo, &[(LIST, &list(&[])), (MAINS, "// b\n")]);
    let head = laid(&repo, &[(LIST, &list(&[30]))]);
    git_in(&repo, &["checkout", "-q", &base]);
    // Main lowers a line far from the head's, the run is made, and
    // main then moves a file the head never touches.
    let ran = laid(&repo, &[(LIST, &list(&[5]))]);
    let main = laid(&repo, &[(MAINS, "// b, once\n")]);
    git_in(&repo, &["checkout", "-q", &base]);
    // A main that never moves the list.
    let apart_ran = laid(&repo, &[(MAINS, "// b, apart\n")]);
    let apart = laid(&repo, &[(MAINS, "// b, apart again\n")]);
    let [past, with_this, unmoved] = [(&main, &ran), (&main, &main), (&apart, &apart_ran)]
        .map(|(main, ran)| told(&repo, &head, main, Some(ran), &[LIST]));
    fs::remove_dir_all(&repo).unwrap();
    let stands = |main: &str| {
        format!(
            "main has moved to {} and with it none of the 1 file {} moves under mycelium/, \
             so a run made on that merge's tree stands",
            short(main),
            short(&head)
        )
    };
    assert!(
        past.contains(&format!(
            "{}; `cargo test --test sources` is still its writer's to run, on the tree ",
            stands(&main)
        )) && past.ends_with(&format!(" of the merge with this main, {WHY}")),
        "a head whose list main moved before its run, past which main moved another file, \
         wasn't left the list's program to run on this main's merge: {past}"
    );
    assert!(
        with_this.ends_with(&stands(&main)),
        "a run made with the very main read was asked the list's program again: {with_this}"
    );
    assert!(
        unmoved.ends_with(&stands(&apart)),
        "a head whose list main never moved, which the road asks no run of, was asked the \
         list's program by the line beside it: {unmoved}"
    );
}
