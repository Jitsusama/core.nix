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

/// A file outside the folder that a head and main each lay.
const OUTSIDE: &str = "notes.txt";

/// A list of three lines, a line a file, under a line of its own
/// words.
const LINES: &str = "# the old words\nsrc/a.rs 3\nsrc/e.rs 5\nsrc/g.rs 6\n";

/// Nine lines of code.
const NINE: &str =
    "// one\n// two\n// three\n// four\n// five\n// six\n// seven\n// eight\n// nine\n";

/// What follows the program's ask where main moved no file of the
/// head's.
const ONLY: &str = ", and nothing more, main having moved no file of the head's; the landing \
                    line says that tree's id, the main it was made with and the program's \
                    counts";

/// What follows the program's ask before what the head's files that
/// main moved ask.
const UNLESS: &str = "; and, unless they ran on a merge's tree made since main last moved a \
                      file of the head's, where the head touches the crate's code, the \
                      library's tests whole";

/// What a head main moved no file of, and no counted file's other
/// half, is told last.
const NOTHING: &str = "a gate and a second step that passed stand, and nothing is run again";

/// How one line and its file are said, main having moved the file.
const ONE: &str = "a line of the old-words list the head changes, a line and a file";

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
         moved the old-words list or {file}, the file the head moves whose line of the list \
         main changed, a line and a file that program alone holds to each other"
    )
}

/// [`LINES`], the first counted file's line lowered.
fn lowered() -> String {
    LINES.replace("src/e.rs 5", "src/e.rs 2")
}

/// [`NINE`], `line` said again by `sayer`.
fn nine(line: &str, sayer: &str) -> String {
    NINE.replace(line, &format!("{line}, said {sayer}"))
}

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
    let said = nine("one", "main");
    let [counted, other] = roads(
        "which-counted-main",
        &[(LIST, &lowered())],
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
        other.ends_with(NOTHING),
        "a head that lowers one file's line of the list was asked a run where main moved \
         another file the list counts: {other}"
    );
}

#[test]
fn a_line_taken_out_whole_is_read_and_the_lists_own_words_and_a_line_laid_are_not_a_file() {
    // The counted file's line taken out whole, the list's own words
    // changed, and a line laid for a file main never moved.
    let taken = "# the old words, said again\nsrc/a.rs 3\nsrc/g.rs 6\nsrc/z.rs 1\n";
    let said = nine("one", "main");
    let [counted, other] = roads(
        "which-counted-out",
        &[(LIST, taken)],
        [&[(COUNTED, &said)], &[(OTHER, &said)]],
    );
    // The list's own words alone.
    let [words] = roads(
        "which-counted-words",
        &[(LIST, &LINES.replace("old words", "old words, said again"))],
        [&[(COUNTED, &said)]],
    );
    assert!(
        counted.ends_with(&format!(
            "on a machine lent for builds: {}{ONLY}",
            by_main(COUNTED, ONE)
        )),
        "a head that takes a file's line out of the list whole, main having moved that \
         file, wasn't asked the list's program for that file alone: {counted}"
    );
    assert!(
        other.ends_with(NOTHING),
        "a head that leaves a file's line as it was, beside one it takes out, was asked a \
         run where main moved that file: {other}"
    );
    assert!(
        words.ends_with(NOTHING),
        "a head that changes the list's own words alone was asked a run where main moved a \
         file the list counts: {words}"
    );
}

#[test]
fn a_line_of_the_list_main_changed_for_a_file_the_head_moves_asks_the_lists_program() {
    let [counted, other] = roads(
        "which-counted-head",
        &[(COUNTED, &nine("nine", "the head"))],
        [
            &[(LIST, &lowered())],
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
        other.ends_with(NOTHING),
        "a head that moves one file the list counts was asked a run where main lowered \
         another file's line: {other}"
    );
}

#[test]
fn a_counted_file_both_moved_asks_the_lists_program_before_what_the_code_asks() {
    let lowered = lowered();
    let head = [(LIST, &*lowered), (COUNTED, &*nine("nine", "the head"))];
    // Main's line far from the head's, whose id holds, and one inside
    // the three around it, which the file's own lines hold.
    let [far, beside] = roads(
        "which-counted-both",
        &head,
        [
            &[(COUNTED, &nine("one", "main"))],
            &[(COUNTED, &nine("six", "main"))],
        ],
    );
    let asked = by_main(COUNTED, ONE);
    assert!(
        far.contains("and with it 1 of the 2 files")
            && far.contains(&format!("on a machine lent for builds: {asked}{UNLESS}")),
        "a head that lowers a file's line of the list and moves the file, main having moved \
         it too, wasn't asked the list's program before the library's tests: {far}"
    );
    assert!(
        beside.contains("stand and no owner's read is asked")
            && beside.contains(&format!(
                "on a machine lent for builds: {asked}{UNLESS} and every test program the \
                 head adds or changes,"
            )),
        "a head whose counted file main laid a line beside, its line of the list lowered \
         by the head, wasn't asked the list's program before the library's tests: {beside}"
    );
}

#[test]
fn a_counted_file_main_alone_moved_is_asked_before_another_file_both_moved() {
    let lowered = lowered();
    let said = nine("one", "main");
    let [told] = roads(
        "which-counted-beside",
        &[(LIST, &*lowered), (OTHER, &*nine("nine", "the head"))],
        [&[(COUNTED, &said), (OTHER, &said)]],
    );
    assert!(
        told.contains("and with it 1 of the 2 files")
            && told.contains(&format!(
                "on a machine lent for builds: {}{UNLESS}",
                by_main(COUNTED, ONE)
            )),
        "a head that lowers one file's line of the list and moves another file, main having \
         moved both files, wasn't asked the list's program for the first before what the \
         second asks: {told}"
    );
}

#[test]
fn two_files_main_moved_whose_lines_the_head_changes_are_each_named() {
    let lowered = lowered().replace("src/g.rs 6", "src/g.rs 1");
    let said = nine("one", "main");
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

#[test]
fn a_counted_file_whose_merge_git_makes_only_with_a_conflict_remakes_the_head() {
    let [told] = roads(
        "which-counted-conflict",
        &[(LIST, &lowered()), (OUTSIDE, "the head's\n")],
        [&[(COUNTED, &nine("one", "main")), (OUTSIDE, "main's\n")]],
    );
    assert!(
        told.contains("and with it none of the 1 file")
            && told.ends_with(
                "moves under mycelium/; git merges the two only with a conflict, so the \
                 head is remade on main and gated again"
            ),
        "a head whose line of the list counts a file main moved, which git merges with \
         main only with a conflict, wasn't told it is remade: {told}"
    );
}
