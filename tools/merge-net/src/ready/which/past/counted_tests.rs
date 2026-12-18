//! A run main has moved past, of a head and a main that moved a line
//! of the old-words list and the file it counts between them: the
//! list's program is still to run where main moved the list or the
//! file since the run, as the road says beside it, and not where it
//! last moved them before; and no run stands on a merge git makes
//! only with a conflict.

use std::fs;

use super::super::tests::laid;
use super::list_tests::{code, told};
use crate::state::short;
use crate::tests::{git_in, scratch};

/// The list, from the repository's root.
const LIST: &str = "mycelium/tests/old-words.txt";

/// A file the list counts.
const COUNTED: &str = "mycelium/src/e.rs";

/// A file of code the head moves beside the list.
const CODE: &str = "mycelium/src/a.rs";

/// A file main alone moves that the head's lines count none of.
const MAINS: &str = "mycelium/src/b.rs";

/// A file outside the folder that the head and main each lay.
const OUTSIDE: &str = "notes.txt";

/// The list, a line a file.
const LINES: &str = "src/a.rs 3\nsrc/e.rs 5\nsrc/g.rs 6\n";

/// [`LINES`], the counted file's line lowered.
fn lowered() -> String {
    LINES.replace("src/e.rs 5", "src/e.rs 2")
}

/// Why the list's program is still to run, main's moves read since
/// `since`.
fn why(since: &str) -> String {
    format!(
        "a line of the old-words list and the file it counts having moved, one by the head \
         and one by main since {}, which that program alone holds to each other",
        short(since)
    )
}

/// What a head that moves 1 file is told where a run stands past
/// `main`.
fn stands(head: &str, main: &str) -> String {
    format!(
        "main has moved to {} and with it none of the 1 file {} moves under mycelium/, so a \
         run made on that merge's tree stands",
        short(main),
        short(head)
    )
}

#[test]
fn a_counted_file_main_moved_since_the_run_leaves_the_lists_program_to_run() {
    let repo = scratch("past-counted");
    let base = laid(
        &repo,
        &[(LIST, LINES), (COUNTED, "// e\n"), (MAINS, "// b\n")],
    );
    let head = laid(&repo, &[(LIST, &lowered())]);
    git_in(&repo, &["checkout", "-q", &base]);
    // The run is made, and main then moves the file the head's line
    // counts.
    let ran = laid(&repo, &[(MAINS, "// b, once\n")]);
    let main = laid(&repo, &[(COUNTED, "// e, said main\n")]);
    git_in(&repo, &["checkout", "-q", &base]);
    // Main moves that file, the run is made, and main then moves
    // another.
    let before_ran = laid(&repo, &[(COUNTED, "// e, said main\n")]);
    let before = laid(&repo, &[(MAINS, "// b, once\n")]);
    let [past, with_this, moved_before] = [(&main, &ran), (&main, &main), (&before, &before_ran)]
        .map(|(main, ran)| told(&repo, &head, main, Some(ran), &[LIST]));
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        past.contains(&format!(
            "{}; `cargo test --test sources` is still its writer's to run, on the tree ",
            stands(&head, &main)
        )) && past.ends_with(&format!(" of the merge with this main, {}", why(&ran))),
        "a head whose line of the list counts a file main moved since its run wasn't left \
         the list's program to run on this main's merge: {past}"
    );
    assert!(
        with_this.ends_with(&stands(&head, &main)),
        "a run made with the very main read was asked the list's program again: {with_this}"
    );
    assert!(
        moved_before.ends_with(&stands(&head, &before)),
        "a run made since main last moved the file the head's line counts was asked the \
         list's program again: {moved_before}"
    );
}

