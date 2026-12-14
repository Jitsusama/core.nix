//! A run main has moved past, of a head that moves one of the
//! folder's pages: no nearness in a page fails a run, the pages a
//! case reads are counted with what reads them, no name the head
//! takes out is looked for in a page's line or outside the folder,
//! and a name Rust under the folder defines still is none it takes
//! out.

use std::fs;

use super::super::tests::laid;
use super::lines::Change;
use super::list_tests::{code, told};
use super::tests::{BOTH, cut, main_on, text};
use crate::tests::{git_in, scratch};

/// A page of the folder's that a case reads, from the repository's
/// root.
const PAGE: &str = "mycelium/RETRIES.md";

/// The page of the calls, which the sources' program reads.
const CALLS: &str = "mycelium/tests/calls.md";

/// A page of the folder's that no case reads.
const UNREAD: &str = "mycelium/scripts/README.md";

/// The list, from the repository's root.
const LIST: &str = "mycelium/tests/old-words.txt";

/// A file of Rust outside the folder.
const OUTSIDE: &str = "modules/other/src/b.rs";

/// A file of Rust under the folder that no head here moves.
const OTHER: &str = "mycelium/src/c.rs";

/// A change at line `at` that takes out `out` and lays `laid`.
fn change(at: usize, out: &[&str], laid: &[&str]) -> Change {
    let owned = |lines: &[&str]| lines.iter().map(|&line| line.to_owned()).collect();
    Change {
        file: PAGE.to_owned(),
        at,
        out: owned(out),
        laid: owned(laid),
    }
}

/// Forty lines of one paragraph of a page, line `moved` said again.
fn page(moved: usize) -> String {
    let lines: Vec<String> = (1..=40)
        .map(|line| {
            let again = if line == moved { " again" } else { "" };
            format!("line {line}{again}\n")
        })
        .collect();
    lines.concat()
}

/// Forty lines of the list, line `lowered` saying none.
fn list(lowered: usize) -> String {
    let lines: Vec<String> = (1..=40)
        .map(|line| {
            let most = if line == lowered { 0 } else { line };
            format!("src/f{line:02}.rs {most}\n")
        })
        .collect();
    lines.concat()
}

/// What the second term says of `pages` set aside, `read` of them
/// read by a case.
fn aside(pages: &str, read: usize) -> String {
    format!(
        " {pages} aside, which no nearness fails, {read} of them read by a case, so `cargo \
         test --test written --test mission_written --test sources`, `bash \
         scripts/protocol-pages-test.sh scripts/protocol-pages.sh .` from mycelium/ in the \
         crate's shell and rumdl are run again on the merge's tree and nothing else for \
         them,"
    )
}

/// The second term whole where it passed over the code alone, after
/// `aside`.
fn passed(aside: &str) -> String {
    format!(
        "; (2) passed: in the 1 file both moved since,{aside} no line main changed lies 10 \
         lines or fewer from one the head changed, in the merged file; (3) passed: "
    )
}

/// What a head that changes line 30 of each of `pages` and of the
/// code is told where main changed line 26 of each page since, in
/// the paragraph the head changed, and line `mains` of the code.
fn pages_told(name: &str, pages: &[&str], mains: usize) -> String {
    let repo = scratch(name);
    let lay = |moved: usize, coded: usize| {
        let (text, code) = (page(moved), code(coded));
        let mut files: Vec<(&str, &str)> = pages.iter().map(|&file| (file, &*text)).collect();
        files.push((BOTH, &code));
        laid(&repo, &files)
    };
    let base = lay(0, 0);
    let head = lay(30, 30);
    git_in(&repo, &["checkout", "-q", &base]);
    let main = lay(26, mains);
    let moves: Vec<&str> = pages.iter().copied().chain([BOTH]).collect();
    let said = told(&repo, &head, &main, None, &moves);
    fs::remove_dir_all(&repo).unwrap();
    said
}

#[test]
fn a_line_main_changed_in_the_sentence_the_head_changed_in_a_page_fails_no_term() {
    // The head rewords one line of a sentence and main another, four
    // above: what reads the page is run again, and no term fails.
    let said = pages_told("past-page-sentence", &[PAGE], 5);
    assert!(
        said.contains(&passed(&aside("1 page", 1))),
        "a head whose line of a page main changed a line four above, in one sentence, \
         wasn't told the second term set the page aside, with what reads it: {said}"
    );
}

