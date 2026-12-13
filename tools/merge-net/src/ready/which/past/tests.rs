//! The cases of a run main has moved past: each term passed and
//! failed over real merges, what a named main is read as, and the
//! plain reading of a diff, a name and a string.

use std::fs;
use std::path::PathBuf;

use super::super::tests::laid;
use super::*;
use crate::tests::{git_in, scratch};

/// The file of Rust each case's head and main both move.
const BOTH: &str = "mycelium/src/a.rs";

/// A file main alone moves.
const MAINS: &str = "mycelium/src/b.rs";

/// Forty lines of Rust, each of `lines` in place of the line it
/// numbers.
fn text(lines: &[(usize, &str)]) -> String {
    (1..=40)
        .map(|number| {
            let written = lines.iter().find(|(at, _)| *at == number);
            written.map_or_else(
                || format!("// line {number}\n"),
                |(_, line)| format!("{line}\n"),
            )
        })
        .collect()
}

/// A repository, the base a head was cut at and the head.
struct Cut {
    repo: PathBuf,
    base: String,
    head: String,
}

/// A repository named `name` whose base holds [`BOTH`] with `stood`
/// and whose head lays `moved` in it, left at the base for a main to
/// be laid on.
fn cut(name: &str, stood: &[(usize, &str)], moved: &[(usize, &str)]) -> Cut {
    let repo = scratch(name);
    let base = laid(&repo, &[(BOTH, &text(stood)), (MAINS, "// b\n")]);
    let head = laid(&repo, &[(BOTH, &text(&[moved, stood].concat()))]);
    git_in(&repo, &["checkout", "-q", &base]);
    Cut { repo, base, head }
}

/// A main on `from` that lays `files`.
fn main_on(cut: &Cut, from: &str, files: &[(&str, &str)]) -> String {
    git_in(&cut.repo, &["checkout", "-q", from]);
    laid(&cut.repo, files)
}

/// What `cut`'s head is told against `main`, `ran` named as the main
/// its run was made with.
fn told(cut: &Cut, main: &str, ran: Option<&str>) -> Option<String> {
    let named = |word: &str| ran.filter(|_| word == RAN_WITH).map(OsString::from);
    here(&cut.repo, (&cut.head, main), &[BOTH.to_owned()], &named)
}

#[test]
fn a_run_main_moved_past_far_from_the_heads_lines_stands_by_each_term() {
    let stood = [(30, "fn kept() {}")];
    let cut = cut("past-far", &stood, &[(30, "fn kept() { more(); }")]);
    let ran = main_on(
        &cut,
        &cut.base,
        &[(BOTH, &text(&[stood[0], (2, "// two")]))],
    );
    let main = main_on(
        &cut,
        &ran,
        &[(BOTH, &text(&[stood[0], (2, "// two"), (10, "// ten")]))],
    );
    let said = told(&cut, &main, Some(&ran)).unwrap_or_default();
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        said.starts_with(&format!(
            "mycelium's run past: MERGED_RUN_MAIN names {} as the main a merge's tree was \
             run with; main has moved to {} and with it 1 of the 1 file {} moves under \
             mycelium/: (1) passed: git merges the two with no conflict as the tree ",
            short(&ran),
            short(&main),
            short(&cut.head)
        )) && said.contains(
            "; (2) passed: in the 1 file both moved since, no line main changed lies 10 lines \
             or fewer from one the head changed, in the merged file; (3) passed: none of the \
             0 names and 0 quoted strings the head takes out is in one of the 1 line main \
             added since; (4) not run here: `cargo check --all-targets` in mycelium/ on that \
             tree is its writer's to run and to say with its end; so a green run of the \
             library whole made on that merge's tree stands where (4) ends 0, and the head \
             may land on it: the library's tests are laid whole on the landed merge at \
             once, their counts said with the landing, and a red there is its writer's \
             revert inside ten minutes"
        ),
        "a head whose file main moved twenty lines from its own since its run wasn't told \
         the run stands, each term said: {said}"
    );
}

#[test]
fn a_line_of_mains_ten_from_the_heads_fails_the_run_and_one_eleven_from_it_does_not() {
    let cut = cut("past-near", &[], &[(30, "// thirty, said the head")]);
    let [near, far] = [20, 19].map(|line| {
        let main = main_on(&cut, &cut.base, &[(BOTH, &text(&[(line, "// said main")]))]);
        told(&cut, &main, None).unwrap_or_default()
    });
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        near.contains(&format!(
            "MERGED_RUN_MAIN names no main a merge's tree was run with, so this is read \
             since {}, the base of {}",
            short(&cut.base),
            short(&cut.head)
        )) && near.contains(
            "; (2) FAILED: in mycelium/src/a.rs main's line 20 and the head's line 30 lie \
             10 lines apart; (3) passed: "
        ) && near.contains("; so no run made before stands: what the road names is run again"),
        "a line of main's ten lines from the head's didn't fail the second term with the \
         file and both lines: {near}"
    );
    assert!(
        far.contains("(2) passed: ")
            && far.contains("so a green run of the library whole made on that merge's"),
        "a line of main's eleven lines from the head's failed the run: {far}"
    );
}

