//! The cases of what a head is told, and what is kept, where a move
//! of main stops its yes by something other than the harness's
//! gate: a path, a merge git can't make, a gate that judged nothing.

use std::fs;

use serde_json::json;

use super::paths::kept;
use super::tests::{heard, moved, stopped_as, told};
use super::*;

/// What a head is told stopped its yes where main moved a file one
/// of its own is built from.
const BUILT: &str = "which a file the head moves is built from";

// Council 000050, F22: until 17 December each of these said only
// that main moved, so which of main's files had every head in
// flight weighed again could be counted by nobody.
#[test]
fn a_main_that_moved_what_may_meet_the_head_has_it_weighed_again_and_told_which_path() {
    for (name, on_main, on_head, why) in [
        // The two merge with no conflict, as the base's lines lie.
        (
            "apart-same",
            &["both"][..],
            &["both", "c"][..],
            "moved both, which the head moves too".to_owned(),
        ),
        // A folder of the head's where main laid a file: no name is
        // both's, and git merges the two only with a conflict.
        ("apart-clash", &["a"][..], &["a/b"][..], CLASH.to_owned()),
        (
            "apart-none",
            &["docs/b.md"][..],
            &[][..],
            "the head moves no file a yes could stand by".to_owned(),
        ),
        // What the crate is built from, and what every check is.
        (
            "apart-lock",
            &["mycelium/Cargo.lock"][..],
            &["mycelium/src/b.rs", "c"][..],
            format!("moved mycelium/Cargo.lock, {BUILT}"),
        ),
        (
            "apart-top-lock",
            &["Cargo.lock"][..],
            &["mycelium/src/b.rs"][..],
            format!("moved Cargo.lock, {BUILT}"),
        ),
        (
            "apart-manifest",
            &["mycelium/Cargo.toml"][..],
            &["mycelium/src/b.rs"][..],
            format!("moved mycelium/Cargo.toml, {BUILT}"),
        ),
        // Council 000050, F1, F14 and F23: any crate's, not one's.
        (
            "apart-any-lock",
            &["modules/net/Cargo.lock"][..],
            &["modules/net/src/x.rs"][..],
            format!("moved modules/net/Cargo.lock, {BUILT}"),
        ),
        // A lock under the crate's folder that is no file's above.
        (
            "apart-crate-lock",
            &["mycelium/spec/Cargo.lock"][..],
            &["mycelium/src/b.rs"][..],
            "moved mycelium/spec/Cargo.lock, a lock the crate under mycelium/ is built from"
                .to_owned(),
        ),
        // The other way: the head moves what main's file is built from.
        (
            "apart-built",
            &["modules/net/src/y.rs"][..],
            &["modules/net/Cargo.lock"][..],
            "moved a file built from modules/net/Cargo.lock, which the head moves".to_owned(),
        ),
        (
            "apart-gate",
            &["mycelium/nix/counts.sh"][..],
            &["mycelium/src/b.rs"][..],
            "moved mycelium/nix/counts.sh, which the crate's gate is made of".to_owned(),
        ),
        (
            "apart-flake",
            &["flake.nix"][..],
            &["docs/b.md"][..],
            "moved flake.nix, which every check is read from".to_owned(),
        ),
        (
            "apart-flake-lock",
            &["flake.lock"][..],
            &["docs/b.md"][..],
            "moved flake.lock, which every check is read from".to_owned(),
        ),
        (
            "apart-list",
            &["home-modules.nix"][..],
            &["docs/b.md"][..],
            "moved home-modules.nix, a list of modules the flake reads".to_owned(),
        ),
        (
            "apart-lib",
            &["lib-outputs.nix"][..],
            &["docs/b.md"][..],
            "moved lib-outputs.nix, the `lib` outputs the flake reads".to_owned(),
        ),
        // F4, F8, F16 and F23: the ask goes to main's program.
        (
            "apart-program",
            &["tools/merge-net/must-run.txt"][..],
            &["docs/b.md"][..],
            "moved tools/merge-net/must-run.txt, a file of merge-net's own".to_owned(),
        ),
    ] {
        assert_eq!(
            told(name, on_main, on_head),
            (None, stopped_as(&why)),
            "a yes was left standing where {name} stops it, or the head wasn't told \
             which of main's files stopped it"
        );
    }
}

