//! A run main has moved past, of a head that moves one of the
//! folder's pages: rows of a table and lines a blank line neither
//! laid parts fail no run by their nearness, lines of one sentence
//! do, and no name the head takes out is looked for outside the
//! folder.

use std::fs;

use super::super::tests::laid;
use super::lines::Change;
use super::list_tests::{code, told};
use super::tests::{BOTH, cut, main_on, text};
use crate::tests::{git_in, scratch};

/// A page of the folder's, from the repository's root.
const PAGE: &str = "mycelium/RETRIES.md";

/// The list, from the repository's root.
const LIST: &str = "mycelium/tests/old-words.txt";

/// A file of Rust outside the folder.
const OUTSIDE: &str = "modules/other/src/b.rs";

/// How a row of a table opens.
const ROW: &str = "| ";

/// How a line of a sentence opens.
const PROSE: &str = "";

/// What the second term says where it passed over `pairs` of the
/// page, the nearest main's line `mains` and the head's `heads`.
fn passed_over(pairs: &str, mains: usize, heads: &str) -> String {
    format!(
        "in the merged file, passing over {pairs} in 1 page (the nearest in \
         mycelium/RETRIES.md main's line {mains} and the head's {heads}): rows of a table, \
         or lines a blank line parts from the head's; (3) passed: "
    )
}

/// The second term whole where it passed, the page and the code
/// both moved, over what [`passed_over`] says.
fn passed(pairs: &str, mains: usize, heads: &str) -> String {
    format!(
        "; (2) passed: in the 2 files both moved since, no line main changed lies 10 lines \
         or fewer from one the head changed, {}",
        passed_over(pairs, mains, heads)
    )
}

/// The second term where it failed by main's line `mains` and the
/// head's `heads` of the page, `lie` apart.
fn fails(mains: usize, heads: &str, lie: &str) -> String {
    format!(
        "; (2) FAILED: in mycelium/RETRIES.md main's line {mains} and the head's {heads} lie \
         {lie} apart, with no blank line between them and not each a row of a table; "
    )
}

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

