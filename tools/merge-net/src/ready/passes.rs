//! Whether each VM test `needs` named for a change passed at it, asked by
//! `ready` once `needs` was heard. Until 5 December `ready` held only that
//! `needs` was asked: a head merged with every test it named unrun, and
//! only whoever gated it by hand knew to run them. A lane lands its own
//! change by what `ready` says, so the tests are held here.
//!
//! A pass is a line nix-offload kept for the commit (`passed.rs` there),
//! and one kept for the commit being merged counts. Round 2 of #8124
//! found a pass at an earlier commit of the same change read for a
//! rebased head, whose tests never ran on what merged: such a pass
//! counts only for a test nix builds at the head as the very
//! derivation it is at that commit, the same build
//! (`carried/before.rs`).
//! A test named to run whole is passed by its whole check, built at a
//! clean tree. One named for the subtests that reach the change is
//! passed by that too, or by subtests of it sent with `run-subtests`,
//! which the line names beside the words that picked them: a line with
//! no words is a listing, which ran nothing, and round 1 of #8124 found
//! it read as a pass, as it found one subtest read as a pass of a test
//! named whole. A timing test runs alone on a quiet machine, so a pass
//! made on another machine counts: its lines for the commit, copied into
//! `passed-elsewhere/COMMIT` under the net's state folder, are read
//! beside this machine's own, the gate's own run among them
//! (`ready::record_in`). Neither file is signed, as nix-offload's
//! record isn't where no keeper stands; they keep a lane from forgetting
//! a test, not from lying about one.
//!
//! Main's quarantine list excuses as it does for the net
//! (`quarantine.rs`). A test it lists whole is named and not held: it
//! fails without blocking anything, and the whole check keeps no pass
//! when it does. One it lists by subtests is held as any other is: a
//! test named whole passes by its whole check alone. Until round 2 of
//! #8124 one subtest of such a test, sent with any word, passed it,
//! which was 11 of the 13 VM tests the list named that day; no record
//! says which subtests a run left out, so none stands for the rest.
//! Built alone, the whole check keeps no pass while a listed subtest
//! fails. `changed-checks --build` builds such a test whole and excuses
//! a failure in the listed subtests alone, as the net judges one, and
//! nix-offload keeps the test's pass with that run's: the way through
//! a listed subtest that fails every time, which running the check
//! alone again never ends. That run builds every VM test the change
//! moved and keeps a pass only when all of it passes, and one
//! nix-offload replayed onto a main a lent builder keeps is kept under
//! the replay's commit, which isn't the commit merged (round 2 of
//! #8135) and counts as an earlier commit of the change does; a
//! machine no builder is lent to replays none.

use std::fmt::Write as _;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::gated::{Heard, Named};
use crate::state::{State, short};
use crate::{SYSTEM, quarantine};

/// Each line of `record`, nix-offload's for a commit, kept of the
/// repository's top, where every check is built.
fn lines(record: &str) -> impl Iterator<Item = Value> {
    record
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["dir"].is_null())
}

/// Whether `record` keeps a pass of the whole check `test`.
pub fn passed_whole(record: &str, test: &str) -> bool {
    let check = format!("checks.{SYSTEM}.{test}");
    lines(record).any(|line| line["check"].as_str() == Some(check.as_str()))
}

/// What comes after `opens` in `run` up to `closes`, trimmed.
fn between<'a>(run: &'a str, opens: &str, closes: &str) -> Option<&'a str> {
    let (_, after) = run.split_once(opens)?;
    let (inside, _) = after.split_once(closes)?;
    Some(inside.trim())
}

/// Whether `record` keeps a pass of subtests of `test`: a run-subtests
/// run that names the test as its check and picked by at least one word.
pub fn passed_some(record: &str, test: &str) -> bool {
    lines(record).any(|line| {
        line["subtests"].as_str().is_some_and(|run| {
            between(run, "check = \"", "\"") == Some(test)
                && between(run, "words = [", "]").is_some_and(|words| !words.is_empty())
        })
    })
}

