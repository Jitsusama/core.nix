//! Whether a VM test's pass kept before the head stands at it, case
//! by case: which commits are read, what nix is asked of each, and
//! what each way it can answer comes to.

use std::cell::RefCell;

use serde_json::Value;

use super::super::before::{Asks, Built, built_by, earlier_in, left};
use super::super::*;
use super::{named, stand_in};
use crate::ready::passes::held;

/// The head each case asks of, and an earlier commit of its change.
const HEAD: &str = "0123456789abcdef";
const EARLIER: &str = "eeeeeeeeeeeeeeee";

/// The line nix-offload keeps for a pass of the whole check `test`.
fn whole(test: &str) -> String {
    format!("{{\"check\":\"checks.{SYSTEM}.{test}\",\"dir\":null}}\n")
}

/// The line it keeps for subtests of `test` sent with a word.
fn some(test: &str) -> String {
    let run = format!(
        "legacyPackages.{SYSTEM}.subtests subtests: subtests {{ check = \"{test}\"; \
         words = [ \"a\" ]; }}"
    );
    format!(
        "{}\n",
        serde_json::json!({ "dir": null, "out": "/tmp/x", "subtests": run })
    )
}

/// The derivation a nix gives each of `tests` at `commit`.
fn given(commit: &str, tests: &[&str]) -> Vec<String> {
    let drv = |test: &&str| format!("/nix/store/{commit}-{test}.drv");
    tests.iter().map(drv).collect()
}

/// A nix that said nothing of the tests, so is asked `again`, or one
/// that refused plainly.
fn unsaid(again: bool) -> impl Fn(&str, &[&str]) -> Result<Built, Uncarried> {
    move |_, _| {
        Err(Uncarried {
            why: "nix didn't say: ask again".to_owned(),
            again,
            cause: Cause::Unsaid,
        })
    }
}

/// What was asked as a head was weighed: the commits whose records
/// were read, what nix was asked of at each, and each line said.
#[derive(Default)]
struct Asked {
    read: RefCell<Vec<String>>,
    nix: RefCell<Vec<(String, Vec<String>)>>,
    said: RefCell<Vec<String>>,
}