#[test]
fn a_line_main_changed_since_the_run_for_a_file_the_head_moves_leaves_the_program_to_run() {
    let repo = scratch("past-counted-head");
    let base = laid(
        &repo,
        &[(LIST, LINES), (COUNTED, &code(0)), (MAINS, "// b\n")],
    );
    let head = laid(&repo, &[(COUNTED, &code(30))]);
    git_in(&repo, &["checkout", "-q", &base]);
    // The run is made, and main then lowers the line that counts the
    // file the head moves.
    let ran = laid(&repo, &[(MAINS, "// b, once\n")]);
    let main = laid(&repo, &[(LIST, &lowered())]);
    git_in(&repo, &["checkout", "-q", &base]);
    // Main lowers the line, the run is made, and main then moves
    // another file; or the file itself, far from the head's line.
    let before_ran = laid(&repo, &[(LIST, &lowered())]);
    let before = laid(&repo, &[(MAINS, "// b, once\n")]);
    git_in(&repo, &["checkout", "-q", &before_ran]);
    let file = laid(&repo, &[(COUNTED, &code(5))]);
    let [past, moved_before, file_since] =
        [(&main, &ran), (&before, &before_ran), (&file, &before_ran)]
            .map(|(main, ran)| told(&repo, &head, main, Some(ran), &[COUNTED]));
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        past.contains(&format!(
            "{}; `cargo test --test sources` is still its writer's to run, on the tree ",
            stands(&head, &main)
        )) && past.ends_with(&format!(" of the merge with this main, {}", why(&ran))),
        "a head that moves a file whose line of the list main lowered since its run wasn't \
         left the list's program to run on this main's merge: {past}"
    );
    assert!(
        moved_before.ends_with(&stands(&head, &before)),
        "a run made since main last lowered the line of the file the head moves was asked \
         the list's program again: {moved_before}"
    );
    assert!(
        file_since.contains("and with it 1 of the 1 file")
            && file_since.contains(
                "and the head may land once its writer has run `cargo test --test sources` \
                 on the tree "
            )
            && file_since.contains(&format!(
                " of the merge with this main as well, {}: ",
                why(&before_ran)
            )),
        "a run made before main moved the file itself, whose line main had lowered before \
         it, wasn't left the list's program to run: {file_since}"
    );
}

#[test]
fn a_run_that_stands_by_its_terms_lands_once_the_lists_program_ran_past_a_counted_file() {
    let repo = scratch("past-counted-terms");
    let stood = [
        (LIST, LINES.to_owned()),
        (CODE, code(0)),
        (COUNTED, "// e\n".to_owned()),
    ];
    let stood = stood.each_ref().map(|(file, text)| (*file, text.as_str()));
    let base = laid(&repo, &stood);
    let head = laid(&repo, &[(LIST, &lowered()), (CODE, &code(30))]);
    git_in(&repo, &["checkout", "-q", &base]);
    // In the code, a line far from the head's; and the file the
    // head's line of the list counts.
    let main = laid(&repo, &[(CODE, &code(5)), (COUNTED, "// e, said main\n")]);
    let said = told(&repo, &head, &main, None, &[LIST, CODE]);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.contains("; (2) passed: in the 1 file both moved since, no line main changed")
            && said.contains(
                "; (4) passed: `lints-as-mycelium-passes-clippy --locked`, clippy over \
                 every target as main's check asks it, ended 0 in 7 s in mycelium/ on that \
                 tree, in the tree's own shell; so a green run of the library whole made on \
                 that merge's tree stands, and the head may land once its writer has run \
                 `cargo test --test sources` on the tree "
            )
            && said.contains(&format!(
                " of the merge with this main as well, {}: ",
                why(&base)
            )),
        "a head whose terms pass, one of its lines of the list counting a file main moved, \
         wasn't told the list's program is to run before it lands: {said}"
    );
}

#[test]
fn no_run_stands_on_a_merge_of_a_counted_file_that_git_makes_only_with_a_conflict() {
    let repo = scratch("past-counted-conflict");
    let base = laid(
        &repo,
        &[(LIST, LINES), (COUNTED, "// e\n"), (MAINS, "// b\n")],
    );
    let head = laid(&repo, &[(LIST, &lowered()), (OUTSIDE, "the head's\n")]);
    git_in(&repo, &["checkout", "-q", &base]);
    // Main moves the file the head's line counts and lays, outside
    // the folder, the file the head lays, another way.
    let ran = laid(
        &repo,
        &[(COUNTED, "// e, said main\n"), (OUTSIDE, "main's\n")],
    );
    let main = laid(&repo, &[(MAINS, "// b, once\n")]);
    let said = told(&repo, &head, &main, Some(&ran), &[LIST]);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.ends_with(
            "moves under mycelium/; git merges the two only with a conflict, so no run made \
             before stands, and the head is remade on main and gated again"
        ),
        "a run was told as standing on a merge git makes only with a conflict, though the \
         road beside it says the head is remade: {said}"
    );
}
