//! Whether a VM test's pass kept before the head stands at it, case
//! by case: which commits are read, what nix is asked of each, and
//! what each way it can answer comes to.

use std::cell::RefCell;

use serde_json::{Value, json};

use super::super::before::{Asks, Builds, Built, Left, Listed, built_by, earlier_in, left};
use super::super::*;
use super::parted::at as given;
use super::{named, stand_in};
use crate::ready::passes::held;

/// The head each case asks of, and an earlier commit of its change.
const HEAD: &str = "0123456789abcdef";
const EARLIER: &str = "eeeeeeeeeeeeeeee";

/// The line nix-offload keeps for a pass of the whole check `test`.
pub(super) fn whole(test: &str) -> String {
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

/// A nix that builds each test at the head as at any earlier commit.
fn alike() -> impl Fn(&str, &[&str]) -> Result<Built, Uncarried> {
    |_, tests| Ok((given("x", tests), given("x", tests)))
}

/// What was asked as a head was weighed: the commits whose records
/// were read, what nix was asked of at each, and each line said.
#[derive(Default)]
struct Asked {
    read: RefCell<Vec<String>>,
    nix: RefCell<Vec<(String, Vec<String>)>>,
    said: RefCell<Vec<String>>,
}

/// Those `named` still owed, nix having left nothing unsaid.
fn wants(named: Named) -> Left {
    Left {
        named,
        unsaid: None,
        debt: false,
    }
}

/// What `left` makes of `named` at [`HEAD`], which keeps no pass of
/// its own, where each of `earlier`, in the order read, keeps the
/// record beside it and nix answers as `built` does, with what was
/// asked: main's quarantine list names nothing, now or before.
fn weighed(named: &Named, earlier: &[(&str, String)], built: Builds) -> (Left, Asked) {
    let then = |_: &str| Ok(Value::Null);
    weighed_under(named, earlier, built, (&Value::Null, &then))
}

/// As [`weighed`], where main's quarantine list is `lists.0` now and
/// was what `lists.1` gives at an earlier commit's base.
fn weighed_under(
    named: &Named,
    earlier: &[(&str, String)],
    built: Builds,
    lists: (&Value, Listed),
) -> (Left, Asked) {
    let asked = Asked::default();
    let commits = || -> Vec<String> { earlier.iter().map(|(at, _)| (*at).to_owned()).collect() };
    let kept = |commit: &str| -> Vec<String> {
        asked.read.borrow_mut().push(commit.to_owned());
        let theirs = earlier.iter().filter(|(at, _)| *at == commit);
        theirs.map(|(_, record)| record.clone()).collect()
    };
    let nix = |commit: &str, tests: &[&str]| {
        let those = tests.iter().map(|test| (*test).to_owned()).collect();
        asked.nix.borrow_mut().push((commit.to_owned(), those));
        built(commit, tests)
    };
    let say = |said: &str| asked.said.borrow_mut().push(said.to_owned());
    let asks = Asks {
        earlier: &commits,
        kept: &kept,
        listed: lists.1,
        built: &nix,
        say: &say,
    };
    let stood = left(HEAD, named, &[], lists.0, &asks);
    (stood, asked)
}

/// What `ready` refuses [`HEAD`] with while it owes `wanted`.
fn refusal(wanted: &Named) -> String {
    let nowhere = Path::new("/state");
    held(HEAD, Some(wanted), &[], &Value::Null, nowhere)
        .expect_err("a head that owes a VM test a pass may merge")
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
    let record = [whole("vm-a"), some("vm-b")].concat();
    let (stood, asked) = weighed(&both, &[(EARLIER, record)], &alike());
    assert_eq!(
        stood,
        wants(Named::default()),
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
    assert_eq!(said, [stands], "a pass that stands wasn't said to, alone");
    // A head that keeps each test's pass itself asks after no other.
    let unasked = Asks {
        earlier: &|| panic!("the earlier commits were asked for"),
        kept: &|_| panic!("another commit's record was read"),
        listed: &|_| panic!("main's list at another commit was read"),
        built: &|_, _| panic!("nix was asked"),
        say: &|said| panic!("something was said: {said}"),
    };
    let own = [whole("vm-a"), whole("vm-b")];
    assert_eq!(
        left(HEAD, &both, &own, &Value::Null, &unasked),
        wants(both),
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
    let (stood, asked) = weighed(&both, &[(EARLIER, record.clone())], &apart);
    assert_eq!(
        stood,
        wants(named(&["vm-a"], &[])),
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
    let refused = refusal(&stood.named);
    assert!(
        refused.contains("To run whole: vm-a;") && !refused.contains("vm-b"),
        "the refusal doesn't name the one test still owed alone: {refused}"
    );
    // A nix that answers for fewer tests than it was asked of says
    // nothing of the rest, and one it left out is not built alike.
    let one_short = |earlier: &str, tests: &[&str]| -> Result<Built, Uncarried> {
        let fewer = given(earlier, &tests[..1]);
        Ok((fewer.clone(), fewer))
    };
    let nothing = |_: &str, _: &[&str]| -> Result<Built, Uncarried> { Ok(Built::default()) };
    for fewer in [&one_short as Builds, &nothing] {
        let (stood, asked) = weighed(&both, &[(EARLIER, record.clone())], fewer);
        let said = asked.said.into_inner();
        let unknown = "whether the pass of vm-a, vm-b kept at eeeeeeeeeeee stands at \
                       0123456789ab isn't known: nix gave no derivation for each of them at \
                       both commits, so each is owed there";
        assert!(
            stood == wants(both.clone()) && said == [unknown],
            "a test nix gave no derivation for stood on its earlier pass, or why none \
             stands wasn't said: {stood:?}, {said:?}"
        );
    }
}

#[test]
fn a_nix_that_said_nothing_of_an_earlier_pass_leaves_each_owed_and_asks_no_more() {
    let newer = "ffffffffffffffff";
    // The newer commit keeps vm-a, the older vm-b, and none vm-c.
    let three = named(&["vm-a", "vm-b", "vm-c"], &[]);
    let earlier = [(newer, whole("vm-a")), (EARLIER, whole("vm-b"))];
    let unknown = "whether the pass of vm-a kept at ffffffffffff stands at 0123456789ab isn't \
                   known: nix didn't say: ask again";
    let (stopped, asked) = weighed(&three, &earlier, &unsaid(true));
    assert_eq!(
        stopped,
        Left {
            named: three.clone(),
            unsaid: Some(unknown.to_owned()),
            debt: true,
        },
        "a nix that said nothing of the tests let one stand, lost one owed, didn't give \
         what it left to do, or left vm-c, which no commit keeps a pass of, no debt"
    );
    assert_eq!(
        (asked.nix.into_inner().len(), asked.said.into_inner()),
        (1, Vec::new()),
        "nix was asked of another commit once it said nothing, or what ends the ask was \
         said before the refusal"
    );
    // The refusal names each test owed, with the way to a pass of it.
    let refused = refusal(&stopped.named);
    assert!(
        refused.contains("To run whole: vm-a vm-b vm-c;"),
        "a nix that said nothing left a test owed unnamed: {refused}"
    );
    // One nix refused plainly leaves the test owed at the head.
    let one = named(&["vm-a"], &[]);
    let (refused, asked) = weighed(&one, &earlier[..1], &unsaid(false));
    let said = asked.said.into_inner();
    assert!(
        refused == wants(one) && said == [unknown],
        "a test nix refused to speak of isn't owed at the head, or why wasn't said: \
         {refused:?}, {said:?}"
    );
}

// A stopped nix made the whole no one that learnt nothing of the
// head, which is written over no yes the head holds: a test no commit
// keeps a pass of, or one nix built otherwise, rode it, though each
// is owed whatever nix says when asked again.
#[test]
fn a_nix_that_said_nothing_leaves_a_debt_where_a_test_is_owed_for_another_cause() {
    let newer = "ffffffffffffffff";
    let earlier = [(newer, whole("vm-a")), (EARLIER, whole("vm-b"))];
    let older_first = [earlier[1].clone(), earlier[0].clone()];
    // Nix builds vm-b otherwise at the head, then says nothing of vm-a.
    let apart_then = |commit: &str, tests: &[&str]| -> Result<Built, Uncarried> {
        if commit == EARLIER {
            return Ok((given("x", tests), given("y", tests)));
        }
        unsaid(true)(commit, tests)
    };
    let debt = |tests: &[&str], earlier: &[(&str, String)], built: Builds| {
        let (stopped, asked) = weighed(&named(tests, &[]), earlier, built);
        let nix = asked.nix.into_inner().len();
        (stopped.unsaid.is_some(), stopped.debt, nix)
    };
    assert_eq!(
        [
            debt(&["vm-a", "vm-b"], &earlier, &unsaid(true)),
            debt(&["vm-a", "vm-b", "vm-c"], &earlier, &unsaid(true)),
            debt(&["vm-a", "vm-b"], &older_first, &apart_then),
        ],
        [(true, false, 1), (true, true, 1), (true, true, 2)],
        "a test whose pass at a commit nix was never asked of is a debt, one no commit \
         keeps a pass of or nix built otherwise isn't, or nix was asked on after it said \
         nothing"
    );
}

#[test]
fn another_changes_pass_is_never_read() {
    let (repo, [_, passed, other, main, head]) = crate::tests::made_again("before-another");
    let recent = [head.clone(), other.clone(), passed.clone()];
    let earlier = earlier_in(&repo, (&head, &main, &owned(&["w"])), &recent);
    // The head of 17 December: the change with main merged in.
    crate::tests::git_in(&repo, &["checkout", "-q", &passed]);
    crate::tests::git_in(&repo, &["merge", "-q", "--no-edit", &main]);
    let merged = crate::tests::git_in(&repo, &["rev-parse", "HEAD"]);
    let recent = [merged.clone(), other, passed.clone()];
    let taken_in = earlier_in(&repo, (&merged, &main, &owned(&["w"])), &recent);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        [earlier.clone(), taken_in],
        [
            vec![head.clone(), passed.clone()],
            vec![merged, passed.clone()]
        ],
        "the commits a pass may stand from aren't the change's own, in the order given, \
         for a head made again on main or one that merged main in"
    );
    // Each commit keeps a pass that nix would say stands.
    let read = RefCell::new(Vec::new());
    let asks = Asks {
        earlier: &|| earlier.clone(),
        kept: &|commit| {
            read.borrow_mut().push(commit.to_owned());
            vec![whole("vm-a")]
        },
        listed: &|_| Ok(Value::Null),
        built: &alike(),
        say: &|_| (),
    };
    assert_eq!(
        left(&head, &named(&["vm-a"], &[]), &[], &Value::Null, &asks),
        wants(Named::default()),
        "the same change's earlier pass, built as at the head, didn't stand"
    );
    assert_eq!(
        read.into_inner(),
        [passed],
        "another change's record was read, or the head's own a second time"
    );
}

#[test]
fn each_test_is_asked_of_once_at_the_first_commit_read_that_keeps_its_pass() {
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
        "the commits weren't read in the order given, each once"
    );
    assert_eq!(
        asked.nix.into_inner(),
        [
            (newer.to_owned(), owned(&["vm-b"])),
            (EARLIER.to_owned(), owned(&["vm-a"])),
        ],
        "a test wasn't asked of at the first commit that keeps its pass alone, or one \
         named whole was asked of where only its subtests passed"
    );
    assert_eq!(
        stood,
        wants(named(&["vm-c"], &["vm-b"])),
        "a test built otherwise at the first commit that keeps its pass, or one no \
         commit keeps, isn't owed at the head"
    );
    // A test named both ways, whose subtests alone passed, stands by
    // them and is still owed whole.
    let both_ways = named(&["vm-a"], &["vm-a"]);
    let (stood, _) = weighed(&both_ways, &[(EARLIER, some("vm-a"))], &alike());
    assert_eq!(
        stood,
        wants(named(&["vm-a"], &[])),
        "a test named whole stood on a pass of its subtests, or its subtests' pass didn't \
         stand"
    );
}

// A whole check's line is kept for a failure main's list excused
// too, and says nothing of which it was.
#[test]
fn a_pass_main_may_have_excused_and_no_longer_would_does_not_stand() {
    let both = named(&["vm-a", "vm-b"], &[]);
    let earlier = [(EARLIER, [whole("vm-a"), whole("vm-b")].concat())];
    // Main named a subtest of each at the earlier commit's base, and
    // names vm-b's still, with one more.
    let before = json!([
        { "test": "vm-a", "subtests": ["test_x"] },
        { "test": "vm-b", "subtests": ["test_y"] },
    ]);
    let now = json!([{ "test": "vm-b", "subtests": ["test_y", "test_z"] }]);
    let then = |_: &str| Ok(before.clone());
    let (stood, asked) = weighed_under(&both, &earlier, &alike(), (&now, &then));
    let said = asked.said.into_inner();
    let lifted = "main's quarantine list named subtests of vm-a at the base of eeeeeeeeeeee, \
                  an earlier commit of the same change, that it names no longer, and the pass \
                  kept there may be a failure in those, excused then, so it doesn't stand";
    assert!(
        stood == wants(named(&["vm-a"], &[])) && said.iter().any(|said| said == lifted),
        "a pass kept while main excused what it no longer does stood, one main still \
         excuses the same didn't, or why wasn't said: {stood:?}, {said:?}"
    );
    // A list that doesn't read there says nothing of what it excused.
    let unread = |_: &str| Err("git failed".to_owned());
    let (stood, asked) = weighed_under(&both, &earlier, &alike(), (&now, &unread));
    let said = asked.said.into_inner();
    let unknown = "whether the pass of vm-a, vm-b kept at eeeeeeeeeeee, an earlier commit of \
                   the same change, is a failure main's quarantine list excused there isn't \
                   known, so it doesn't stand: git failed";
    assert!(
        stood == wants(both) && said == [unknown],
        "a pass stood though main's list at its base didn't read, or why not wasn't said: \
         {stood:?}, {said:?}"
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
