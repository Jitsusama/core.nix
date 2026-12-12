//! The cases of what an ask to merge does with a draft: which are
//! marked ready, which are left drafts and why, when the mark is made,
//! and what GitHub is asked.

use std::cell::RefCell;

use super::*;

/// What GitHub says of #7 where it is a draft still, heads
/// `abc1234`, was never turned back, and is described as
/// `described`.
fn says(described: &str) -> Seen {
    Seen {
        described: described.to_owned(),
        draft: true,
        head: "abc1234".to_owned(),
        turned: None,
    }
}

/// What `as_draft` makes of an ask about the commit `abc1234`
/// whose pull request, #7, was listed with the draft state `draft`
/// and the head `head`, GitHub saying `seen` of it, where the
/// asker has drafts left or not; with how often GitHub was asked
/// what it says.
fn asked_of(
    draft: Option<bool>,
    head: &str,
    leaves: bool,
    seen: &Result<Seen, &str>,
) -> (Result<Draft, String>, usize) {
    let pull = Pull {
        number: 7,
        head: head.to_owned(),
        draft,
    };
    let count = RefCell::new(0);
    let asks = Asks {
        commit: "abc1234",
        leaves,
        seen: &|_| {
            *count.borrow_mut() += 1;
            seen.clone().map_err(str::to_owned)
        },
    };
    let made = as_draft(Ok(Some(pull)), &asks);
    (made, count.into_inner())
}

#[test]
fn a_draft_asked_to_merge_is_marked_ready_unless_its_description_says_not_to_merge() {
    let unmarked = [
        "A Title\nwhat it does",
        "A Title\nwe do not merger these, and undo not merged ones",
        "A Title\nnot to merges",
        "The Rogers' Wips, a Swipe, and Work in Progressive Steps\nwhat it does",
        "A Title\nstill a wip, a work in progress there, and not to land yet",
        "Notes to Landlords\nwhat it does",
    ];
    let lifts: Vec<_> = unmarked
        .iter()
        .map(|described| asked_of(Some(true), "abc1234", false, &Ok(says(described))))
        .collect();
    assert_eq!(
        lifts,
        vec![(Ok(Draft::Lifts(7)), 1); 6],
        "a draft asked to merge isn't to be marked ready once its description was \
         read, or words that only hold the mark's letters, or a body that speaks of \
         unfinished work, held it"
    );
    let marked = [
        ("DO NOT MERGE: a spike\n", "do not merge", "title"),
        (
            "A Title\nPlease don't merge until Friday.",
            "don't merge",
            "description",
        ),
        ("A Title\nDon\u{2019}t Merge", "don't merge", "description"),
        ("A Title\ndont merge", "dont merge", "description"),
        ("A Title\nnot to merge yet", "not to merge", "description"),
        (
            "A Title\nIt is not to be merged.",
            "not to be merged",
            "description",
        ),
        (
            "A Title\nthis is **do not**\nmerge",
            "do not merge",
            "description",
        ),
        ("do-not-merge: a spike", "do not merge", "title"),
        ("A Title\nDo\tnot  merge", "do not merge", "description"),
        ("A Title\nends: do not merge", "do not merge", "description"),
        ("A Title\n'do not merge'", "do not merge", "description"),
        (
            "A Title\n\u{2018}Do not merge\u{2019}",
            "do not merge",
            "description",
        ),
        ("A Title\n\"don't merge\"", "don't merge", "description"),
        (
            "A Title\nDo not land this yet",
            "do not land",
            "description",
        ),
        ("A Title\n'don't land'", "don't land", "description"),
        ("WIP: a spike\n", "wip", "title"),
        ("[wip] A Title\nwhat it does", "wip", "title"),
        (
            "A Work-in-Progress\nwhat it does",
            "work in progress",
            "title",
        ),
        ("Not to land: a spike\nwhat it does", "not to land", "title"),
        (
            "Do Not Merge: a spike\nDo not merge it.",
            "do not merge",
            "title",
        ),
        (
            "A Title That Says Do Not\nmerge it yet",
            "do not merge",
            "description",
        ),
    ];
    for (described, words, place) in marked {
        let held = asked_of(Some(true), "abc1234", false, &Ok(says(described)));
        assert_eq!(
            held,
            (
                Ok(Draft::Held(format!(
                    "#7 is a draft whose {place} says \"{words}\", so merge-net \
                     leaves it one and doesn't say it may merge; take those words out \
                     once it may, then ask merge-net ready again"
                ))),
                1
            ),
            "a draft whose description says it isn't to merge, wrapped, in emphasis, \
             in quotes or joined by dashes, is to be marked ready, or is held without \
             the words or which of its title and description holds them"
        );
    }
}