#[test]
fn only_what_main_moved_since_the_named_run_is_held_to_the_terms() {
    let cut = cut("past-since", &[], &[(30, "// thirty, said the head")]);
    let ran = main_on(&cut, &cut.base, &[(BOTH, &text(&[(25, "// near")]))]);
    let main = main_on(
        &cut,
        &ran,
        &[(BOTH, &text(&[(25, "// near"), (5, "// far")]))],
    );
    let other = main_on(&cut, &main, &[(MAINS, "// b, again\n")]);
    let [named, unnamed, unmoved] = [(&main, Some(&ran)), (&main, None), (&other, Some(&main))]
        .map(|(main, ran)| told(&cut, main, ran.map(String::as_str)).unwrap_or_default());
    let none = told(&cut, &cut.base, None);
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        named.contains("(2) passed: ") && unnamed.contains("(2) FAILED: "),
        "a line main laid near the head's before the run named failed that run, or one \
         read since the base passed: {named} AND {unnamed}"
    );
    assert!(
        unmoved.ends_with(&format!(
            "main has moved to {} and with it none of the 1 file {} moves under mycelium/, \
             so a run made on that merge's tree stands",
            short(&other),
            short(&cut.head)
        )),
        "a run named, past which main moved no file of the head's, wasn't said to stand: \
         {unmoved}"
    );
    assert_eq!(
        none, None,
        "a head no main was named for, on a main that moved none of its files, was told of \
         a run past"
    );
}

#[test]
fn a_name_or_a_string_the_head_takes_out_that_main_lays_a_line_with_fails_the_run() {
    let stood = [(30, "fn gone() {}"), (31, "say(\"old words\");")];
    let moved = [(30, "fn stays() {}"), (31, "say(\"new words\");")];
    let cut = cut("past-names", &stood, &moved);
    let far = text(&[stood[0], stood[1], (5, "// far")]);
    let [named, string, neither] = [
        "gone();\n",
        "assert_eq!(said, \"old words\");\n",
        "begone(); // old words\n",
    ]
    .map(|line| {
        let main = main_on(&cut, &cut.base, &[(BOTH, &far), (MAINS, line)]);
        told(&cut, &main, None).unwrap_or_default()
    });
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        named.contains(
            "; (3) FAILED: the name `gone`, taken out of mycelium/src/a.rs, is in 1 line \
             main added, the first mycelium/src/b.rs line 1; (4) "
        ) && named.contains("(2) passed: ")
            && named.contains("so no run made before stands"),
        "a name the head takes out, which a line main added names, didn't fail the third \
         term with the name, its file and main's line: {named}"
    );
    assert!(
        string.contains(
            "; (3) FAILED: the string \"old words\", taken out of mycelium/src/a.rs, is in \
             1 line main added, the first mycelium/src/b.rs line 1; (4) "
        ),
        "a string the head rewords, which a line main added holds, didn't fail the third \
         term: {string}"
    );
    assert!(
        neither.contains(
            "(3) passed: none of the 1 name and 1 quoted string the head takes out is in \
             one of the 2 lines main added since"
        ),
        "a line of main's that holds the name inside another word and the string's words \
         with no quote marks failed the third term: {neither}"
    );
}

#[test]
fn a_head_git_cant_merge_or_a_main_named_off_mains_line_is_told_no_run_stands() {
    let cut = cut("past-apart", &[], &[(30, "// thirty, said the head")]);
    let clash = main_on(&cut, &cut.base, &[(BOTH, &text(&[(30, "// said main")]))]);
    let fine = main_on(&cut, &cut.base, &[(BOTH, &text(&[(5, "// far")]))]);
    let apart = told(&cut, &clash, None).unwrap_or_default();
    let off = told(&cut, &fine, Some(&cut.head)).unwrap_or_default();
    let under = told(&cut, &fine, Some(&cut.base)).unwrap_or_default();
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        apart.ends_with(
            ": (1) FAILED: git merges the two only with a conflict; (2) and (3) are read \
             only over a merge whose ids stand; so no run made before stands, and the head \
             is remade on main and gated again"
        ),
        "a head git merges with main only with a conflict wasn't failed by the first term: \
         {apart}"
    );
    assert!(
        off.starts_with("mycelium's run past: whether a run made before main moved stands")
            && off.contains("wasn't read here, so that is its writer's to read")
            && off.ends_with(&format!(
                "MERGED_RUN_MAIN names {}, which the main read, {}, doesn't hold",
                short(&cut.head),
                short(&fine)
            )),
        "a main named that isn't on main's line was read as one a tree was run with: {off}"
    );
    assert!(
        under.contains(&format!(
            "MERGED_RUN_MAIN names {}, which the base of {} holds, so this is read since \
             that base, {}; main has moved",
            short(&cut.base),
            short(&cut.head),
            short(&cut.base)
        )) && under.contains("(2) passed: "),
        "a main named at the head's base wasn't read since that base: {under}"
    );
}