#[test]
fn a_line_of_code_main_changed_near_the_heads_fails_the_term_whatever_page_moved() {
    let failed = pages_told("past-page-code", &[PAGE], 23);
    assert!(
        failed.contains(
            "; (2) FAILED: in mycelium/src/a.rs main's line 23 and the head's line 30 lie \
             7 lines apart; "
        ),
        "a head whose code main changed seven lines above its own, a page moved near \
         besides, wasn't failed by the second term for the code alone: {failed}"
    );
}

#[test]
fn a_page_no_case_reads_is_set_aside_and_asks_no_run() {
    let said = pages_told("past-page-unread", &[UNREAD], 5);
    assert!(
        said.contains(&passed(
            " 1 page aside, which no nearness fails and no case reads, asking no run,"
        )),
        "a head whose line of a folder's note main changed a line four above wasn't told \
         the second term set the page aside, asking no run: {said}"
    );
}

#[test]
fn the_pages_a_case_reads_are_counted_among_those_set_aside() {
    let said = pages_told("past-page-three", &[PAGE, CALLS, UNREAD], 5);
    assert!(
        said.contains(&passed(&aside("3 pages", 2))),
        "a head that moves two pages a case reads and one none does, main having changed \
         each near, wasn't told three set aside and two of them read: {said}"
    );
}

#[test]
fn the_lines_that_stood_between_two_changes_are_none_either_laid() {
    let above = change(26, &["x"], &["a", "b"]);
    let below = change(30, &[], &["c"]);
    let out = change(26, &["x"], &[]);
    for (one, other, wanted, why) in [
        (&above, &below, 28..30, "two that each lay lines"),
        (
            &below,
            &above,
            28..30,
            "the same two, the lower named first",
        ),
        (
            &out,
            &below,
            27..30,
            "one that lays none, above one that does",
        ),
        (&below, &out, 27..30, "the same two, the lower named first"),
        (
            &above,
            &change(30, &["x"], &[]),
            28..31,
            "one that lays none, below",
        ),
        (
            &above,
            &change(28, &[], &["c"]),
            28..28,
            "two with no line between",
        ),
    ] {
        assert_eq!(
            super::stood(one, other),
            wanted,
            "the lines that stood between {why} were read wrongly"
        );
    }
    let page = ["a", "", "c", " ", "e"];
    for (first, last, wanted) in [(1, 3, true), (2, 3, false), (3, 5, true), (4, 5, false)] {
        assert_eq!(
            super::parted(
                &page,
                &change(first, &[], &["x"]),
                &change(last, &[], &["y"])
            ),
            wanted,
            "a page whose lines 2 and 4 are blank was read wrongly for changes that lay \
             lines {first} and {last}"
        );
    }
}

#[test]
fn the_list_is_passed_whole_and_a_page_set_aside_where_both_moved() {
    let repo = scratch("past-page-list");
    let stood = [(PAGE, page(0)), (LIST, list(0)), (BOTH, code(0))];
    let stood = stood.each_ref().map(|(file, text)| (*file, text.as_str()));
    let base = laid(&repo, &stood);
    let moved = [(PAGE, page(30)), (LIST, list(30)), (BOTH, code(30))];
    let moved = moved.each_ref().map(|(file, text)| (*file, text.as_str()));
    let head = laid(&repo, &moved);
    git_in(&repo, &["checkout", "-q", &base]);
    let mains = [(PAGE, page(23)), (LIST, list(23)), (BOTH, code(5))];
    let mains = mains.each_ref().map(|(file, text)| (*file, text.as_str()));
    let main = laid(&repo, &mains);
    let said = told(&repo, &head, &main, None, &[PAGE, LIST, BOTH]);
    fs::remove_dir_all(&repo).unwrap();
    let pages = aside("1 page", 1);
    assert!(
        said.contains(&passed(&format!(
            " the old-words list aside, which the first term holds,{pages}"
        ))),
        "a head whose line of a page and whose line of the list main each changed seven \
         lines above wasn't told the second term passed, the list and the page aside: \
         {said}"
    );
}