#[test]
fn a_draft_is_left_one_where_github_shows_another_head_gives_no_description_or_none_is_to_go() {
    let came = [
        asked_of(Some(true), "abc1234", false, &Err("gh: HTTP 502")),
        asked_of(Some(true), "def5678", false, &Ok(says("A Title\n"))),
        asked_of(Some(true), "abc1234", true, &Ok(says("A Title\n"))),
    ];
    let held = |said: &str, asked| (Ok(Draft::Held(said.to_owned())), asked);
    assert_eq!(
        came,
        [
            held(
                "#7 is a draft, and GitHub couldn't be asked what it holds, whether it \
                 was turned back or whether its description says it isn't to merge, so \
                 it is left one: gh: HTTP 502; ask merge-net ready again",
                1
            ),
            held(
                "#7 is a draft whose head on GitHub is def5678, not abc1234, the commit \
                 asked of, so merge-net leaves it one; if def5678 is a later push, ask \
                 merge-net ready of it from a tree that holds it, and if abc1234 is yet \
                 to be pushed, push it and ask merge-net ready again",
                0
            ),
            held(
                "#7 is a draft, which GitHub won't merge, and this ask leaves a draft \
                 one, as MERGE_NET_LEAVES_DRAFTS tells it to; mark it ready for review, \
                 then ask merge-net ready again",
                0
            ),
        ],
        "a draft GitHub didn't describe, one whose head there is another commit, or \
         one asked of by an asker that leaves drafts is to be marked ready, is held \
         without why, or had its description asked for nothing"
    );
}

#[test]
fn a_draft_turned_back_or_moved_since_it_was_listed_is_left_one_and_one_made_ready_is_no_draft() {
    let seen = [
        Seen {
            turned: Some("by octocat at 2026-12-08T08:00:00Z".to_owned()),
            ..says("A Title\n")
        },
        Seen {
            head: "def5678".to_owned(),
            ..says("A Title\n")
        },
        Seen {
            draft: false,
            ..says("do not merge")
        },
        // Turned back and since marked ready: GitHub still gives the
        // turn, as it did of a pull request read on 8 December.
        Seen {
            draft: false,
            turned: Some("by octocat at 2026-12-08T08:00:00Z".to_owned()),
            ..says("A Title\n")
        },
        // Marked ready and pushed to since it was listed.
        Seen {
            draft: false,
            head: "def5678".to_owned(),
            ..says("A Title\n")
        },
    ];
    let came = seen.map(|seen| asked_of(Some(true), "abc1234", false, &Ok(seen)));
    let held = |said: &str| (Ok(Draft::Held(said.to_owned())), 1);
    assert_eq!(
        came,
        [
            held(
                "#7 was turned back into a draft by octocat at 2026-12-08T08:00:00Z, \
                 which is how a person stops a change, so merge-net leaves it one and \
                 an ask to merge doesn't undo that; once whoever turned it back has \
                 marked it ready for review again, ask merge-net ready again"
            ),
            held(
                "#7 is a draft whose head on GitHub is def5678, not abc1234, the commit \
                 asked of, so merge-net leaves it one; if def5678 is a later push, ask \
                 merge-net ready of it from a tree that holds it, and if abc1234 is yet \
                 to be pushed, push it and ask merge-net ready again"
            ),
            (Ok(Draft::Ready(7)), 1),
            (Ok(Draft::Ready(7)), 1),
            (Ok(Draft::No), 1),
        ],
        "a draft someone turned back, or one pushed to since it was listed, is to be \
         marked ready; one marked ready since, turned back before or never, is still \
         taken for a draft; or one marked ready at another commit is taken for the \
         commit's"
    );
}