/// What `ready` makes of the tests `needs` named.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Owed {
    /// Those named whole that no record keeps a pass of.
    pub whole: Vec<String>,
    /// Those named for their subtests that no record keeps a pass of.
    pub subtests: Vec<String>,
    /// Those main's quarantine list names whole, which aren't held.
    pub listed: Vec<String>,
}

impl Owed {
    /// Whether nothing named holds the merge.
    pub fn nothing(&self) -> bool {
        self.whole.is_empty() && self.subtests.is_empty()
    }
}

/// Each test `named` that no `records` keep a pass of, sorted by what
/// main's quarantine `list` makes of it.
pub fn owed(named: &Named, records: &[String], list: &Value) -> Owed {
    let excused = quarantine::whole(list);
    let any = |passed: &dyn Fn(&str) -> bool| records.iter().any(|record| passed(record));
    let mut owed = Owed::default();
    for test in &named.whole {
        if any(&|record| passed_whole(record, test)) {
            continue;
        }
        if excused.contains(test) {
            owed.listed.push(test.clone());
        } else {
            owed.whole.push(test.clone());
        }
    }
    for test in &named.subtests {
        if any(&|record| passed_whole(record, test) || passed_some(record, test)) {
            continue;
        }
        if excused.contains(test) {
            owed.listed.push(test.clone());
        } else {
            owed.subtests.push(test.clone());
        }
    }
    owed
}

/// Where a pass at `commit` made on another machine is brought, under the
/// net's state folder at `root`.
pub fn brought(root: &Path, commit: &str) -> PathBuf {
    root.join("passed-elsewhere").join(commit)
}

/// What was brought to `root` of passes at `commit` made elsewhere, or
/// nothing, saying why when a file there doesn't read.
pub fn brought_at(root: &Path, commit: &str) -> String {
    let file = brought(root, commit);
    match fs::read_to_string(&file) {
        Ok(lines) => lines,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => {
            eprintln!(
                "merge-net: {} doesn't read, so no pass brought there counts: {error}",
                file.display()
            );
            String::new()
        }
    }
}

/// What `ready` says of `commit` whose `needs` line keeps no names this
/// program can hold a pass against.
fn unnamed(commit: &str) -> String {
    format!(
        "merge-net needs was asked at {}, but not of this merge-net at a clean tree against \
         origin's main: an older one answered, or the tree held edits, or another base was \
         named, so its line keeps no VM tests a pass can be held against; ask merge-net \
         needs there again, with this one, and merge again",
        short(commit)
    )
}

/// What the tests `commit`'s `needs` `named` came to by `records` and
/// main's quarantine `list`, saying which were excused, or why it can't
/// merge yet, where a pass is owed or `needs` kept no names. A pass
/// brought from another machine goes under `root`.
///
/// One reading of the records gives both the answer and what is said.
/// The refusal was this function's and the three-way answer worked out
/// beside it from a second read, by a line no case drove: the two
/// could differ, and a record that didn't read said so twice.
pub fn held(
    commit: &str,
    named: Option<&Named>,
    records: &[String],
    list: &Value,
    root: &Path,
) -> Result<Tests, String> {
    let Some(named) = named else {
        return Err(unnamed(commit));
    };
    let owed = owed(named, records, list);
    for test in &owed.listed {
        eprintln!(
            "merge-net: no pass is kept for {test}, which main's quarantine list names whole, \
             so it isn't held: run it all the same, since no record says which of its tests \
             failed, and name what did in the landing note"
        );
    }
    if !owed.nothing() {
        return Err(refusal(commit, &owed, root));
    }
    Ok(if owed.listed.is_empty() {
        Tests::Passed
    } else {
        Tests::Excused
    })
}

/// The tests of those `needs` named that still want a pass at the
/// head, given its own records: each but one whose pass at an earlier
/// commit of the same change stands, or why that can't be said yet.
type Before<'a> = &'a dyn Fn(&Named, &[String]) -> Result<Named, String>;

