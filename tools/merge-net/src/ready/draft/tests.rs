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
        "A Title\nthe rogers' wips, a swipe, and Tom's work in progressive steps",
    ];
    let lifts: Vec<_> = unmarked
        .iter()
        .map(|described| asked_of(Some(true), "abc1234", false, &Ok(says(described))))
        .collect();
    assert_eq!(
        lifts,
        vec![(Ok(Draft::Lifts(7)), 1); 4],
        "a draft asked to merge isn't to be marked ready once its description was \
         read, or words that only hold the mark's letters held it"
    );
    let marked = [
        ("DO NOT MERGE: a spike\n", "do not merge"),
        ("A Title\nPlease don't merge until Friday.", "don't merge"),
        ("A Title\nDon\u{2019}t Merge", "don't merge"),
        ("A Title\ndont merge", "dont merge"),
        ("A Title\nnot to merge yet", "not to merge"),
        ("A Title\nIt is not to be merged.", "not to be merged"),
        ("A Title\nthis is **do not**\nmerge", "do not merge"),
        ("do-not-merge: a spike", "do not merge"),
        ("A Title\nDo\tnot  merge", "do not merge"),
        ("A Title\nends: do not merge", "do not merge"),
        ("A Title\n'do not merge'", "do not merge"),
        ("A Title\n\u{2018}Do not merge\u{2019}", "do not merge"),
        ("A Title\n\"don't merge\"", "don't merge"),
        ("A Title\nDo not land this yet", "do not land"),
        ("A Title\n'don't land'", "don't land"),
        ("A Title\nIt is not to land.", "not to land"),
        ("WIP: a spike\n", "wip"),
        ("A Title\nA work-in-progress.", "work in progress"),
    ];
    for (described, words) in marked {
        let held = asked_of(Some(true), "abc1234", false, &Ok(says(described)));
        assert_eq!(
            held,
            (
                Ok(Draft::Held(format!(
                    "#7 is a draft whose description says \"{words}\", so merge-net \
                     leaves it one and doesn't say it may merge; take those words out \
                     once it may, then ask merge-net ready again"
                ))),
                1
            ),
            "a draft whose description says it isn't to merge, wrapped, in emphasis, \
             in quotes or joined by dashes, is to be marked ready, or is held without \
             the words"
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
                "#7 is a draft, and GitHub couldn't be asked whether its description \
                 says it isn't to merge, so it is left one: gh: HTTP 502; ask \
                 merge-net ready again",
                1
            ),
            held(
                "#7 is a draft whose head on GitHub is def5678, not abc1234, the commit \
                 asked of, so merge-net leaves it one; once GitHub shows abc1234 as its \
                 head, ask merge-net ready again",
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
fn a_draft_turned_back_or_moved_since_it_was_listed_is_left_one_and_one_made_ready_is_none() {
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
    ];
    let came = seen.map(|seen| asked_of(Some(true), "abc1234", false, &Ok(seen)));
    let held = |said: &str| (Ok(Draft::Held(said.to_owned())), 1);
    assert_eq!(
        came,
        [
            held(
                "#7 was turned back into a draft by octocat at 2026-12-08T08:00:00Z, \
                 which stops it until it is marked ready for review again, so merge-net \
                 leaves it one; once whoever turned it back marks it ready, ask \
                 merge-net ready again"
            ),
            held(
                "#7 is a draft whose head on GitHub is def5678, not abc1234, the commit \
                 asked of, so merge-net leaves it one; once GitHub shows abc1234 as its \
                 head, ask merge-net ready again"
            ),
            (Ok(Draft::No), 1),
        ],
        "a draft someone turned back, or one pushed to since it was listed, is to be \
         marked ready, or one marked ready since is still taken for a draft"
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
            as_draft(Ok(None), &asks),
        ),
        ((Ok(Draft::No), 0), Ok(Draft::No)),
        "a pull request ready for review, or none, was taken for a draft or asked of"
    );
    let (unread, count) = asked_of(None, "abc1234", false, &Ok(says("A Title\n")));
    assert!(
        count == 0
            && unread.as_ref().is_err_and(|said| {
                said.contains("GitHub couldn't be asked whether abc1234's pull request is a draft")
                    && said.ends_with("GitHub's answer gave #7 no draft state that reads")
            }),
        "a draft state that doesn't read passed as no draft, is to be marked ready, \
         or isn't said: {unread:?}"
    );
    let unasked = as_draft(Err("gh api: HTTP 502".to_owned()), &asks)
        .expect_err("GitHub failing to answer read as an answer");
    assert!(
        unasked.contains("couldn't be asked whether 0123456789ab's pull request is a draft")
            && unasked.ends_with(": gh api: HTTP 502"),
        "a failure to ask doesn't name the commit, or drops why: {unasked}"
    );
}

/// What `then_with` answers for the draft `lift`, judged `again`
/// as the yes is to be said, GitHub marking it as `marked` says,
/// with each thing done in turn.
fn then(
    lift: Lift,
    again: &Result<Draft, &str>,
    marked: Result<(), &str>,
) -> (ExitCode, Vec<String>) {
    let did = RefCell::new(Vec::new());
    let answer = lift.then_with(
        &|| {
            did.borrow_mut().push("again".to_owned());
            again.clone().map_err(str::to_owned)
        },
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
        then(Lift(Some(7)), &Ok(Draft::No), Ok(())),
        then(
            Lift(Some(7)),
            &Ok(Draft::Held("held now".to_owned())),
            Ok(()),
        ),
        then(Lift(Some(7)), &Ok(Draft::Lifts(8)), Ok(())),
        then(Lift(Some(7)), &Err("HTTP 502"), Ok(())),
    ];
    assert_eq!(
        came,
        [
            (ExitCode::SUCCESS, did(&["again", "yes"])),
            (ExitCode::FAILURE, did(&["again", "tell: held now"])),
            (
                ExitCode::FAILURE,
                did(&[
                    "again",
                    "tell: the commit asked of was #7's head and is now #8's, so \
                     neither is marked ready; ask merge-net ready again"
                ])
            ),
            (
                ExitCode::FAILURE,
                did(&[
                    "again",
                    "tell: #7 is a draft, and it couldn't be read again before it was \
                     marked ready, so it is left one: HTTP 502; ask merge-net ready again"
                ])
            ),
        ],
        "a draft marked ready by another hand while this weighed isn't told yes \
         unmarked, or one held, moved to another pull request or unread since was \
         marked ready or told yes"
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
        seen(&whole("null", turn)),
        seen(&whole("null", r#"{"createdAt":null,"actor":null}"#)),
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
    let lacking = [
        r#"{"body":"","isDraft":true,"headRefOid":"a","timelineItems":{"nodes":[]}}"#,
        r#"{"title":"","isDraft":"yes","headRefOid":"a","timelineItems":{"nodes":[]}}"#,
        r#"{"title":"","isDraft":true,"timelineItems":{"nodes":[]}}"#,
        r#"{"title":"","isDraft":true,"headRefOid":"a","timelineItems":{}}"#,
        "null",
    ];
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