#[test]
fn a_pull_request_that_is_no_draft_is_asked_nothing_more_and_a_failure_is_kept_with_why() {
    let asks = Asks {
        commit: "0123456789abcdef",
        leaves: false,
        seen: &|_| Ok(says("A Title\n")),
    };
    assert_eq!(
        (
            asked_of(Some(false), "abc1234", true, &Ok(says("do not merge"))),
            asked_of(Some(false), "def5678", false, &Ok(says("A Title\n"))),
            as_draft(Ok(None), &asks),
        ),
        ((Ok(Draft::Ready(7)), 0), (Ok(Draft::No), 0), Ok(Draft::No)),
        "a pull request ready for review, or none, was taken for a draft or asked of, \
         the two read alike, or one ready at another commit was taken for the commit's"
    );
    let (unread, count) = asked_of(None, "abc1234", false, &Ok(says("A Title\n")));
    assert_eq!(
        (unread, count),
        (
            Err("GitHub's answer gave #7 no draft state that reads".to_owned()),
            0
        ),
        "a draft state that doesn't read passed as no draft, is to be marked ready, \
         or isn't said"
    );
    assert_eq!(
        as_draft(Err("gh api: HTTP 502".to_owned()), &asks),
        Err("gh api: HTTP 502".to_owned()),
        "GitHub failing to answer read as an answer, or dropped why"
    );
    assert_eq!(
        unasked("gh api: HTTP 502"),
        "GitHub couldn't be asked whether the head's pull request is a draft, so that \
         isn't said here; GitHub merges no draft all the same: gh api: HTTP 502",
        "a failure to ask as the head's steps are read isn't said as holding nothing"
    );
}

/// A head whose pull request reads as `says` when judged as a draft,
/// keeping that it was asked, and none of whose other steps is asked.
struct Again<'a> {
    says: &'a Result<Draft, &'a str>,
    did: &'a RefCell<Vec<String>>,
}

impl crate::ready::own::Own for Again<'_> {
    fn drafted(&self) -> Result<Draft, String> {
        self.did.borrow_mut().push("again".to_owned());
        self.says.clone().map_err(str::to_owned)
    }
    fn heard(&self) -> Result<crate::gated::Heard, String> {
        unreachable!("the lift asked what needs heard")
    }
    fn each_passed(&self, _: &crate::gated::Heard) -> crate::ready::passes::Tests {
        unreachable!("the lift asked whether the VM tests passed")
    }
    fn gated(&self) -> Result<(), String> {
        unreachable!("the lift asked whether the writers' gate passed")
    }
    fn addressed(&self) -> Result<(), String> {
        unreachable!("the lift asked what address the head's commits bear")
    }
    fn mark_macs(&self) {
        unreachable!("the lift marked the head for a Mac's checks")
    }
    fn tell(&self, _: &str) {
        unreachable!("the lift told through the head's own steps")
    }
}

/// What `then_with` answers for the draft `lift`, judged `again` by
/// the head's own reading as the yes is to be said, GitHub marking it
/// as `marked` says, with each thing done in turn.
fn then(
    lift: Lift,
    again: &Result<Draft, &str>,
    marked: Result<(), &str>,
) -> (ExitCode, Vec<String>) {
    let did = RefCell::new(Vec::new());
    let own = Again {
        says: again,
        did: &did,
    };
    let answer = lift.then_with(
        &own,
        &|number| {
            did.borrow_mut().push(format!("mark #{number}"));
            lifted(number, marked.map_err(str::to_owned))
        },
        &|said| did.borrow_mut().push(format!("tell: {said}")),
        &|_| {
            did.borrow_mut().push("yes".to_owned());
            ExitCode::SUCCESS
        },
    );
    (answer, did.into_inner())
}