/// What `left` makes of `named` at [`HEAD`], which keeps no pass of
/// its own, where each of `earlier`, newest first, keeps the record
/// beside it and nix answers as `built` does, with what was asked.
fn weighed(
    named: &Named,
    earlier: &[(&str, String)],
    built: &dyn Fn(&str, &[&str]) -> Result<Built, Uncarried>,
) -> (Result<Named, String>, Asked) {
    let asked = Asked::default();
    let commits = || -> Vec<String> { earlier.iter().map(|(at, _)| (*at).to_owned()).collect() };
    let kept = |commit: &str| -> Vec<String> {
        asked.read.borrow_mut().push(commit.to_owned());
        let theirs = earlier.iter().filter(|(at, _)| *at == commit);
        theirs.map(|(_, record)| record.clone()).collect()
    };
    let nix = |commit: &str, tests: &[&str]| {
        let names = tests.iter().map(|test| (*test).to_owned()).collect();
        asked.nix.borrow_mut().push((commit.to_owned(), names));
        built(commit, tests)
    };
    let say = |said: &str| asked.said.borrow_mut().push(said.to_owned());
    let asks = Asks {
        earlier: &commits,
        kept: &kept,
        built: &nix,
        say: &say,
    };
    let stood = left(HEAD, named, &[], &Value::Null, &asks);
    (stood, asked)
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

// On 17 December a change whose two VM tests had passed whole took
// main in, and both ran whole again, 45 minutes, with nix never asked
// whether main had moved what either is built from (#13742).
#[test]
fn a_pass_at_an_earlier_commit_stands_where_nix_builds_the_test_as_at_the_head() {
    let both = named(&["vm-a"], &["vm-b"]);
    let same = |_: &str, tests: &[&str]| -> Result<Built, Uncarried> {
        Ok((given("x", tests), given("x", tests)))
    };
    let record = [whole("vm-a"), some("vm-b")].concat();
    let (stood, asked) = weighed(&both, &[(EARLIER, record)], &same);
    assert_eq!(
        stood,
        Ok(Named::default()),
        "a test built at the head as at an earlier commit that keeps its pass is still owed"
    );
    assert_eq!(
        asked.nix.into_inner(),
        [(EARLIER.to_owned(), owned(&["vm-a", "vm-b"]))],
        "nix wasn't asked of each test once, at the earlier commit"
    );
    let said = asked.said.into_inner();
    let stands = "nix builds vm-a, vm-b at 0123456789ab as at eeeeeeeeeeee, an earlier commit \
                  of the same change, so the pass kept there stands";
    assert!(
        said.iter().any(|said| said == stands),
        "a pass that stands wasn't said to: {said:?}"
    );
    // A head that keeps each test's pass itself asks after no other.
    let unasked = Asks {
        earlier: &|| panic!("the earlier commits were asked for"),
        kept: &|_| panic!("another commit's record was read"),
        built: &|_, _| panic!("nix was asked"),
        say: &|said| panic!("something was said: {said}"),
    };
    let own = [whole("vm-a"), whole("vm-b")];
    assert_eq!(
        left(HEAD, &both, &own, &Value::Null, &unasked),
        Ok(both),
        "a head that keeps each pass itself lost a test it named"
    );
}

#[test]
fn a_test_nix_builds_otherwise_at_the_head_is_owed_there_and_named() {
    let both = named(&["vm-a"], &["vm-b"]);
    // Only vm-b is the derivation at the head that it was before.
    let apart = |earlier: &str, tests: &[&str]| -> Result<Built, Uncarried> {
        let at_head = |test: &&str| match *test {
            "vm-a" => "/nix/store/head-vm-a.drv".to_owned(),
            test => format!("/nix/store/{earlier}-{test}.drv"),
        };
        Ok((given(earlier, tests), tests.iter().map(at_head).collect()))
    };
    let record = [whole("vm-a"), whole("vm-b")].concat();
    let (stood, asked) = weighed(&both, &[(EARLIER, record)], &apart);
    assert_eq!(
        stood,
        Ok(named(&["vm-a"], &[])),
        "a test built otherwise at the head stood on its earlier pass, or one built the \
         same didn't"
    );
    let said = asked.said.into_inner();
    for holds in [
        "nix builds vm-a otherwise at 0123456789ab than at eeeeeeeeeeee, an earlier commit of \
         the same change, so the pass kept there doesn't stand",
        "nix builds vm-b at 0123456789ab as at eeeeeeeeeeee, an earlier commit of the same \
         change, so the pass kept there stands",
    ] {
        assert!(
            said.iter().any(|said| said == holds),
            "which way a test went wasn't said as {holds:?}: {said:?}"
        );
    }
    let wanted = stood.expect("nix answered");
    let refused = held(HEAD, Some(&wanted), &[], &Value::Null, Path::new("/state"))
        .expect_err("a test built otherwise at the head let it merge on its earlier pass");
    assert!(
        refused.contains("To run whole: vm-a;") && !refused.contains("vm-b"),
        "the refusal doesn't name the one test still owed alone: {refused}"
    );
}

#[test]
fn a_nix_that_said_nothing_of_an_earlier_pass_ends_the_ask_on_asking_again() {
    let one = named(&["vm-a"], &[]);
    let unknown = "whether the pass of vm-a kept at eeeeeeeeeeee stands at 0123456789ab isn't \
                   known: nix didn't say: ask again";
    let (stopped, asked) = weighed(&one, &[(EARLIER, whole("vm-a"))], &unsaid(true));
    assert_eq!(
        stopped,
        Err(unknown.to_owned()),
        "a nix that said nothing of the tests left one owed, or standing, where asking \
         again is the cure"
    );
    let said = asked.said.into_inner();
    let asking = |said: &String| said.starts_with("asking nix, here, ");
    assert!(
        said.iter().all(asking),
        "more was said than that nix is asked, beside what ends the ask: {said:?}"
    );
    // One nix refused plainly leaves the test owed at the head.
    let (refused, asked) = weighed(&one, &[(EARLIER, whole("vm-a"))], &unsaid(false));
    let said = asked.said.into_inner();
    assert!(
        refused == Ok(one) && said.iter().any(|said| said == unknown),
        "a test nix refused to speak of isn't owed at the head, or why wasn't said: \
         {refused:?}, {said:?}"
    );
}

#[test]
fn another_changes_pass_is_never_read() {
    use crate::tests::{commit, git_in, scratch};
    let repo = scratch("before-another");
    fs::write(repo.join("w"), "a\n").unwrap();
    git_in(&repo, &["add", "w"]);
    let base = commit(&repo, "a\n");
    let passed = commit(&repo, "a\nb\n");
    git_in(&repo, &["checkout", "-q", &base]);
    let other = commit(&repo, "a\nc\n");
    // Main moves another file, and the change is made again on it.
    git_in(&repo, &["checkout", "-q", &base]);
    fs::write(repo.join("moved"), "since\n").unwrap();
    git_in(&repo, &["add", "moved"]);
    let main = commit(&repo, "a\n");
    let head = commit(&repo, "a\nb\n");
    let recent = [head.clone(), other, passed.clone()];
    let earlier = earlier_in(&repo, (&head, &main, &owned(&["w"])), &recent);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        earlier,
        [head.clone(), passed.clone()],
        "the commits a pass may stand from aren't the change's own, newest first"
    );
    // Each commit keeps a pass that nix would say stands.
    let read = RefCell::new(Vec::new());
    let asks = Asks {
        earlier: &|| earlier.clone(),
        kept: &|commit| {
            read.borrow_mut().push(commit.to_owned());
            vec![whole("vm-a")]
        },
        built: &|_, tests| Ok((given("x", tests), given("x", tests))),
        say: &|_| (),
    };
    assert_eq!(
        left(&head, &named(&["vm-a"], &[]), &[], &Value::Null, &asks),
        Ok(Named::default()),
        "the same change's earlier pass, built as at the head, didn't stand"
    );
    assert_eq!(
        read.into_inner(),
        [passed],
        "another change's record was read, or the head's own a second time"
    );
}

