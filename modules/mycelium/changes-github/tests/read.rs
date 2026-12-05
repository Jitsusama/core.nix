//! Readings made against a stand-in GitHub that answers each query from
//! what it was told to and keeps what it was asked: what is said of each
//! wanted unit, what is refused, and how a reading ends. What is asked
//! after of a repository's changes no longer shown is in after.rs.

mod common;

use changes_github::ending::ending;
use changes_github::open::{Kept, Open};
use changes_github::read::{Ended, Reading};
use serde_json::{Value, json};

use common::{GitHub, TERN, holds, node, refused};

#[test]
fn a_change_says_its_own_line_and_a_repository_a_line_each_change_open_in_it() {
    let mut github = GitHub::answering(vec![Ok(json!({"data": {
        "u0": {"pullRequest": node(3, "MERGED")},
        "u1": {"pullRequests": {"nodes": [node(13, "OPEN"), node(12, "OPEN")]}},
    }}))]);
    let mut open = Open::default();

    let reading = github.read(&["changes/github.com/jsama/skiff/3", TERN], &mut open);

    assert_eq!(
        reading,
        Reading {
            lines: vec![
                holds("changes/github.com/jsama/skiff/3", "merged", true),
                holds("changes/github.com/jsama/tern/13", "open", false),
                holds("changes/github.com/jsama/tern/12", "open", false),
            ],
            answered: 2,
            refused: 0,
            unasked: None,
        }
    );
    assert_eq!(github.asked.len(), 1, "both units went in one query");
    assert!(
        github.asked[0].contains("u0: repository(owner: \"jsama\", name: \"skiff\")"),
        "{}",
        github.asked[0]
    );
    assert_eq!(open.of(TERN), [12, 13].into());
}

#[test]
fn a_unit_github_can_t_answer_is_refused_and_the_others_still_read() {
    let mut github = GitHub::answering(vec![Ok(json!({
        "data": {
            "u0": null,
            "u1": {"pullRequest": null},
            "u2": {"pullRequest": node(4, "OPEN")},
            // GitHub answers what it erred on as nothing, which read as
            // it stands would say the change is in no queue.
            "u3": {"pullRequest": {"number": 5, "state": "OPEN", "mergeQueueEntry": null}},
            "u4": null,
        },
        "errors": [
            {"type": "NOT_FOUND", "path": ["u0"], "message": "Could not resolve to a Repository"},
            {"type": "NOT_FOUND", "path": ["u1", "pullRequest"], "message": "no PullRequest"},
            {"type": "FORBIDDEN", "path": ["u3", "pullRequest", "mergeQueueEntry"]},
            {"type": "a secret word", "path": ["u4"]},
        ],
    }))]);
    let mut open = Open::default();
    open.add("changes/github.com/jsama/gone", [1]);

    let reading = github.read(
        &[
            "changes/github.com/crew",
            "changes/github.com/jsama/gone",
            "changes/github.com/jsama/skiff/9",
            "changes/github.com/jsama/tern/4",
            "changes/github.com/jsama/tern/5",
            "changes/github.com/jsama/yawl/1",
        ],
        &mut open,
    );

    assert_eq!(
        reading.lines,
        [
            refused("changes/github.com/crew", "too many beneath it"),
            refused(
                "changes/github.com/jsama/gone",
                "not there, or not readable here"
            ),
            refused(
                "changes/github.com/jsama/skiff/9",
                "not there, or not readable here"
            ),
            holds("changes/github.com/jsama/tern/4", "open", false),
            holds("changes/github.com/jsama/tern/5", "open", false),
            refused(
                "changes/github.com/jsama/yawl/1",
                "GitHub answered an error of no kind"
            ),
        ]
    );
    assert_eq!(
        (reading.answered, reading.refused, &reading.unasked),
        (2, 4, &None),
        "an error on one field of a change leaves that field unsaid"
    );
    assert_eq!(
        open,
        Open::default(),
        "a repository that isn't there keeps no marks"
    );
}