/// `things`, owned.
fn did(things: &[&str]) -> Vec<String> {
    things.iter().map(|&thing| thing.to_owned()).collect()
}

#[test]
fn a_draft_is_marked_ready_as_the_yes_is_said_and_no_yes_is_said_where_it_isnt() {
    let came = [
        then(Lift(None), &Ok(Draft::Lifts(7)), Ok(())),
        then(Lift(Some(7)), &Ok(Draft::Lifts(7)), Ok(())),
        then(Lift(Some(7)), &Ok(Draft::Lifts(7)), Err("gh pr: HTTP 403")),
    ];
    assert_eq!(
        came,
        [
            (ExitCode::SUCCESS, did(&["yes"])),
            (
                ExitCode::SUCCESS,
                did(&[
                    "again",
                    "mark #7",
                    "tell: #7 was a draft, and merge-net marked it ready for review: an \
                     ask to merge it is its writer's word that it is finished",
                    "yes"
                ])
            ),
            (
                ExitCode::FAILURE,
                did(&[
                    "again",
                    "mark #7",
                    "tell: #7 is a draft, which GitHub won't merge, and it couldn't be \
                     marked ready for review: gh pr: HTTP 403; mark it ready, as \
                     review_offer ready does, then ask merge-net ready again"
                ])
            ),
        ],
        "a head with no draft wasn't told yes alone, a draft wasn't judged again, \
         marked ready and said so before its yes, or one GitHub didn't mark was told yes"
    );
}

#[test]
fn a_draft_is_judged_again_as_the_yes_is_said_and_one_no_longer_to_go_is_left_one() {
    let came = [
        then(Lift(Some(7)), &Ok(Draft::Ready(7)), Ok(())),
        then(
            Lift(Some(7)),
            &Ok(Draft::Held("held now".to_owned())),
            Ok(()),
        ),
        then(Lift(Some(7)), &Ok(Draft::Lifts(8)), Ok(())),
        then(Lift(Some(7)), &Err("HTTP 502"), Ok(())),
        then(Lift(Some(7)), &Ok(Draft::Ready(8)), Ok(())),
        then(Lift(Some(7)), &Ok(Draft::No), Ok(())),
    ];
    let moved = "tell: the commit asked of was #7's head and is now #8's, so neither is \
                 marked ready; ask merge-net ready again";
    assert_eq!(
        came,
        [
            (ExitCode::SUCCESS, did(&["again", "yes"])),
            (ExitCode::FAILURE, did(&["again", "tell: held now"])),
            (ExitCode::FAILURE, did(&["again", moved])),
            (
                ExitCode::FAILURE,
                did(&[
                    "again",
                    "tell: #7 is a draft, and it couldn't be read again before it was \
                     marked ready, so it is left one: HTTP 502; ask merge-net ready again"
                ])
            ),
            (ExitCode::FAILURE, did(&["again", moved])),
            (
                ExitCode::FAILURE,
                did(&[
                    "again",
                    "tell: #7 was a draft at the commit asked of, and no pull request is \
                     found at it now: it was pushed to or closed while this ask weighed, \
                     so it isn't marked ready and no yes is said; if it was pushed to, \
                     ask merge-net ready of the head it has now"
                ])
            ),
        ],
        "a draft marked ready by another hand while this weighed isn't told yes \
         unmarked, or one held, moved to another pull request, unread since, or no \
         longer found at the commit was marked ready or told yes"
    );
}

