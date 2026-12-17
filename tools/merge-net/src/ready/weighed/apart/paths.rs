//! The cases of the paths a yes stands by past a move of main: the
//! names alone, a path main renamed, what stops a head of the
//! harness's that main's move met nothing of, and the word such a
//! head's yes is kept under.

use std::fs;

use serde_json::json;

use super::super::tests::put;
use super::tests::{heard, moved, told};
use super::*;
use crate::tests::{commit, git_in, scratch};

#[test]
fn a_head_may_stand_by_its_names_where_main_moved_none_of_them_nor_what_it_is_built_from() {
    let names =
        |files: &[&str]| -> Vec<String> { files.iter().map(|file| (*file).to_owned()).collect() };
    let stands = |head: &[&str], main: &[&str]| may_stand(&names(head), &names(main));
    assert_eq!(
        [
            stands(&["a", "docs/b"], &["mycelium/c", "harness/d"]),
            // The crate's folder and its module's, beside the head's.
            stands(
                &["a", "mycelium/b"],
                &["mycelium/c", "modules/mycelium/d.nix"]
            ),
            // What met a head of the harness's is asked past names.
            stands(&["harness/a"], &["harness/scripts/merge-gate.sh"]),
            // A lock of another crate's, and one under no crate's head.
            stands(
                &["mycelium/b"],
                &["modules/mycelium/x/Cargo.lock", "tools/a/Cargo.lock"]
            ),
            stands(&["docs/b"], &["mycelium/Cargo.lock", "Cargo.lock"]),
            // A folder named alike is no file under this program's.
            stands(
                &["mycelium-site/a", "tools/merge-net/b"],
                &["tools/merge-nets/c"]
            ),
        ],
        [true; 6],
        "a head under a main that moved none of its paths, nothing every check is \
         built from, no lock its crate is built from and no file of this program's \
         isn't read as one that may stand by its names"
    );
    assert_eq!(
        [
            stands(&["a", "mycelium/b"], &["c", "mycelium/b"]),
            stands(&["mycelium/b"], &["mycelium/Cargo.lock"]),
            stands(&["mycelium/b"], &["mycelium/spec/Cargo.lock"]),
            stands(&["mycelium/b"], &["Cargo.lock"]),
            stands(&["a"], &["flake.nix"]),
            stands(&["a"], &["c", "flake.lock"]),
            stands(&["a"], &["c", "nixos-modules.nix"]),
            stands(&["a"], &["c", "tools/merge-net/src/main.rs"]),
            stands(&[], &["b"]),
        ],
        [false; 9],
        "a head main moved a path of, a crate's head main moved a lock of its crate \
         under, a head under a main that moved the flake's file, its lock, a list of \
         modules it reads or this \
         program, or a head of no file, is read as one that may stand by its names"
    );
}

// Ready's gate for the crate reads its scripts from main for every
// head of the crate's, so a yes left standing past a move of one
// would land a head judged by a script main has since replaced.
#[test]
fn a_crates_head_is_weighed_again_where_main_moved_what_its_gate_is_made_of() {
    let past = |head: &str, main: &str| may_stand(&[head.to_owned()], &[main.to_owned()]);
    let stands = |main: &str| past("mycelium/src/b.rs", main);
    assert_eq!(
        [
            stands("mycelium/scripts/merge-gate.sh"),
            stands("mycelium/nix/counts.sh"),
            stands("mycelium/nix/checks/a.nix"),
            stands("mycelium/Cargo.toml"),
        ],
        [false; 4],
        "a crate's head under a main that moved a script of its gate, a file of its \
         Nix or the crate's Cargo.toml is read as one that may stand by its names"
    );
    assert_eq!(
        [
            // The pages' two scripts, which the gate neither runs nor
            // reads, a folder named alike and another's Cargo.toml.
            stands("mycelium/scripts/protocol-pages.sh"),
            stands("mycelium/scripts/protocol-pages-test.sh"),
            stands("mycelium/scripts-kept/a.sh"),
            stands("mycelium/spec/Cargo.toml"),
            // Under a head that moves nothing of the crate's.
            past("docs/b.md", "mycelium/nix/counts.sh"),
            past("docs/b.md", "mycelium/Cargo.toml"),
        ],
        [true; 6],
        "a crate's head under a main that moved a script the gate isn't made of, or a \
         head of no file of the crate's under one that moved its gate, isn't read as \
         one that may stand by its names"
    );
}

// Git follows the rename and merges the two with no conflict, so
// only the names tell that main moved the file the head moves.
#[test]
fn a_path_main_renamed_under_a_head_that_moves_it_has_the_head_weighed_again() {
    let repo = scratch("apart-renamed");
    let lines = "1\n2\n3\n4\n5\n6\n7\n8\n";
    put(&repo, "page.md", lines);
    git_in(&repo, &["branch", "topic"]);
    let at = put(&repo, "c", "main's\n");
    git_in(&repo, &["mv", "page.md", "elsewhere.md"]);
    let is = commit(&repo, "main renames the page");
    git_in(&repo, &["checkout", "-q", "topic"]);
    let head = put(&repo, "page.md", &format!("{lines}the head's\n"));
    let merges = crate::earlier::merged_tree(&repo, &is, &head).is_some();
    let got = heard(&Past::of_in(&repo, &head), &at, &is);
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        (merges, got),
        (true, (None, vec![])),
        "the case's two don't merge, or a yes stood past a main that renamed the \
         file the head moves"
    );
}