// Each stops a head of the harness's by itself, and main's move met
// nothing of its gate: a lock its crate is built from, the flake's
// lock, this program, a file both moved, and two git can't merge.
#[test]
fn a_harness_head_main_met_nothing_of_is_weighed_again_and_told_what_else_stops_it() {
    for (name, on_main, on_head, why) in [
        (
            "apart-stop-lock",
            &["mycelium/Cargo.lock"][..],
            &["harness/b.ts", "mycelium/src/b.rs"][..],
            format!("moved mycelium/Cargo.lock, {BUILT}"),
        ),
        (
            "apart-stop-flake",
            &["flake.lock"][..],
            &["harness/b.ts"][..],
            "moved flake.lock, which every check is read from".to_owned(),
        ),
        (
            "apart-stop-program",
            &["tools/merge-net/must-run.txt"][..],
            &["harness/b.ts"][..],
            "moved tools/merge-net/must-run.txt, a file of merge-net's own".to_owned(),
        ),
        (
            "apart-stop-both",
            &["both"][..],
            &["harness/b.ts", "both"][..],
            "moved both, which the head moves too".to_owned(),
        ),
        (
            "apart-stop-clash",
            &["a"][..],
            &["a/b", "harness/b.ts"][..],
            CLASH.to_owned(),
        ),
    ] {
        assert_eq!(
            told(name, on_main, on_head),
            (None, stopped_as(&why)),
            "a harness head's yes stood where {name} stops it, a move that met nothing \
             of its gate was told as one that did, or the head wasn't told what \
             stopped it"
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

// Council 000050, F5 and F24: a stop said to be countable is kept
// where it can be counted, whatever the ask then answers, as a move
// that met the harness's gate is. Council 000064, F1 and F11: with
// what stopped the yes, which here is the fourth file main moved
// and so none of those the line names.
#[test]
fn a_move_that_stopped_a_yes_is_kept_under_a_word_for_how_whatever_the_answer() {
    let on_main = ["b", "d", "e", "flake.nix"];
    let case = moved("apart-kept-stop", &[], &on_main, &["c"]);
    let stopped = kept(&case, ExitCode::FAILURE);
    leant("the counts");
    let leaning = kept(&case, ExitCode::SUCCESS);
    begun(false);
    let (repo, at, is, head) = case;
    let _ = fs::remove_dir_all(&repo);
    let whole = |on: &str| {
        let moved = "b, d, e and 1 more";
        let mut line =
            json!({"head": head, "main": is, "weighed_at": at, "moved": moved, "on": on});
        if on == STOPPED {
            line["why"] = json!("moved flake.nix, which every check is read from");
        }
        line
    };
    let less_its_date = |line: Option<serde_json::Value>| {
        let mut line = line.unwrap_or_default();
        let dated = line.as_object_mut().and_then(|line| line.remove("at"));
        (dated.is_some(), line)
    };
    assert_eq!(
        [
            (stopped.0, stopped.1, less_its_date(stopped.2)),
            (leaning.0, leaning.1, less_its_date(leaning.2)),
        ],
        [
            (false, ExitCode::FAILURE, (true, whole(STOPPED))),
            (false, ExitCode::SUCCESS, (true, whole(UNJUDGED))),
        ],
        "a move of main that stopped a yes, or one under a weighing whose gate judged \
         nothing, isn't kept as a dated line with its head, both mains, what main \
         moved and a word for how, or a stop by a path doesn't bear the path"
    );
}

// The line after this one says the head is weighed again, or, of an
// ask's last weighing, to ask again, so this one says what stopped
// the yes and no more (council 000064, F21).
#[test]
fn a_stopped_head_is_told_what_stopped_its_yes_and_not_that_it_is_weighed_again() {
    let (repo, at, is, head) = moved("apart-stop-last", &[], &["flake.nix"], &["c"]);
    let heard_at = |last: bool| {
        begun(last);
        heard(&Past::of_in(&repo, &head), &at, &is)
    };
    let each = [heard_at(false), heard_at(true)];
    begun(false);
    let _ = fs::remove_dir_all(&repo);
    let told = "origin's main moved from AT to IS while this was weighed and moved flake.nix, \
                which every check is read from";
    assert_eq!(
        each,
        [(); 2].map(|()| (None, vec![told.to_owned()])),
        "a stopped head was told it is weighed again, though the next line says so or \
         tells it to ask again, or wasn't told what stopped its yes"
    );
}