#[test]
fn what_github_errs_on_within_a_change_is_left_unsaid_and_the_rest_of_it_said() {
    let change = |number: u64| {
        json!({
            "number": number, "state": "OPEN", "reviewDecision": null,
            "reviewRequests": {"totalCount": 0}, "mergeQueueEntry": null,
            "commits": {"nodes": [{"commit": {"statusCheckRollup": null}}]},
        })
    };
    let rollup = ["commits", "nodes", "0", "commit", "statusCheckRollup"];
    let mut within = vec![json!("u0"), json!("pullRequests"), json!("nodes"), json!(1)];
    within.extend(rollup.iter().map(|name| match name.parse::<u64>() {
        Ok(place) => json!(place),
        Err(_) => json!(name),
    }));
    let mut github = GitHub::answering(vec![Ok(json!({
        "data": {
            "u0": {"pullRequests": {"nodes": [change(13), change(12)]}},
            "u1": {"pullRequest": change(4)},
        },
        "errors": [
            {"type": "FORBIDDEN", "path": within},
            {"type": "FORBIDDEN", "path": ["u1", "pullRequest", "reviewDecision"]},
            {"type": "FORBIDDEN", "path": ["u1", "pullRequest", "mergeQueueEntry", "state"]},
        ],
    }))]);
    let mut open = Open::default();

    let reading = github.read(&[TERN, "changes/github.com/jsama/yawl/4"], &mut open);

    let whole = json!({
        "state": "open", "review": "none", "queue": "none",
        "checks": "none", "passing": 0, "failing": 0, "pending": 0,
    });
    assert_eq!(
        reading.lines,
        [
            json!({"unit": "changes/github.com/jsama/tern/13", "fields": whole, "ends": false}),
            json!({
                "unit": "changes/github.com/jsama/tern/12",
                "fields": {"state": "open", "review": "none", "queue": "none"},
                "ends": false,
            }),
            json!({
                "unit": "changes/github.com/jsama/yawl/4",
                "fields": {
                    "state": "open", "checks": "none", "passing": 0, "failing": 0, "pending": 0,
                },
                "ends": false,
            }),
        ],
        "no checks, review or queue is said where GitHub erred on them"
    );
    assert_eq!((reading.answered, reading.refused), (2, 0));
}

#[test]
fn a_change_wanted_beside_its_repository_is_asked_by_number_and_said_once() {
    let mut github = GitHub::answering(vec![Ok(json!({"data": {
        "u0": {"pullRequests": {"nodes": [node(12, "OPEN")]}},
        "u1": {"pullRequest": node(12, "OPEN")},
        "u2": {"pullRequest": node(7, "MERGED")},
    }}))]);
    let mut open = Open::default();
    let wanted = [
        "changes/github.com/jsama/tern/7",
        TERN,
        "changes/github.com/jsama/tern/12",
        TERN,
    ];

    let reading = github.read(&wanted, &mut open);

    assert_eq!(
        reading.lines,
        [
            holds("changes/github.com/jsama/tern/12", "open", false),
            holds("changes/github.com/jsama/tern/7", "merged", true),
        ],
        "one that ended before any reading is heard of by its number"
    );
    assert_eq!((reading.answered, reading.refused), (3, 0));
    assert_eq!(github.asked.len(), 1, "each unit once, in one query");
    assert_eq!(open.of(TERN), [12].into());
}

#[test]
fn a_repository_github_refuses_leaves_a_change_of_it_wanted_by_number_read() {
    let mut github = GitHub::answering(vec![Ok(json!({
        "data": {"u0": null, "u1": {"pullRequest": node(12, "OPEN")}},
        "errors": [{"type": "FORBIDDEN", "path": ["u0"]}],
    }))]);

    let reading = github.read(
        &[TERN, "changes/github.com/jsama/tern/12"],
        &mut Open::default(),
    );

    assert_eq!(
        reading.lines,
        [
            refused(TERN, "GitHub answered FORBIDDEN"),
            holds("changes/github.com/jsama/tern/12", "open", false),
        ]
    );
    assert_eq!((reading.answered, reading.refused), (1, 1));
}

