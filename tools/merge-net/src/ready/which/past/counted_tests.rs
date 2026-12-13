//! A run main has moved past, of a head one of whose lines of the
//! old-words list counts a file main moved: the list's program is
//! still to run where main moved that file since the run, as the
//! road says beside it, and not where it moved it before.

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use super::super::tests::laid;
use super::{RAN_WITH, here};
use crate::state::short;
use crate::tests::{git_in, scratch};

/// The list, from the repository's root.
const LIST: &str = "mycelium/tests/old-words.txt";

/// A file the list counts, which main alone moves.
const COUNTED: &str = "mycelium/src/e.rs";

/// A file of code the head moves beside the list.
const CODE: &str = "mycelium/src/a.rs";

/// A file main alone moves that the head's lines count none of.
const MAINS: &str = "mycelium/src/b.rs";

/// The list, a line a file.
const LINES: &str = "src/a.rs 3\nsrc/e.rs 5\nsrc/g.rs 6\n";

/// Why the list's program is still to run, main's moves read since
/// `since`.
fn why(since: &str) -> String {
    format!(
        "a line of the old-words list and the file it counts having moved, one by the head \
         and one by main since {}, which that program alone holds to each other",
        short(since)
    )
}

/// Forty lines of code, line `moved` said again.
fn code(moved: usize) -> String {
    let lines: Vec<String> = (1..=40)
        .map(|line| {
            let again = if line == moved { ", again" } else { "" };
            format!("// line {line}{again}\n")
        })
        .collect();
    lines.concat()
}

/// What `head` is told in `repo` against `main`, `ran` named as the
/// main its run was made with.
fn told(repo: &Path, head: &str, main: &str, ran: Option<&str>, moves: &[&str]) -> String {
    let named = |word: &str| ran.filter(|_| word == RAN_WITH).map(OsString::from);
    let moves: Vec<String> = moves.iter().map(|&file| file.to_owned()).collect();
    here(repo, (head, main), &moves, &named).unwrap_or_default()
}

#[test]
fn a_counted_file_main_moved_since_the_run_leaves_the_lists_program_to_run() {
    let repo = scratch("past-counted");
    let base = laid(
        &repo,
        &[(LIST, LINES), (COUNTED, "// e\n"), (MAINS, "// b\n")],
    );
    let head = laid(&repo, &[(LIST, &LINES.replace("src/e.rs 5", "src/e.rs 2"))]);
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
        )) && past.ends_with(&format!(" of the merge with this main, {}", why(&ran))),
        "a head whose line of the list counts a file main moved since its run wasn't left \
         the list's program to run on this main's merge: {past}"
    );
    assert!(
        with_this.ends_with(&stands(&main)),
        "a run made with the very main read was asked the list's program again: {with_this}"
    );
    assert!(
        moved_before.ends_with(&stands(&before)),
        "a run made since main last moved the file the head's line counts was asked the \
         list's program again: {moved_before}"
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
    let lowered = LINES.replace("src/e.rs 5", "src/e.rs 2");
    let head = laid(&repo, &[(LIST, &lowered), (CODE, &code(30))]);
    git_in(&repo, &["checkout", "-q", &base]);
    // In the code, a line far from the head's; and the file the
    // head's line of the list counts.
    let main = laid(&repo, &[(CODE, &code(5)), (COUNTED, "// e, said main\n")]);
    let said = told(&repo, &head, &main, None, &[LIST, CODE]);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.contains("; (2) passed: in the 1 file both moved since, no line main changed")
            && said.contains(
                "stands where (4) ends 0, and the head may land once its writer has run \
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