/// GitHub's answer for a pull request it says `pull` of.
fn answer(pull: &str) -> String {
    format!(r#"{{"data":{{"repository":{{"pullRequest":{pull}}}}}}}"#)
}

#[test]
fn what_github_says_of_a_pull_request_is_read_whole_or_not_at_all() {
    let turn = r#"{"createdAt":"2026-12-08T08:00:00Z","actor":{"login":"octocat"}}"#;
    let whole = |body: &str, turns: &str| {
        answer(&format!(
            r#"{{"title":"A Title","body":{body},"isDraft":true,"headRefOid":"abc1234",
            "timelineItems":{{"nodes":[{turns}]}}}}"#
        ))
    };
    let read = [
        seen(&whole(r#""what it does""#, "")),
        seen(&whole(r#""""#, turn)),
        seen(&whole(r#""""#, r#"{"createdAt":null,"actor":null}"#)),
    ];
    let turned = |turned: &str| Seen {
        turned: Some(turned.to_owned()),
        ..says("A Title\n")
    };
    assert_eq!(
        read,
        [
            Ok(says("A Title\nwhat it does")),
            Ok(turned("by octocat at 2026-12-08T08:00:00Z")),
            Ok(turned("by someone at a time GitHub didn't give")),
        ],
        "GitHub's answer isn't read as the title and body, the draft state, the head \
         and who last turned it back into a draft"
    );
    // Each lacks one part alone: a body GitHub gave as none is unread.
    let lacking = [
        r#"{"body":"","isDraft":true,"headRefOid":"a","timelineItems":{"nodes":[]}}"#,
        r#"{"title":"","isDraft":true,"headRefOid":"a","timelineItems":{"nodes":[]}}"#,
        r#"{"title":"","body":null,"isDraft":true,"headRefOid":"a","timelineItems":{"nodes":[]}}"#,
        r#"{"title":"","body":"","isDraft":"yes","headRefOid":"a","timelineItems":{"nodes":[]}}"#,
        r#"{"title":"","body":"","isDraft":true,"timelineItems":{"nodes":[]}}"#,
        r#"{"title":"","body":"","isDraft":true,"headRefOid":"a","timelineItems":{}}"#,
        "null",
    ];
    let every =
        r#"{"title":"","body":"","isDraft":true,"headRefOid":"a","timelineItems":{"nodes":[]}}"#;
    assert!(
        seen(&answer(every)).is_ok(),
        "an answer with every part, each empty, wasn't read, so the answers below \
         lack more than their one part"
    );
    for pull in lacking {
        let read = seen(&answer(pull));
        assert!(
            read.as_ref()
                .is_err_and(|why| why.starts_with("GitHub's answer lacked")),
            "an answer lacking a part was read as saying something: {pull}: {read:?}"
        );
    }
    let unread = seen("not json").expect_err("an answer that is no JSON was read");
    assert!(
        unread.starts_with("GitHub's answer couldn't be read: "),
        "an answer that is no JSON isn't said so: {unread}"
    );
}

#[test]
fn gh_is_asked_of_the_numbered_pull_request_in_one_query_and_to_mark_that_one_ready() {
    let view = view("o/r", 7).expect("a repository named by its owner and name");
    assert_eq!(
        (view, mark("o/r", "7").to_vec()),
        (
            vec![
                "api".to_owned(),
                "graphql".to_owned(),
                "-f".to_owned(),
                format!("query={SEEN}"),
                "-f".to_owned(),
                "owner=o".to_owned(),
                "-f".to_owned(),
                "name=r".to_owned(),
                "-F".to_owned(),
                "number=7".to_owned()
            ],
            vec!["pr", "ready", "7", "--repo", "o/r"]
        ),
        "gh isn't asked of the numbered pull request of the repository, or to mark \
         that one ready"
    );
    for part in [
        "pullRequest(number: $number)",
        "title body isDraft headRefOid",
        "timelineItems(itemTypes: [CONVERT_TO_DRAFT_EVENT], last: 1)",
        "... on ConvertToDraftEvent { createdAt actor { login } }",
    ] {
        assert!(
            SEEN.contains(part),
            "the query doesn't ask for {part}: {SEEN}"
        );
    }
    let nowhere = super::view("nowhere", 7).expect_err("no repository was asked of");
    assert_eq!(
        nowhere, "origin names no repository of GitHub's: nowhere",
        "an origin that names no repository of GitHub's isn't said so"
    );
}
