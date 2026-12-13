//! A line of the old-words list and the file it counts, moved one by
//! a head and one by main: no file is both's, so git reads nothing
//! shared, and the program that holds the two to each other is
//! still to run on the merge's tree.

use std::fs;

use crate::ready::which::here;
use crate::ready::which::tests::laid;
use crate::tests::{git_in, scratch};

/// The list, from the repository's root.
const LIST: &str = "mycelium/tests/old-words.txt";

/// A file the list counts.
const COUNTED: &str = "mycelium/src/e.rs";

/// Another the list counts.
const OTHER: &str = "mycelium/src/g.rs";

/// A list of three lines, a line a file.
const LINES: &str = "src/a.rs 3\nsrc/e.rs 5\nsrc/g.rs 6\n";

/// Nine lines of code.
const NINE: &str =
    "// one\n// two\n// three\n// four\n// five\n// six\n// seven\n// eight\n// nine\n";

/// What follows the program's ask where main moved no file of the
/// head's.
const ONLY: &str = ", and nothing more, main having moved no file of the head's; the landing \
                    line says that tree's id, the main it was made with and the program's \
                    counts";

/// The program's ask where main moved `files`, which lines the head
/// changes count, said of them as `lines`.
fn by_main(files: &str, lines: &str) -> String {
    format!(
        "`cargo test --test sources`, unless it ran on a merge's tree made since main last \
         moved {files}, counted by {lines} that program alone holds to each other"
    )
}

/// The program's ask where main changed the line that counts `file`,
/// which the head moves.
fn by_head(file: &str) -> String {
    format!(
        "`cargo test --test sources`, unless it ran on a merge's tree made since main last \
         moved the old-words list, where it changed the line that counts {file}, which the \
         head moves, a line and a file that program alone holds to each other"
    )
}

/// How one line and its file are said.
const ONE: &str = "a line of the old-words list the head changes, a line and a file";

/// What a head that lays `head` is told against each of `mains`,
/// each laid on the base the head was cut at: a repository named
/// `name` that holds [`LINES`] as the list and [`NINE`] as each of
/// the two files it counts.
fn roads<const MAINS: usize>(
    name: &str,
    head: &[(&str, &str)],
    mains: [&[(&str, &str)]; MAINS],
) -> [String; MAINS] {
    let repo = scratch(name);
    let base = laid(&repo, &[(LIST, LINES), (COUNTED, NINE), (OTHER, NINE)]);
    let moves: Vec<String> = head.iter().map(|(file, _)| (*file).to_owned()).collect();
    let head = laid(&repo, head);
    let told = mains.map(|main| {
        git_in(&repo, &["checkout", "-q", &base]);
        let main = laid(&repo, main);
        here(&repo, &head, &main, &moves).unwrap_or_default()
    });
    fs::remove_dir_all(&repo).unwrap();
    told
}

#[test]
fn a_file_main_moved_whose_line_of_the_list_the_head_changes_asks_the_lists_program() {
    let lowered = LINES.replace("src/e.rs 5", "src/e.rs 2");
    let said = NINE.replace("one", "one, said main");
    let [counted, other] = roads(
        "which-counted-main",
        &[(LIST, &lowered)],
        [&[(COUNTED, &said)], &[(OTHER, &said)]],
    );
    assert!(
        counted.contains("and with it none of the 1 file")
            && counted.contains("; git merges the two with no conflict as the tree ")
            && counted.ends_with(&format!(
                ", so a gate and a second step that passed stand; still to run, on that \
                 tree, on a machine lent for builds: {}{ONLY}",
                by_main(COUNTED, ONE)
            ))
            && !counted.contains("nothing is run again"),
        "a head that lowers a file's line of the list, main having moved that file and \
         none of the head's, wasn't asked the list's program on the merge's tree: {counted}"
    );
    assert!(
        other.ends_with("a gate and a second step that passed stand, and nothing is run again"),
        "a head that lowers one file's line of the list was asked a run where main moved \
         another file the list counts: {other}"
    );
}

#[test]
fn a_line_of_the_list_main_changed_for_a_file_the_head_moves_asks_the_lists_program() {
    let said = NINE.replace("nine", "nine, said the head");
    let [counted, other] = roads(
        "which-counted-head",
        &[(COUNTED, &said)],
        [
            &[(LIST, &LINES.replace("src/e.rs 5", "src/e.rs 2"))],
            &[(LIST, &LINES.replace("src/g.rs 6", "src/g.rs 1"))],
        ],
    );
    assert!(
        counted.contains("and with it none of the 1 file")
            && counted.ends_with(&format!(
                "still to run, on that tree, on a machine lent for builds: {}{ONLY}",
                by_head(COUNTED)
            ))
            && !counted.contains("nothing is run again"),
        "a head that moves a file whose line of the list main lowered wasn't asked the \
         list's program on the merge's tree: {counted}"
    );
    assert!(
        other.ends_with("a gate and a second step that passed stand, and nothing is run again"),
        "a head that moves one file the list counts was asked a run where main lowered \
         another file's line: {other}"
    );
}

#[test]
fn a_counted_file_both_moved_asks_the_lists_program_before_what_the_code_asks() {
    let head = [
        (LIST, &*LINES.replace("src/e.rs 5", "src/e.rs 2")),
        (COUNTED, &*NINE.replace("nine", "nine, said the head")),
    ];
    // Main's line far from the head's, whose id holds, and one inside
    // the three around it, which leaves the file to its owners' read.
    let [far, beside] = roads(
        "which-counted-both",
        &head,
        [
            &[(COUNTED, &NINE.replace("one", "one, said main"))],
            &[(COUNTED, &NINE.replace("six", "six, said main"))],
        ],
    );
    let asked = by_main(COUNTED, ONE);
    assert!(
        far.contains("and with it 1 of the 2 files")
            && far.contains(&format!(
                "on a machine lent for builds: {asked}; and, unless they ran on a merge's \
                 tree made since main last moved one of those files, where the head touches \
                 the crate's code, the library's tests whole"
            )),
        "a head that lowers a file's line of the list and moves the file, main having moved \
         it too, wasn't asked the list's program before the library's tests: {far}"
    );
    assert!(
        beside.contains(&format!(
            "on a machine lent for builds: {asked}; and, by the others, the library's tests \
             whole and every test program the head adds or changes;"
        )),
        "a head whose counted file is left to its owners' read, its line of the list \
         lowered by the head, wasn't asked the list's program before the library's tests: \
         {beside}"
    );
}

#[test]
fn two_files_main_moved_whose_lines_the_head_changes_are_each_named() {
    let lowered = LINES
        .replace("src/e.rs 5", "src/e.rs 2")
        .replace("src/g.rs 6", "src/g.rs 1");
    let said = NINE.replace("one", "one, said main");
    let [both] = roads(
        "which-counted-two",
        &[(LIST, &lowered)],
        [&[(COUNTED, &said), (OTHER, &said)]],
    );
    let asked = by_main(
        &format!("{COUNTED}, {OTHER}"),
        "lines of the old-words list the head changes, lines and files",
    );
    assert!(
        both.ends_with(&format!("on a machine lent for builds: {asked}{ONLY}")),
        "a head that lowers two files' lines of the list, main having moved both files, \
         wasn't told each file: {both}"
    );
}