#[test]
fn a_reading_ends_as_what_it_read_says() {
    let reading = |answered, refused, unasked: Option<&str>| Reading {
        lines: Vec::new(),
        answered,
        refused,
        unasked: unasked.map(str::to_owned),
    };
    for (reading, unread, ended) in [
        (reading(2, 0, None), 0, Ended::Whole),
        (reading(0, 0, None), 0, Ended::Whole),
        (reading(2, 1, None), 0, Ended::Short),
        (reading(2, 0, None), 1, Ended::Short),
        (reading(0, 3, Some("timed out")), 0, Ended::Unasked),
        // What GitHub did answer is still to be taken, so a reading cut
        // short never ends as one that couldn't ask.
        (reading(1, 2, Some("timed out")), 0, Ended::Short),
        // Nor well, where only the asking after was cut.
        (reading(1, 0, Some("timed out")), 0, Ended::Short),
    ] {
        assert_eq!(reading.ended(unread), ended, "{reading:?}, {unread} unread");
    }
}

/// How the program ends after `reading`: its exit code, why, and what
/// it says to try.
fn ends(reading: &Reading, unread: usize, reached: bool) -> (u8, String, Option<String>) {
    match ending(reading, unread, reached) {
        Ok(()) => (0, String::new(), None),
        Err(failure) => {
            let said = failure.json(false);
            let text = |held: &Value| held.as_str().map(str::to_owned);
            (
                failure.code(),
                text(&said["why"]).unwrap_or_default(),
                text(&said["try"]),
            )
        }
    }
}

#[test]
fn a_reading_cut_short_ends_failed_with_why_and_one_unanswered_as_unavailable() {
    let listing = || Ok(json!({"data": {"u0": {"pullRequests": {"nodes": [node(13, "OPEN")]}}}}));
    let slow = || Err("GitHub didn't answer in the reading's time".to_owned());
    let mut open = Open::default();
    open.add(TERN, [12, 13]);

    let whole = GitHub::answering(vec![listing()]).read(&[TERN], &mut Open::default());
    assert_eq!(ends(&whole, 0, true), (0, String::new(), None));
    assert_eq!(
        ends(&whole, 1, true),
        (1, "0 refused, 1 lines naming no unit".to_owned(), None)
    );

    // Cut short in asking after 12, with 13 said: the reader takes the
    // lines of a program that ended 1, and none of one that ended 69.
    let cut = GitHub::answering(vec![listing(), slow()]).read(&[TERN], &mut open);
    assert_eq!(cut.lines.len(), 1, "13 was said");
    let why = "0 refused, 0 lines naming no unit, \
               since GitHub didn't answer in the reading's time";
    assert_eq!(ends(&cut, 0, true), (1, why.to_owned(), None));

    // GitHub answered nothing: unavailable, and only a broker that gave
    // no token is where to look.
    let none = GitHub::answering(vec![slow()]).read(&[TERN], &mut open);
    let why = "GitHub didn't answer in the reading's time".to_owned();
    assert_eq!(ends(&none, 0, true), (69, why.clone(), None));
    let broker = "systemctl --user status github-broker.socket".to_owned();
    assert_eq!(ends(&none, 0, false), (69, why, Some(broker)));
}

#[test]
fn once_github_can_t_be_asked_it_isn_t_asked_again_and_what_was_open_is_kept() {
    let wanted: Vec<String> = (1..=11)
        .map(|at| format!("changes/github.com/jsama/r{at}"))
        .collect();
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let mut open = Open::default();
    open.add("changes/github.com/jsama/r1", [7]);
    let mut github = GitHub::answering(vec![Err("can't reach GitHub".to_owned())]);

    let reading = github.read(&wanted, &mut open);

    assert_eq!(github.asked.len(), 1, "the second query was never sent");
    assert_eq!((reading.answered, reading.refused), (0, 11));
    assert_eq!(reading.unasked.as_deref(), Some("can't reach GitHub"));
    assert_eq!(
        reading.lines[0],
        refused("changes/github.com/jsama/r1", "GitHub couldn't be asked")
    );
    assert_eq!(open.of("changes/github.com/jsama/r1"), [7].into());
}