/// What the tests the `heard` needs named came to at `commit`, or why
/// it can't merge yet, by what `kept` gives of its passes and main's
/// quarantine `list`. Needs may have been asked at an earlier commit
/// of the same change, whose names stand; a pass there ran another
/// tree, and counts only for a test `before` takes from those named.
fn held_at(
    commit: &str,
    heard: &Heard,
    (list, root): (&Value, &Path),
    kept: &dyn Fn(&str) -> Vec<String>,
    before: Before,
) -> Result<Tests, String> {
    let records = kept(commit);
    let named = heard.named.as_ref().map(|named| before(named, &records));
    held(commit, named.transpose()?.as_ref(), &records, list, root)
}

/// What the VM tests `needs` named for a head came to there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tests {
    /// Each passed.
    Passed,
    /// None holds the merge, but one main's quarantine list names whole
    /// kept no pass, and was asked for all the same.
    Excused,
    /// A pass is owed, or `needs` named none a pass can be held against.
    Owed,
}

/// What the VM tests the `heard` needs named for `commit`, whose
/// change on `main` is `files`, came to at it, here or brought from
/// another machine, saying why where a pass is owed ([`held`]).
pub fn each_passed(commit: &str, main: &str, files: &[String], heard: &Heard) -> Tests {
    let root = State::from_env().root;
    // Main's list, as `needs` reads it, so a branch can't excuse itself.
    let list = quarantine::at(&crate::git, main).unwrap_or_else(|why| {
        eprintln!("merge-net: main's quarantine list doesn't read, so none is excused: {why}");
        Value::Null
    });
    // The commit's record holds what was brought beside this machine's own.
    let kept = |commit: &str| vec![super::record(commit)];
    let before = |named: &Named, records: &[String]| {
        super::carried::before::left_at((commit, main, files), named, records, &list)
    };
    held_at(commit, heard, (&list, &root), &kept, &before).unwrap_or_else(|said| {
        eprintln!("merge-net: {said}");
        Tests::Owed
    })
}

/// What `ready` says of `commit` while no pass is kept for what is
/// `owed`, with where a pass made elsewhere is brought under `root`.
fn refusal(commit: &str, owed: &Owed, root: &Path) -> String {
    let mut said = format!(
        "no pass at {} is kept here for each VM test merge-net needs named.",
        short(commit)
    );
    // Writing to a String can't fail, so each result is dropped.
    if !owed.whole.is_empty() {
        let _ = write!(
            said,
            " To run whole: {}; run each at a clean tree there with nix-offload there --here \
             . checks.{SYSTEM}.NAME, which keeps its pass. Subtests sent with run-subtests \
             pass none of these. One that main's quarantine list names subtests of keeps \
             no pass that way while those fail: changed-checks --build at the clean tree \
             builds it whole, excuses a failure in those alone and keeps its pass. That \
             run builds every VM test the change moved and keeps a pass only when all of \
             it passes; where nix-offload says it replayed the change, the pass is kept \
             under the replay's commit, which counts as an earlier commit of the change \
             does.",
            owed.whole.join(" ")
        );
    }
    if !owed.subtests.is_empty() {
        let _ = write!(
            said,
            " By the subtests that reach the change: {}; send them with run-subtests --there \
             NAME WORDS, which keeps their pass and with no words runs nothing, or run the \
             test whole. `merge-net needs` says why each is named: it owns a file of the \
             change, or an area names it for files the answer lists.",
            owed.subtests.join(" ")
        );
    }
    if owed.whole.iter().any(|test| test.contains('*')) {
        said.push_str(
            " A name with * is a pattern, which needs gives where no passed gate lists the \
             checks, and no pass is held against one: ask merge-net needs there again now \
             the gate has passed.",
        );
    }
    let _ = write!(
        said,
        " Where another machine ran one, copy the commit's lines from {THEIRS} to {}, and \
         merge again",
        ours(root, commit)
    );
    said
}

/// Where another machine keeps its record of a commit, as a refusal
/// names it: its keeper's where it runs one, else the account's own
/// (`record_of`).
const THEIRS: &str = "that machine's nix-offload record of it (/var/lib/nix-offload-passed/COMMIT \
                      where it runs the keeper, else passed/COMMIT in nix-offload's state \
                      folder)";

/// Where a record brought for `commit` goes, as a refusal names it: a
/// file, in a folder that may need making. Round 1 of #8139: "into
/// PATH, making the folder" read as a folder named for the commit.
fn ours(root: &Path, commit: &str) -> String {
    format!(
        "the file {} here, making its folder passed-elsewhere",
        brought(root, commit).display()
    )
}