// Each stops a head of the harness's by itself, and main's move met
// nothing of its gate: a lock its crate is built from, the flake's
// lock, this program, a file both moved, and two git can't merge.
#[test]
fn a_harness_head_main_met_nothing_of_is_weighed_again_where_something_else_stops_it() {
    for (name, on_main, on_head) in [
        (
            "apart-stop-lock",
            &["mycelium/Cargo.lock"][..],
            &["harness/b.ts", "mycelium/src/b.rs"][..],
        ),
        (
            "apart-stop-flake",
            &["flake.lock"][..],
            &["harness/b.ts"][..],
        ),
        (
            "apart-stop-program",
            &["tools/merge-net/must-run.txt"][..],
            &["harness/b.ts"][..],
        ),
        (
            "apart-stop-both",
            &["both"][..],
            &["harness/b.ts", "both"][..],
        ),
        ("apart-stop-clash", &["a"][..], &["a/b", "harness/b.ts"][..]),
    ] {
        assert_eq!(
            told(name, on_main, on_head),
            (None, vec![]),
            "a harness head's yes stood where {name} stops it, or a move that met \
             nothing of its gate was told as one that did"
        );
    }
}

#[test]
fn a_harness_head_whose_weighing_leant_is_weighed_again_and_told_what_went_unjudged() {
    let (repo, at, is, head) = moved("apart-stop-leant", &[], &["docs/b.md"], &["harness/b.ts"]);
    leant("the counts");
    let got = heard(&Past::of_in(&repo, &head), &at, &is);
    begun(false);
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        got,
        (
            None,
            vec![
                "origin's main moved from AT to IS while this was weighed, and in that \
                 weighing the gate for the counts judged nothing; so the head is weighed \
                 again at IS, that gate with it"
                    .to_owned()
            ]
        ),
        "a harness head's yes stood though a gate of its weighing judged nothing, or \
         the head wasn't told what went unjudged"
    );
}

/// A case of [`moved`]'s: the repository, the main weighed, the
/// main that is and the head.
type Case = (PathBuf, String, String, String);

/// Whether the head of `case` is said to stand past its main's
/// move, what an ask that came to `answer` then answers, and the
/// line it keeps.
fn kept(case: &Case, answer: ExitCode) -> (bool, ExitCode, Option<serde_json::Value>) {
    let (repo, at, is, head) = case;
    let state = repo.join(format!("state-{answer:?}"));
    let past = Past::of_in(repo, head);
    let said = past.said(at, is, &|_| {}).is_some();
    let answer = past.kept_in(&state, answer);
    let line = fs::read_to_string(state.join("through.jsonl")).unwrap_or_default();
    (said, answer, serde_json::from_str(&line).ok())
}

// Council 000300, F15, F18 and F24: a red main is traced to it.
#[test]
fn a_yes_that_stood_past_a_move_is_kept_as_a_line_and_a_no_is_not() {
    let case = moved("apart-kept", &[], &["docs/b.md", "e"], &["c"]);
    let (yes, no) = (
        kept(&case, ExitCode::SUCCESS),
        kept(&case, ExitCode::FAILURE),
    );
    let (repo, at, is, head) = case;
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        no,
        (true, ExitCode::FAILURE, None),
        "a no said after main's move left the head alone was kept as a yes that stood"
    );
    let line = yes.2.unwrap_or_default();
    assert_eq!(
        (
            yes.0,
            yes.1,
            &line["head"],
            &line["main"],
            &line["weighed_at"]
        ),
        (
            true,
            ExitCode::SUCCESS,
            &json!(head),
            &json!(is),
            &json!(at)
        ),
        "a yes that stood past a move isn't kept with its head and both mains: {line}"
    );
    assert_eq!(
        (&line["on"], &line["moved"]),
        (&json!("yes"), &json!("docs/b.md, e")),
        "the line doesn't say it was a yes that stood, or what main moved: {line}"
    );
}

// The suite's red on main after a merge is laid beside these lines.
#[test]
fn a_harness_heads_yes_that_stood_is_kept_under_a_word_of_its_own_and_a_no_is_not() {
    let case = moved(
        "apart-kept-gated",
        &[],
        &["harness/c.ts"],
        &["harness/b.ts"],
    );
    let (yes, no) = (
        kept(&case, ExitCode::SUCCESS),
        kept(&case, ExitCode::FAILURE),
    );
    let _ = fs::remove_dir_all(&case.0);
    let line = yes.2.unwrap_or_default();
    assert_eq!(
        (yes.0, &line["on"], &line["moved"], no),
        (
            true,
            &json!("yes-harness"),
            &json!("harness/c.ts"),
            (true, ExitCode::FAILURE, None)
        ),
        "a harness head's yes that stood past a move isn't kept under its own word \
         with what main moved, or a no said after it was kept as one: {line}"
    );
}