#[test]
fn an_answer_with_no_data_says_only_the_kind_of_github_s_error() {
    let mut github = GitHub::answering(vec![Ok(json!({
        "data": null,
        "errors": [{"type": "RATE_LIMITED", "message": "API rate limit exceeded for 1234"}],
    }))]);

    let reading = github.read(&["changes/github.com/jsama/tern/4"], &mut Open::default());

    assert_eq!(
        reading.unasked.as_deref(),
        Some("GitHub answered no data, but RATE_LIMITED")
    );
    assert_eq!(reading.refused, 1);
}

#[test]
fn a_change_its_repository_answered_isn_t_refused_where_its_number_couldn_t_be_read() {
    let mut github = GitHub::answering(vec![Ok(json!({
        "data": {
            "u0": {"pullRequests": {"nodes": [node(12, "OPEN")]}},
            "u1": {"pullRequest": null},
        },
        "errors": [{"type": "FORBIDDEN", "path": ["u1", "pullRequest"]}],
    }))]);

    let reading = github.read(
        &["changes/github.com/jsama/tern/12", TERN],
        &mut Open::default(),
    );

    assert_eq!(
        reading.lines,
        [holds("changes/github.com/jsama/tern/12", "open", false)]
    );
    assert_eq!((reading.answered, reading.refused), (2, 0));
}

#[test]
fn a_repository_refused_for_a_reading_keeps_what_was_open_in_it() {
    let mut open = Open::default();
    open.add(TERN, [12]);
    open.ended(TERN, 11, 2);
    let mut github = GitHub::answering(vec![Ok(json!({
        "data": {"u0": null},
        "errors": [{"type": "FORBIDDEN", "path": ["u0"]}],
    }))]);

    let reading = github.read(&[TERN], &mut open);

    assert_eq!(reading.lines, [refused(TERN, "GitHub answered FORBIDDEN")]);
    assert_eq!(
        open.kept(TERN),
        Kept {
            open: [12].into(),
            ended: [(11, 2)].into(),
            ..Kept::default()
        },
        "a change that ends meanwhile is still asked after"
    );
}

#[test]
fn a_repository_github_goes_on_refusing_keeps_what_was_open_in_it() {
    let mut open = Open::default();
    open.add(TERN, [12]);
    let was = open.clone();

    // It is still wanted, so nothing counts the readings: what is kept
    // holds no count of them, however many there are.
    for reading in 1..=3 {
        let mut github = GitHub::answering(vec![Ok(json!({
            "data": {"u0": null},
            "errors": [{"type": "FORBIDDEN", "path": ["u0"]}],
        }))]);
        github.read(&[TERN], &mut open);
        assert_eq!(open, was, "after {reading} readings refused");
    }
}

#[test]
fn a_repository_left_out_of_a_reading_keeps_what_was_open_in_it() {
    let mut open = Open::default();
    open.add(TERN, [12]);
    let mut github = GitHub::answering(vec![Ok(json!({"data": {
        "u0": {"pullRequest": node(3, "OPEN")},
    }}))]);

    github.read(&["changes/github.com/jsama/skiff/3"], &mut open);

    assert_eq!(
        open.kept(TERN),
        Kept {
            open: [12].into(),
            unread: 1,
            ..Kept::default()
        },
        "a realm slow to say what it wants costs no ending"
    );
}

#[test]
fn a_second_query_answers_its_own_units() {
    let wanted: Vec<String> = (1..=11)
        .map(|at| format!("changes/github.com/jsama/r{at:02}/7"))
        .collect();
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let first: serde_json::Map<String, Value> = (0..10)
        .map(|at| (format!("u{at}"), json!({"pullRequest": node(7, "OPEN")})))
        .collect();
    let mut github = GitHub::answering(vec![
        Ok(json!({"data": first})),
        Ok(json!({"data": {"u0": {"pullRequest": node(7, "MERGED")}}})),
    ]);

    let reading = github.read(&wanted, &mut Open::default());

    assert_eq!((reading.answered, reading.refused), (11, 0));
    assert_eq!(
        reading.lines[10],
        holds("changes/github.com/jsama/r11/7", "merged", true)
    );
}