#[test]
fn each_test_is_asked_of_once_at_the_newest_commit_that_keeps_its_pass() {
    let newer = "ffffffffffffffff";
    let three = named(&["vm-a", "vm-c"], &["vm-b"]);
    // The newer commit keeps subtests of each, and vm-a is named
    // whole; the older keeps both whole. Nothing keeps vm-c.
    let earlier = [
        (newer, [some("vm-a"), some("vm-b")].concat()),
        (EARLIER, [whole("vm-a"), whole("vm-b")].concat()),
    ];
    // The head builds each as the older commit does.
    let built = |at: &str, tests: &[&str]| -> Result<Built, Uncarried> {
        Ok((given(at, tests), given(EARLIER, tests)))
    };
    let (stood, asked) = weighed(&three, &earlier, &built);
    assert_eq!(
        asked.read.into_inner(),
        [newer, EARLIER],
        "the commits weren't read newest first, each once"
    );
    assert_eq!(
        asked.nix.into_inner(),
        [
            (newer.to_owned(), owned(&["vm-b"])),
            (EARLIER.to_owned(), owned(&["vm-a"])),
        ],
        "a test wasn't asked of at the newest commit that keeps its pass alone, or one \
         named whole was asked of where only its subtests passed"
    );
    assert_eq!(
        stood,
        Ok(named(&["vm-c"], &["vm-b"])),
        "a test built otherwise at the newest commit that keeps its pass, or one no \
         commit keeps, isn't owed at the head"
    );
}

#[test]
fn nix_is_asked_of_the_earlier_commit_and_of_the_head() {
    // One derivation at the commit named and another at any other.
    let apart_at = |rev: &str| {
        format!(
            "case \"$3\" in *rev={rev}#*) echo '[\"/nix/store/a.drv\"]';; \
             *) echo '[\"/nix/store/b.drv\"]';; esac"
        )
    };
    let asked = |script: &str| built_by(&stand_in(script), "/a", (EARLIER, HEAD), &["vm-a"]);
    let (a, b) = (owned(&["/nix/store/a.drv"]), owned(&["/nix/store/b.drv"]));
    assert_eq!(
        [asked(&apart_at(EARLIER)), asked(&apart_at(HEAD))],
        [Ok((a.clone(), b.clone())), Ok((b, a))],
        "the derivations said aren't the earlier commit's, then the head's"
    );
    let stopped = asked("exit 124");
    assert!(
        stopped.as_ref().is_err_and(|said| said.again
            && said.why.ends_with(
                "which says nothing of them: ask merge-net ready again, or pass each VM \
                 test at 0123456789ab, which asks nix nothing"
            )),
        "a nix that was stopped doesn't say to ask again, or names a way out that isn't \
         this head's: {stopped:?}"
    );
}