/// Forty lines of a page, each opening as `opens`, line `moved` said
/// again and line `blank` left blank.
fn page(opens: &str, moved: usize, blank: usize) -> String {
    let lines: Vec<String> = (1..=40)
        .map(|line| {
            let again = if line == moved { " again" } else { "" };
            if line == blank {
                "\n".to_owned()
            } else {
                format!("{opens}line {line}{again}\n")
            }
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

/// What a head that changes line 30 of a page that stood as `stood`,
/// to `heads`, is told where main changed it to `mains` since.
fn page_told(name: &str, stood: &str, heads: &str, mains: &str) -> String {
    let repo = scratch(name);
    let base = laid(&repo, &[(PAGE, stood), (BOTH, &code(0))]);
    let head = laid(&repo, &[(PAGE, heads), (BOTH, &code(30))]);
    git_in(&repo, &["checkout", "-q", &base]);
    let main = laid(&repo, &[(PAGE, mains), (BOTH, &code(5))]);
    let said = told(&repo, &head, &main, None, &[PAGE, BOTH]);
    fs::remove_dir_all(&repo).unwrap();
    said
}

#[test]
fn a_row_main_changed_seven_from_the_heads_in_a_page_fails_no_term() {
    // Seven rows above the head's own, as two heads that each lay a
    // row of one table lie. In the code, a line far from the head's.
    let said = page_told(
        "past-page",
        &page(ROW, 0, 0),
        &page(ROW, 30, 0),
        &page(ROW, 23, 0),
    );
    // The same nearness in the code still fails the term.
    let repo = scratch("past-page-code");
    let base = laid(&repo, &[(PAGE, &page(ROW, 0, 0)), (BOTH, &code(0))]);
    let head = laid(&repo, &[(PAGE, &page(ROW, 30, 0)), (BOTH, &code(30))]);
    git_in(&repo, &["checkout", "-q", &base]);
    let near = laid(&repo, &[(PAGE, &page(ROW, 5, 0)), (BOTH, &code(23))]);
    let failed = told(&repo, &head, &near, None, &[PAGE, BOTH]);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.contains(&passed("1 pair", 23, "line 30")),
        "a head whose row of a page main changed a row seven above, its code moved far \
         from main's, wasn't told the second term passed over the two rows: {said}"
    );
    assert!(
        failed.contains(
            "; (2) FAILED: in mycelium/src/a.rs main's line 23 and the head's line 30 lie \
             7 lines apart; "
        ),
        "a head whose code main changed seven lines above its own, the page moved far \
         from main's, wasn't failed by the second term: {failed}"
    );
}

#[test]
fn a_line_main_changed_in_the_sentence_the_head_changed_in_a_page_fails_the_second_term() {
    // A sentence a program pins is read with each line it wraps
    // over: the head rewords one line of it and main another.
    let said = page_told(
        "past-page-sentence",
        &page(PROSE, 0, 0),
        &page(PROSE, 30, 0),
        &page(PROSE, 26, 0),
    );
    assert!(
        said.contains(
            "; (2) FAILED: in mycelium/RETRIES.md main's line 26 and the head's line 30 \
             lie 4 lines apart, with no blank line between them and not each a row of a \
             table; "
        ),
        "a head whose line of a page main changed a line four above, in one sentence, \
         wasn't failed by the second term: {said}"
    );
}

#[test]
fn a_row_and_a_line_that_is_no_row_near_it_in_a_page_fail_the_second_term() {
    let stood = page(ROW, 0, 0);
    let heads = stood.replace("| line 30\n", "line 30 again\n");
    let said = page_told("past-page-mixed", &stood, &heads, &page(ROW, 26, 0));
    assert!(
        said.contains(
            "; (2) FAILED: in mycelium/RETRIES.md main's line 26 and the head's line 30 \
             lie 4 lines apart, with no blank line between them and not each a row of a \
             table; "
        ),
        "a head that lays a line that is no row four below a row main changed, no blank \
         line between, wasn't failed by the second term: {said}"
    );
}

#[test]
fn a_line_a_blank_line_parts_from_the_heads_in_a_page_fails_no_term() {
    let said = page_told(
        "past-page-blank",
        &page(PROSE, 0, 28),
        &page(PROSE, 30, 28),
        &page(PROSE, 26, 28),
    );
    assert!(
        said.contains(&passed("1 pair", 26, "line 30")),
        "a head whose line of a page main changed a line four above, a blank line \
         between the two, wasn't told the second term passed over them: {said}"
    );
}

#[test]
fn a_blank_line_next_to_either_change_or_under_the_heads_parts_the_two() {
    // The line after main's, the line before the head's, and main's
    // change four below the head's with a blank line between.
    for (name, blank, mains) in [
        ("past-page-after", 27, 26),
        ("past-page-before", 29, 26),
        ("past-page-below", 32, 34),
    ] {
        let said = page_told(
            name,
            &page(PROSE, 0, blank),
            &page(PROSE, 30, blank),
            &page(PROSE, mains, blank),
        );
        assert!(
            said.contains(&passed("1 pair", mains, "line 30")),
            "a head whose line 30 of a page main changed line {mains} near, line {blank} \
             blank between the two before either, wasn't told the second term passed \
             over them: {said}"
        );
    }
}

#[test]
fn a_blank_line_one_of_the_two_laid_parts_nothing() {
    // The head rewords line 30 and lays line 28 blank, splitting
    // the paragraph main reworded at line 24; then main lays it,
    // four above the line the head rewords.
    let stood = page(PROSE, 0, 0);
    let split = page(PROSE, 30, 28);
    let heads = page_told("past-page-head-lays", &stood, &split, &page(PROSE, 24, 0));
    assert!(
        heads.contains(&fails(24, "line 28", "4 lines")),
        "a head that lays a blank line four under a line main changed, in one paragraph, \
         wasn't failed by the second term for that blank line: {heads}"
    );
    let mains = page_told(
        "past-page-main-lays",
        &stood,
        &page(PROSE, 32, 0),
        &page(PROSE, 24, 28),
    );
    assert!(
        mains.contains(&fails(28, "line 32", "4 lines")),
        "a head whose line of a page lies four under a blank line main laid, in one \
         paragraph, wasn't failed by the second term for that blank line: {mains}"
    );
}

#[test]
fn each_near_pair_of_a_page_is_judged_and_those_passed_over_counted() {
    // Two rows main changed, each near the head's row.
    let two = page(ROW, 23, 0).replace("| line 26\n", "| line 26 again\n");
    let rows = page_told("past-page-two", &page(ROW, 0, 0), &page(ROW, 30, 0), &two);
    assert!(
        rows.contains(&passed("2 pairs", 26, "line 30")),
        "a head whose row of a page main changed two rows near wasn't told the second \
         term passed over two pairs, the nearest named: {rows}"
    );
    // Two lines main changed: one a blank line parts from the
    // head's, and one in the head's own paragraph.
    let mixed = page(PROSE, 22, 24).replace("line 26\n", "line 26 again\n");
    let said = page_told(
        "past-page-mixed-pairs",
        &page(PROSE, 0, 24),
        &page(PROSE, 30, 24),
        &mixed,
    );
    assert!(
        said.contains(&fails(26, "line 30", "4 lines")),
        "a head whose line of a page main changed a line four above, in its paragraph, \
         and another past a blank line, wasn't failed by the nearer of the two: {said}"
    );
}

#[test]
fn a_change_is_rows_only_where_each_line_it_takes_out_and_lays_is_one() {
    // Main lays a line that is no row, four above the head's row.
    let stood = page(ROW, 0, 0);
    let mains = stood.replace("| line 26\n", "line 26 again\n");
    let laid = page_told("past-page-main-prose", &stood, &page(ROW, 30, 0), &mains);
    assert!(
        laid.contains(&fails(26, "line 30", "4 lines")),
        "a head whose row of a page lies four under a line main laid that is no row, no \
         blank line between, wasn't failed by the second term: {laid}"
    );
    // The head lays a row where a line that was none stood.
    let prose = stood.replace("| line 30\n", "line 30\n");
    let mains = prose.replace("| line 26\n", "| line 26 again\n");
    let taken = page_told("past-page-head-takes", &prose, &page(ROW, 30, 0), &mains);
    assert!(
        taken.contains(&fails(26, "line 30", "4 lines")),
        "a head that lays a row in place of a line that was none, four under a row main \
         changed, wasn't failed by the second term for the line it took out: {taken}"
    );
}

#[test]
fn a_change_that_lays_no_line_is_parted_by_a_blank_line_that_stood_beside_it() {
    // The head takes out line 29, under a blank line 28.
    let stood = page(PROSE, 0, 28);
    let parted = page_told(
        "past-page-out-parted",
        &stood,
        &stood.replace("line 29\n", ""),
        &page(PROSE, 24, 28),
    );
    assert!(
        parted.contains(&passed("1 pair", 24, "lines 28 to 29")),
        "a head that takes a line out under a blank line, main's change four above that \
         blank line, wasn't told the second term passed over the two: {parted}"
    );
    // The head takes out line 28 of main's own paragraph.
    let stood = page(PROSE, 0, 0);
    let held = page_told(
        "past-page-out-held",
        &stood,
        &stood.replace("line 28\n", ""),
        &page(PROSE, 23, 0),
    );
    assert!(
        held.contains(&fails(23, "lines 27 to 28", "4 lines")),
        "a head that takes a line out of the paragraph main changed five lines above \
         wasn't failed by the second term: {held}"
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
fn the_list_is_passed_whole_and_a_pages_rows_by_their_own_where_both_moved() {
    let repo = scratch("past-page-list");
    let stood = [(PAGE, page(ROW, 0, 0)), (LIST, list(0)), (BOTH, code(0))];
    let stood = stood.each_ref().map(|(file, text)| (*file, text.as_str()));
    let base = laid(&repo, &stood);
    let moved = [(PAGE, page(ROW, 30, 0)), (LIST, list(30)), (BOTH, code(30))];
    let moved = moved.each_ref().map(|(file, text)| (*file, text.as_str()));
    let head = laid(&repo, &moved);
    git_in(&repo, &["checkout", "-q", &base]);
    let mains = [(PAGE, page(ROW, 23, 0)), (LIST, list(23)), (BOTH, code(5))];
    let mains = mains.each_ref().map(|(file, text)| (*file, text.as_str()));
    let main = laid(&repo, &mains);
    let said = told(&repo, &head, &main, None, &[PAGE, LIST, BOTH]);
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        said.contains(&format!(
            "; (2) passed: in the 2 files both moved since, the old-words list aside, \
             which the first term holds, no line main changed lies 10 lines or fewer from \
             one the head changed, {}",
            passed_over("1 pair", 23, "line 30")
        )),
        "a head whose row of a page and whose line of the list main each changed seven \
         lines above wasn't told the second term passed, the list aside and the rows \
         passed over: {said}"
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