/// What `ready` says of `commit` when no gate passed at it, here or
/// brought, nor at an earlier commit of the same change.
pub fn ungated(root: &Path, commit: &str) -> String {
    format!(
        "no changed-checks run that built what it named passed at {}, or at an earlier \
         commit of the same change; run changed-checks there, committed so it's sent, and \
         merge again. Where another machine ran it, copy {THEIRS} to {}, ask merge-net \
         needs here, which reads what that run named, and merge again. A record of an \
         earlier commit of the change goes beside it under that commit's own name, never \
         this head's: its lines name no commit, so under another's name they would read \
         as that one's run",
        short(commit),
        ours(root, commit)
    )
}

/// What `ready` says of `commit`, behind origin's main at `main`, which
/// since moved `shared` of its files unseen by its run at `checked`. A
/// run again at a head behind main would check it against the same old
/// base, so its writer takes main in first: on the head that makes,
/// `ready` starts the run again itself, which builds only what main
/// moved, and a pass of a VM test kept before that head stands at it
/// only where nix builds the test there as it did where it passed
/// (`carried/before.rs`).
/// Nothing else takes it there: until 7 December such a head
/// boarded a merge train as it stood, and each waited on every other
/// aboard. No answer is kept here, since the head that takes main in
/// keeps the one line its change counts (`answers.rs`).
pub fn behind(commit: &str, main: &str, checked: &str, shared: &[String]) -> String {
    format!(
        "the same change passed at {}, but origin's main, {}, has since moved {}, which its \
         run didn't see; take origin/main in at {}, by a merge or a rebase, push, and ask \
         merge-net ready of that head, which runs changed-checks again there for what main \
         moved; a VM test merge-net needs names keeps its pass at an earlier commit of \
         the change only where nix builds it at that head as at that commit, which ready \
         asks on a machine that builds its own checks, and each other runs at that head \
         too",
        short(checked),
        short(main),
        super::plainly(&shared.join(", ")),
        short(commit)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // A head behind main that shares files with what main moved is its
    // writer's to bring up: it is told which pass went stale, what main
    // moved, and the one step that ends it, and of no train.
    #[test]
    fn a_head_behind_main_that_shares_its_moves_is_told_to_take_main_in() {
        let (head, main, passed) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
        let said = behind(
            &head,
            &main,
            &passed,
            &names(&["docs/testing.md", "flake\n.nix"]),
        );
        for holds in [
            "the same change passed at cccccccccccc,",
            "origin's main, bbbbbbbbbbbb, has since moved docs/testing.md, flake .nix,",
            "take origin/main in at aaaaaaaaaaaa, by a merge or a rebase, push, and ask \
             merge-net ready of that head",
            "a VM test merge-net needs names keeps its pass at an earlier commit of the \
             change only where nix builds it at that head as at that commit, which ready \
             asks on a machine that builds its own checks, and each other runs at that \
             head too",
        ] {
            assert!(
                said.contains(holds),
                "a head behind main wasn't told {holds:?}: {said}"
            );
        }
        assert!(
            !said.contains("train") && !said.contains("board"),
            "a head behind main was told of a train: {said}"
        );
    }

    fn names(tests: &[&str]) -> Vec<String> {
        tests.iter().map(|test| (*test).to_owned()).collect()
    }

    fn check(name: &str) -> String {
        format!("{{\"check\":\"checks.x86_64-linux.{name}\",\"dir\":null}}\n")
    }

    /// The line nix-offload keeps for subtests of `name` run-subtests
    /// sent, picked by `words` as it writes them.
    fn some(name: &str, words: &str) -> String {
        let run = format!(
            "legacyPackages.x86_64-linux.subtests subtests: subtests {{ check = \"{name}\"; \
             words = [ {words} ]; }}"
        );
        format!(
            "{}\n",
            serde_json::json!({ "dir": null, "out": "/tmp/x", "subtests": run })
        )
    }

    #[test]
    fn a_whole_check_kept_at_the_commit_is_a_pass() {
        let record = [
            "not a line\n".to_owned(),
            check("vm-boots"),
            "{\"run\":[\"--system\",\"x86_64-linux\"],\"printed\":\"vm-sleeps\",\"dir\":null}\n"
                .to_owned(),
            "{\"check\":\"checks.x86_64-linux.vm-in-a-folder\",\"dir\":\"sub\"}\n".to_owned(),
            "{\"check\":\"checks.aarch64-darwin.vm-on-a-mac\",\"dir\":null}\n".to_owned(),
        ]
        .concat();
        assert!(
            passed_whole(&record, "vm-boots"),
            "a kept check wasn't a pass"
        );
        // Round 1 of #8124: a pattern was passed by any one check it
        // matched, so `vm-*` was cleared by a single test.
        for unkept in [
            "vm-boot",
            "vm-sleeps",
            "vm-in-a-folder",
            "vm-on-a-mac",
            "vm-bo*",
        ] {
            assert!(
                !passed_whole(&record, unkept),
                "{unkept} was read as passed from a line that isn't its check here"
            );
        }
    }

    #[test]
    fn subtests_sent_with_words_are_a_pass_of_their_test_alone() {
        let record = [
            some("vm-desktop-starts-clean", "\"a\" \"b\""),
            // A listing, which ran nothing.
            some("vm-listed", " "),
            // Another test's run, picked by a word that is a test's name.
            some("vm-other", "\"vm-picked\""),
        ]
        .concat();
        assert!(
            passed_some(&record, "vm-desktop-starts-clean"),
            "subtests sent for a test weren't a pass of it"
        );
        for (unkept, why) in [
            ("vm-desktop-starts", "a test whose name begins another's"),
            ("vm-listed", "a test only listed, which ran nothing"),
            ("vm-picked", "a test named only as another's word"),
        ] {
            assert!(
                !passed_some(&record, unkept),
                "subtests were a pass of {why}"
            );
        }
        assert!(
            !passed_whole(&record, "vm-desktop-starts-clean"),
            "subtests sent were read as the whole check"
        );
    }

    fn list() -> Value {
        serde_json::json!([
            { "test": "vm-flaky" },
            { "test": "vm-passed" },
            { "test": "vm-partly", "subtests": ["test_x"] },
            { "test": "vm-partly-sent", "subtests": ["test_x"] },
            { "test": "vm-partly-whole", "subtests": ["test_x"] },
        ])
    }

    #[test]
    fn a_test_named_whole_is_held_to_its_whole_check() {
        let named = Named {
            whole: names(&[
                "vm-passed",
                "vm-flaky",
                "vm-unrun",
                "vm-elsewhere",
                "vm-one-subtest",
                "vm-partly",
                "vm-partly-sent",
                "vm-partly-whole",
            ]),
            subtests: Vec::new(),
        };
        let records = [
            check("vm-passed"),
            String::new(),
            [
                check("vm-elsewhere"),
                some("vm-one-subtest", "\"a\""),
                // Round 2 of #8124: one subtest, here even the other the
                // list doesn't name, passed a test listed by subtests.
                some("vm-partly-sent", "\"test_y\""),
                check("vm-partly-whole"),
            ]
            .concat(),
        ];
        assert_eq!(
            owed(&named, &records, &list()),
            Owed {
                whole: names(&["vm-unrun", "vm-one-subtest", "vm-partly", "vm-partly-sent"]),
                subtests: Vec::new(),
                listed: names(&["vm-flaky"]),
            },
            "a test was held that passed or is excused, or one with neither wasn't: only \
             one listed whole is excused, and subtests pass no test named whole, one the \
             list names subtests of included"
        );
        assert_eq!(
            owed(&named, &[], &Value::Null).whole,
            named.whole,
            "with no record and no list a test wasn't held"
        );
    }

    #[test]
    fn what_the_tests_came_to_tells_one_excused_and_asked_for_from_a_pass() {
        let named = Named {
            whole: names(&["vm-flaky", "vm-unlisted"]),
            subtests: Vec::new(),
        };
        let passed = [[check("vm-flaky"), check("vm-unlisted")].concat()];
        let came_to = |named: Option<&Named>, records: &[String]| {
            held(
                "0123456789abcdef",
                named,
                records,
                &list(),
                Path::new("/state"),
            )
            .ok()
        };
        assert_eq!(
            (
                came_to(Some(&named), &[check("vm-unlisted")]),
                came_to(Some(&named), &passed),
                came_to(Some(&named), &[check("vm-flaky")]),
                came_to(Some(&named), &[]),
                came_to(None, &passed),
            ),
            (Some(Tests::Excused), Some(Tests::Passed), None, None, None),
            "a test main lists whole with no pass kept, each passed, a pass owed, one owed \
             beside one excused, and no names"
        );
    }

    #[test]
    fn a_test_named_for_its_subtests_is_passed_by_them_or_by_the_whole() {
        let named = Named {
            whole: Vec::new(),
            subtests: names(&["vm-sent", "vm-whole", "vm-listed", "vm-flaky", "vm-unrun"]),
        };
        let records = [[
            some("vm-sent", "\"a\""),
            check("vm-whole"),
            some("vm-listed", ""),
        ]
        .concat()];
        assert_eq!(
            owed(&named, &records, &list()),
            Owed {
                whole: Vec::new(),
                subtests: names(&["vm-listed", "vm-unrun"]),
                listed: names(&["vm-flaky"]),
            },
            "a test owed by its subtests was held though they or the whole passed, or one \
             only listed wasn't"
        );
    }

    #[test]
    fn the_refusal_names_each_test_the_commit_and_each_way_to_a_pass() {
        let owed = Owed {
            whole: names(&["vm-a", "vm-b"]),
            subtests: names(&["vm-c"]),
            listed: Vec::new(),
        };
        let said = refusal("0123456789abcdef", &owed, Path::new("/state"));
        for part in [
            "To run whole: vm-a vm-b;",
            "By the subtests that reach the change: vm-c;",
            "or run the test whole. `merge-net needs` says why each is named: it owns a file \
             of the change, or an area names it for files the answer lists.",
            "0123456789ab ",
            "nix-offload there --here . checks.x86_64-linux.NAME",
            "run-subtests --there NAME WORDS",
            "changed-checks --build at the clean tree",
            "excuses a failure in those alone and keeps its pass",
            "keeps a pass only when all of it passes",
            "under the replay's commit, which counts as an earlier commit of the change does",
            "/var/lib/nix-offload-passed/COMMIT where it runs the keeper",
            "else passed/COMMIT in nix-offload's state folder",
            "to the file /state/passed-elsewhere/0123456789abcdef here, making its folder",
        ] {
            assert!(said.contains(part), "the refusal lacks {part:?}: {said}");
        }
        let ungated = ungated(Path::new("/state"), "0123456789abcdef");
        for part in [
            "no changed-checks run that built what it named passed at 0123456789ab",
            "/var/lib/nix-offload-passed/COMMIT where it runs the keeper",
            "to the file /state/passed-elsewhere/0123456789abcdef here, making its folder",
            "ask merge-net needs here",
            // Round 1 of #8142: the words named only the head's file, so
            // an earlier commit's record was steered under the head's name.
            "under that commit's own name, never this head's",
        ] {
            assert!(
                ungated.contains(part),
                "the word on a head no gate passed at lacks {part:?}: {ungated}"
            );
        }
        assert!(
            !said.contains("pattern"),
            "a refusal naming no pattern spoke of one: {said}"
        );
        // Round 3 of #8124's follow-up: a listed subtest that fails
        // every time never passes whole, so the way out isn't a rerun.
        assert!(
            !said.contains("run it again"),
            "the refusal sends a lane to rerun a test that can't pass alone: {said}"
        );
        let patterns = Owed {
            whole: names(&["vm-disk-*"]),
            ..Owed::default()
        };
        let said = refusal("0123456789abcdef", &patterns, Path::new("/state"));
        assert!(
            said.contains("ask merge-net needs there again") && !said.contains("By the subtests"),
            "a pattern's refusal doesn't say to ask needs again, or names subtests: {said}"
        );
    }

    #[test]
    fn a_needs_that_kept_no_names_is_asked_again_and_each_record_counts() {
        let root = Path::new("/state");
        let said = held("0123456789abcdef", None, &[], &Value::Null, root)
            .expect_err("a needs that kept no names let the head merge");
        assert!(
            said.contains("ask merge-net needs there again"),
            "the refusal doesn't say to ask needs again: {said}"
        );
        let named = Named {
            whole: names(&["vm-here", "vm-brought"]),
            subtests: Vec::new(),
        };
        assert_eq!(
            held(
                "0123456789abcdef",
                Some(&Named::default()),
                &[],
                &Value::Null,
                root
            ),
            Ok(Tests::Passed),
            "a needs that named no test held the head"
        );
        let records = [check("vm-here"), check("vm-brought")];
        assert_eq!(
            held(
                "0123456789abcdef",
                Some(&named),
                &records,
                &Value::Null,
                root
            ),
            Ok(Tests::Passed),
            "a test passed in one record and one in another held the head"
        );
        let said = held(
            "0123456789abcdef",
            Some(&named),
            &records[..1],
            &Value::Null,
            root,
        )
        .expect_err("a test with no pass in any record let the head merge");
        assert!(
            said.contains("vm-brought") && !said.contains("vm-here"),
            "the refusal doesn't name the one unpassed test alone: {said}"
        );
    }

    #[test]
    fn a_pass_at_an_earlier_commit_counts_only_for_a_test_it_stands_for() {
        let heard = Heard {
            head: "earlier".to_owned(),
            named: Some(Named {
                whole: names(&["vm-a"]),
                subtests: Vec::new(),
            }),
        };
        let at = (&Value::Null, Path::new("/state"));
        let merged = "0123456789abcdef";
        // Round 2 of #8124: needs asked at an earlier commit of the
        // change, the test passed there, then a rebase: the head merged
        // on that pass.
        let passed_before = |commit: &str| match commit {
            "earlier" => vec![check("vm-a")],
            _ => Vec::new(),
        };
        let none: Before = &|named, _| Ok(named.clone());
        let said = held_at(merged, &heard, at, &passed_before, none)
            .expect_err("a pass at the commit needs was asked at let a later head merge");
        assert!(
            said.contains("vm-a") && said.contains("0123456789ab "),
            "the refusal doesn't name the test and the head it is owed at: {said}"
        );
        let passed_at_it = |commit: &str| match commit {
            "0123456789abcdef" => vec![String::new(), check("vm-a")],
            _ => Vec::new(),
        };
        assert_eq!(
            held_at(merged, &heard, at, &passed_at_it, none),
            Ok(Tests::Passed),
            "a pass at the head, brought beside this machine's empty record, held it"
        );
        // One that stands is taken from those named, handed the head's
        // own records; where that can't be said, why ends the ask.
        let stands: Before = &|_, records| {
            assert!(records.is_empty(), "another commit's records were read");
            Ok(Named::default())
        };
        let unsaid: Before = &|_, _| Err("nix said nothing: ask again".to_owned());
        assert_eq!(
            [
                held_at(merged, &heard, at, &passed_before, stands),
                held_at(merged, &heard, at, &passed_before, unsaid),
            ],
            [
                Ok(Tests::Passed),
                Err("nix said nothing: ask again".to_owned())
            ],
            "a pass that stands at the head didn't hold it, or one nix said nothing of did"
        );
    }

    #[test]
    fn a_pass_brought_from_elsewhere_is_read_from_the_commits_file() {
        let root = std::env::temp_dir().join(format!("merge-net-brought-{}", std::process::id()));
        assert_eq!(
            brought_at(&root, "abc"),
            "",
            "a commit nothing was brought for read as something"
        );
        let file = brought(&root, "abc");
        fs::create_dir_all(file.parent().expect("the file has a folder"))
            .expect("the folder wasn't made");
        fs::write(&file, check("vm-a")).expect("the file wasn't written");
        assert!(
            passed_whole(&brought_at(&root, "abc"), "vm-a"),
            "a pass brought for the commit wasn't read"
        );
        assert_eq!(
            brought_at(&root, "abd"),
            "",
            "another commit read the pass brought for this one"
        );
        fs::remove_dir_all(&root).expect("the folder wasn't cleared");
    }
}