#[test]
fn a_diff_is_read_by_the_counts_its_headings_give_and_no_line_of_a_file_as_a_heading() {
    let diff = "diff --git a/x.rs b/x.rs\n--- a/x.rs\n+++ b/x.rs\n@@ -3,2 +3 @@ fn x() {\n\
                --- a/not a heading\n-two\n+++ b/nor this\n\\ No newline at end of file\n\
                @@ -9,0 +9,2 @@\n+@@ -1 +1 @@\n+b\n@@ -20 +20,0 @@\n-gone\n\
                diff --git a/y b/y\n--- a/y\n+++ /dev/null\n@@ -1 +0,0 @@\n-y\n";
    let read = lines::read(diff);
    let shape: Vec<_> = read
        .iter()
        .map(|change| {
            (
                change.file.as_str(),
                change.covers(),
                &change.out,
                &change.laid,
            )
        })
        .collect();
    let lines = |lines: &[&str]| {
        lines
            .iter()
            .map(|&line| line.to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shape,
        [
            (
                "x.rs",
                (3, 3),
                &lines(&["-- a/not a heading", "two"]),
                &lines(&["++ b/nor this"])
            ),
            ("x.rs", (9, 10), &lines(&[]), &lines(&["@@ -1 +1 @@", "b"])),
            ("x.rs", (20, 21), &lines(&["gone"]), &lines(&[])),
            ("y", (0, 1), &lines(&["y"]), &lines(&[])),
        ],
        "a diff's changes weren't read by the counts its headings give: a line of a file \
         that reads as a heading was taken for one, or a file gone was named for nothing"
    );
}

#[test]
fn a_name_is_what_a_line_of_rust_defines_and_is_counted_as_a_whole_word() {
    let asked = [
        ("fn plain() {", Some("plain")),
        ("    pub(crate) async fn shared<T>(of: T) {", Some("shared")),
        (
            "pub(in crate::node) const unsafe fn deep() {}",
            Some("deep"),
        ),
        ("pub const LIMIT: usize = 3;", Some("LIMIT")),
        ("static mut COUNT: u8 = 0;", Some("COUNT")),
        ("pub struct Kept;", Some("Kept")),
        ("enum Kind {", Some("Kind")),
        ("pub trait Reads: Sized {", Some("Reads")),
        ("    type Item = u8;", Some("Item")),
        ("mod tests;", Some("tests")),
        ("macro_rules! said {", Some("said")),
        ("pub extern \"C\" fn far() {}", Some("far")),
        ("const _: () = ();", None),
        ("// fn in a note", None),
        ("let kind = fn_of(type_of);", None),
        ("impl Kept {", None),
        ("use crate::a::b as c;", None),
        ("unsafe { fn_of() }", None),
        ("", None),
    ];
    let read = asked.map(|(line, _)| (line, words::defined(line)));
    assert_eq!(
        read, asked,
        "a line of Rust was read as defining a name it doesn't, or not as one it does"
    );
    let held = [
        ("gone();", true),
        ("a.gone()", true),
        ("begone();", false),
        ("gone_by();", false),
        ("is_gone", false),
        ("gone", true),
    ];
    let counted = held.map(|(line, _)| (line, words::holds(line, "gone")));
    assert_eq!(
        counted, held,
        "a name was counted inside another word, or not where it stands whole"
    );
}

#[test]
fn a_string_is_read_as_written_with_its_marks_and_one_with_no_letter_is_passed_over() {
    let asked: [(&str, &[&str]); 8] = [
        (
            "say(\"old words\", \"more\");",
            &["\"old words\"", "\"more\""],
        ),
        ("join(\", \") + \"\\n\" + \"\"", &[]),
        (
            "\"a \\\"quoted\\\" word\" else",
            &["\"a \\\"quoted\\\" word\""],
        ),
        ("if letter == '\"' { \"then\" }", &["\"then\""]),
        ("if letter == '\\\"' { \"then\" }", &["\"then\""]),
        (
            "const SAID: &str = \"opens here and \\",
            &["\"opens here and"],
        ),
        ("     goes on with no mark", &[]),
        (
            "caf\u{e9} \"\u{e9}t\u{e9}\" \"\\\u{e9}\" \"\\n\\t\"",
            &["\"\u{e9}t\u{e9}\""],
        ),
    ];
    let read = asked.map(|(line, _)| (line, words::strings(line)));
    let wanted = asked.map(|(line, strings)| (line, strings.to_vec()));
    assert_eq!(
        read, wanted,
        "a line's quoted strings weren't read as they are written: one with no letter was \
         kept, a quote mark written as a letter opened one, or one left open was lost"
    );
}