#[test]
fn a_name_the_head_takes_out_is_looked_for_in_no_line_main_added_to_a_page() {
    // A method named as a word of prose is: the page's line is no
    // line of Rust, and names it for nothing.
    let stood = [(30, "fn by() {}"), (31, "say(\"old words\");")];
    let moved = [(30, "fn other() {}"), (31, "say(\"new words\");")];
    let cut = cut("past-names-page", &stood, &moved);
    let far = text(&[stood[0], stood[1], (5, "// far")]);
    let [named, string] = ["said by its sender\n", "it says \"old words\" here\n"].map(|line| {
        let main = main_on(&cut, &cut.base, &[(BOTH, &far), (PAGE, line)]);
        told(&cut.repo, &cut.head, &main, None, &[BOTH])
    });
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        named.contains(
            "; (3) passed: none of the 1 name and 1 quoted string the head takes out under \
             mycelium/ is in one of the 2 lines main added there since, no name being \
             looked for in the 1 line of a page among them; (4) "
        ),
        "a name the head takes out, which a line main added to a page holds as a word of \
         prose, wasn't passed by the third term with the page's line told: {named}"
    );
    assert!(
        string.contains(
            "; (3) FAILED: the string \"old words\", taken out of mycelium/src/a.rs, is in \
             1 line main added, the first mycelium/RETRIES.md line 1; (4) "
        ),
        "a string the head rewords, which a line main added to a page holds, didn't fail \
         the third term: {string}"
    );
}

#[test]
fn a_name_rust_under_the_folder_defines_still_is_none_the_head_takes_out() {
    // Two things of one name: the head takes out one, and the line
    // main added may name the other.
    let repo = scratch("past-names-still");
    let stood = text(&[(30, "fn gone() {}")]);
    let base = laid(&repo, &[(BOTH, &stood), (OTHER, "    pub fn gone() {}\n")]);
    let head = laid(&repo, &[(BOTH, &text(&[(30, "fn stays() {}")]))]);
    git_in(&repo, &["checkout", "-q", &base]);
    let names = text(&[(30, "fn gone() {}"), (5, "// calls gone")]);
    let main = laid(&repo, &[(BOTH, &names)]);
    let said = told(&repo, &head, &main, None, &[BOTH]);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.contains(
            "; (3) passed: none of the 0 names and 0 quoted strings the head takes out \
             under mycelium/ is in one of the 1 line main added there since, 1 name aside \
             that Rust under mycelium/ defines still at the head; (4) "
        ),
        "a name the head takes out of one file, which another file of Rust under the \
         folder defines still, was counted as one the head takes out: {said}"
    );
}

#[test]
fn a_name_the_head_takes_out_of_a_file_outside_the_folder_is_no_name_of_the_folders() {
    let repo = scratch("past-names-taken-outside");
    let base = laid(&repo, &[(BOTH, &code(0)), (OUTSIDE, "fn gone() {}\n")]);
    let head = laid(&repo, &[(BOTH, &code(30)), (OUTSIDE, "fn stays() {}\n")]);
    git_in(&repo, &["checkout", "-q", &base]);
    let names = code(0).replace("// line 5\n", "// line 5 calls gone\n");
    let main = laid(&repo, &[(BOTH, &names)]);
    let said = told(&repo, &head, &main, None, &[BOTH]);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.contains(
            "; (3) passed: none of the 0 names and 0 quoted strings the head takes out \
             under mycelium/ is in one of the 1 line main added there since"
        ),
        "a name the head takes out of a file outside the folder, which main names in a \
         line it added inside, was counted as one the head takes out of the folder: {said}"
    );
}

#[test]
fn a_name_the_head_takes_out_is_looked_for_only_in_lines_main_added_under_the_folder() {
    let stood = [(30, "fn gone() {}")];
    let cut = cut("past-names-outside", &stood, &[(30, "fn stays() {}")]);
    let far = text(&[stood[0], (5, "// far")]);
    let main = main_on(
        &cut,
        &cut.base,
        &[(BOTH, &far), (OUTSIDE, "gone();\ngone();\n")],
    );
    let said = told(&cut.repo, &cut.head, &main, None, &[BOTH]);
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        said.contains(
            "; (3) passed: none of the 1 name and 0 quoted strings the head takes out \
             under mycelium/ is in one of the 1 line main added there since"
        ),
        "a name the head takes out of the folder, which main names in two lines of a \
         file outside it and none inside, wasn't passed by the third term over the one \
         line main added in the folder: {said}"
    );
}
