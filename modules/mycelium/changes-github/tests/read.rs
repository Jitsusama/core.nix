//! Readings made against a stand-in GitHub that answers each query from
//! what it was told to and keeps what it was asked.

use std::collections::BTreeMap;

use changes_github::ending::ending;
use changes_github::open::{Kept, Open, SAID_ENDED};
use changes_github::read::{Ended, Reading, read};
use sense_reader::line::Line;
use sense_reader::unit::Unit;
use serde_json::{Value, json};

const TERN: &str = "changes/github.com/jsama/tern";

fn units(said: &[&str]) -> Vec<Unit> {
    said.iter()
        .map(|said| Unit::parse(said).unwrap_or_else(|| panic!("{said} is a unit")))
        .collect()
}

/// A change as GitHub answers one, standing at `state`.
fn node(number: u64, state: &str) -> Value {
    json!({"number": number, "state": state})
}

/// A stand-in GitHub: its answers, in the order it gives them, and each
/// query it was asked.
struct GitHub {
    answers: Vec<Result<Value, String>>,
    asked: Vec<String>,
}

impl GitHub {
    fn answering(answers: Vec<Result<Value, String>>) -> Self {
        Self {
            answers: answers.into_iter().rev().collect(),
            asked: Vec::new(),
        }
    }

    fn read(&mut self, wanted: &[&str], open: &mut Open) -> Reading {
        let mut ask = |query: &str| {
            self.asked.push(query.to_owned());
            self.answers.pop().expect("an answer for each query")
        };
        let reading = read(units(wanted), open, &mut ask);
        // Whatever a case is of, each line is one the reader takes.
        for line in &reading.lines {
            assert!(
                Line::parse(&line.to_string()).is_some(),
                "sense-reader would take nothing of {line}"
            );
        }
        reading
    }
}

fn holds(unit: &str, state: &str, ends: bool) -> Value {
    json!({"unit": unit, "fields": {"state": state}, "ends": ends})
}

fn refused(unit: &str, why: &str) -> Value {
    json!({"unit": unit, "refused": why})
}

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

/// GitHub's answers to one reading of TERN with 13 alone open and 12
/// and 11 asked after by number.
fn thirteen_open_twelve_merged_eleven_closed() -> Vec<Result<Value, String>> {
    vec![
        Ok(json!({"data": {"u0": {"pullRequests": {"nodes": [node(13, "OPEN")]}}}})),
        Ok(json!({"data": {
            "u0": {"pullRequest": node(12, "MERGED")},
            "u1": {"pullRequest": node(11, "CLOSED")},
        }})),
    ]
}

#[test]
fn a_change_no_longer_open_in_its_repository_is_said_ended_in_a_few_readings() {
    let mut open = Open::default();
    open.add(TERN, [11, 12, 13]);
    assert_eq!(SAID_ENDED, 3, "the readings below are that many");

    for more in [2, 1, 0] {
        let mut github = GitHub::answering(thirteen_open_twelve_merged_eleven_closed());
        let reading = github.read(&[TERN], &mut open);

        assert_eq!(
            reading.lines,
            [
                holds("changes/github.com/jsama/tern/13", "open", false),
                holds("changes/github.com/jsama/tern/12", "merged", true),
                holds("changes/github.com/jsama/tern/11", "closed", true),
            ],
            "with {more} readings more to say them in"
        );
        assert_eq!((reading.answered, reading.refused), (1, 0));
        assert!(
            github.asked[1].contains("pullRequest(number: 12)"),
            "{}",
            github.asked[1]
        );
        let ended: BTreeMap<u64, u8> = [(11, more), (12, more)]
            .into_iter()
            .filter(|(_, more)| *more > 0)
            .collect();
        assert_eq!(
            open.kept(TERN),
            Kept {
                open: [13].into(),
                ended,
                ..Kept::default()
            },
            "a node that missed a reading hears the next, {more} more"
        );
    }

    let mut github = GitHub::answering(vec![Ok(
        json!({"data": {"u0": {"pullRequests": {"nodes": [node(13, "OPEN")]}}}}),
    )]);
    github.read(&[TERN], &mut open);
    assert_eq!(
        github.asked.len(),
        1,
        "they were said three times, so nothing more is asked"
    );
}

#[test]
fn a_change_asked_after_and_found_still_open_stays_kept_until_it_ends() {
    // More changes are open than a reading shows, so 12 fell out of the
    // ones shown though it is open still.
    let mut open = Open::default();
    open.add(TERN, [12, 13]);
    let shown = || Ok(json!({"data": {"u0": {"pullRequests": {"nodes": [node(13, "OPEN")]}}}}));
    let mut github = GitHub::answering(vec![
        shown(),
        Ok(json!({"data": {"u0": {"pullRequest": node(12, "OPEN")}}})),
    ]);

    let reading = github.read(&[TERN], &mut open);

    assert_eq!(
        reading.lines,
        [
            holds("changes/github.com/jsama/tern/13", "open", false),
            holds("changes/github.com/jsama/tern/12", "open", false),
        ]
    );
    assert_eq!(open.of(TERN), [12, 13].into(), "12 is still watched");

    let mut github = GitHub::answering(vec![
        shown(),
        Ok(json!({"data": {"u0": {"pullRequest": node(12, "MERGED")}}})),
    ]);
    let reading = github.read(&[TERN], &mut open);
    assert_eq!(
        reading.lines[1],
        holds("changes/github.com/jsama/tern/12", "merged", true),
        "so its merge is heard"
    );
    assert_eq!(open.of(TERN), [13].into());
}

#[test]
fn an_ended_change_open_again_is_said_as_open_and_asked_after_no_more() {
    let mut open = Open::default();
    open.add(TERN, [13]);
    open.ended(TERN, 12, 2);
    let mut github = GitHub::answering(vec![Ok(json!({"data": {"u0": {"pullRequests": {
        "nodes": [node(13, "OPEN"), node(12, "OPEN")],
    }}}}))]);

    let reading = github.read(&[TERN], &mut open);

    assert_eq!(reading.lines.len(), 2);
    assert_eq!(
        github.asked.len(),
        1,
        "12 is shown open, so not asked after"
    );
    assert_eq!(
        open.kept(TERN),
        Kept {
            open: [12, 13].into(),
            ..Kept::default()
        }
    );
}

#[test]
fn more_ended_changes_than_a_reading_asks_after_wait_for_the_next() {
    let mut open = Open::default();
    open.add(TERN, 1..=51);
    let mut answers = vec![Ok(json!({"data": {"u0": {"pullRequests": {"nodes": []}}}}))];
    // The fifty newest are asked after, ten to a query, each query's
    // aliases counted from u0.
    let newest: Vec<u64> = (2..=51).rev().collect();
    for some in newest.chunks(10) {
        let data: serde_json::Map<String, Value> = some
            .iter()
            .enumerate()
            .map(|(at, number)| {
                (
                    format!("u{at}"),
                    json!({"pullRequest": node(*number, "MERGED")}),
                )
            })
            .collect();
        answers.push(Ok(json!({"data": data})));
    }
    let mut github = GitHub::answering(answers);

    let reading = github.read(&[TERN], &mut open);

    assert_eq!(
        github.asked.len(),
        6,
        "the open ones, then five queries of ten"
    );
    assert_eq!(reading.lines.len(), 50);
    assert_eq!(
        reading.lines[10],
        holds("changes/github.com/jsama/tern/41", "merged", true),
        "the second query's first answer is its first unit's"
    );
    assert!(
        github.asked[2]
            .contains("u0: repository(owner: \"jsama\", name: \"tern\") { pullRequest(number: 41)"),
        "{}",
        github.asked[2]
    );
    assert_eq!(open.of(TERN), [1].into(), "the oldest waits for the next");
    assert_eq!(open.kept(TERN).ended.len(), 50);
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

/// GitHub's answers to changes asked after by number, ten to a query,
/// each standing as `state` says of its number.
fn by_number(numbers: &[u64], state: impl Fn(u64) -> &'static str) -> Vec<Result<Value, String>> {
    let answer = |some: &[u64]| {
        let asked = some.iter().enumerate();
        let data: serde_json::Map<String, Value> = asked
            .map(|(at, number)| {
                let change = node(*number, state(*number));
                (format!("u{at}"), json!({"pullRequest": change}))
            })
            .collect();
        Ok(json!({"data": data}))
    };
    numbers.chunks(10).map(answer).collect()
}

/// The numbers `queries` asked after, in the order they were asked.
fn asked_after(queries: &[String]) -> Vec<u64> {
    let numbers = queries
        .iter()
        .flat_map(|query| query.split("pullRequest(number: ").skip(1));
    numbers
        .map(|rest| {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().expect("a number")
        })
        .collect()
}

#[test]
fn more_open_changes_than_a_reading_asks_after_take_turns() {
    let mut open = Open::default();
    open.add(TERN, 1..=60);
    let nothing_shown = || Ok(json!({"data": {"u0": {"pullRequests": {"nodes": []}}}}));
    // The newest fifty, then on from where that stopped and round again.
    let first: Vec<u64> = (11..=60).rev().collect();
    let second: Vec<u64> = (1..=10).rev().chain((21..=60).rev()).collect();
    for (turn, reached) in [(first, 11), (second, 21)] {
        let mut answers = vec![nothing_shown()];
        answers.extend(by_number(&turn, |_| "OPEN"));
        let mut github = GitHub::answering(answers);

        github.read(&[TERN], &mut open);

        assert_eq!(asked_after(&github.asked), turn);
        assert_eq!(open.of(TERN), (1..=60).collect(), "each is still kept");
        assert_eq!(open.kept(TERN).reached, Some(reached));
    }
}

#[test]
fn a_change_said_ended_is_asked_after_before_the_open_ones_and_leaves_in_time() {
    let mut open = Open::default();
    open.add(TERN, 1..=50);
    open.ended(TERN, 60, 2);
    let turn: Vec<u64> = std::iter::once(60).chain((2..=50).rev()).collect();
    let mut answers = vec![Ok(json!({"data": {"u0": {"pullRequests": {"nodes": []}}}}))];
    answers.extend(by_number(&turn, |number| {
        if number == 60 { "MERGED" } else { "OPEN" }
    }));
    let mut github = GitHub::answering(answers);

    let reading = github.read(&[TERN], &mut open);

    assert_eq!(asked_after(&github.asked), turn);
    assert_eq!(
        reading.lines[0],
        holds("changes/github.com/jsama/tern/60", "merged", true)
    );
    assert_eq!(
        open.kept(TERN),
        Kept {
            open: (1..=50).collect(),
            ended: [(60, 1)].into(),
            unread: 0,
            reached: Some(2),
        },
        "it is said in one reading more, and the oldest open one is next"
    );
}

#[test]
fn a_reading_cut_short_goes_on_from_the_last_change_it_asked_after() {
    let mut open = Open::default();
    open.add(TERN, 1..=60);
    let nothing_shown = || Ok(json!({"data": {"u0": {"pullRequests": {"nodes": []}}}}));
    // GitHub answers the newest ten and then can't be asked.
    let answered: Vec<u64> = (51..=60).rev().collect();
    let mut answers = vec![nothing_shown()];
    answers.extend(by_number(&answered, |_| "OPEN"));
    answers.push(Err("can't reach GitHub".to_owned()));
    let mut github = GitHub::answering(answers);

    let reading = github.read(&[TERN], &mut open);

    assert_eq!((reading.answered, reading.refused), (1, 0));
    assert_eq!(open.of(TERN), (1..=60).collect(), "each is still kept");
    assert_eq!(
        open.kept(TERN).reached,
        Some(51),
        "the forty it meant to ask after and couldn't haven't had their turn"
    );

    let next: Vec<u64> = (1..=50).rev().collect();
    let mut answers = vec![nothing_shown()];
    answers.extend(by_number(&next, |_| "OPEN"));
    let mut github = GitHub::answering(answers);

    github.read(&[TERN], &mut open);

    assert_eq!(asked_after(&github.asked), next);
}

#[test]
fn a_kept_change_wanted_by_its_own_unit_too_is_asked_once_and_kept_as_it_was() {
    let mut open = Open::default();
    open.add(TERN, [12]);
    open.ended(TERN, 11, 2);
    let was = open.clone();
    let wanted = [
        TERN,
        "changes/github.com/jsama/tern/11",
        "changes/github.com/jsama/tern/12",
    ];
    let mut github = GitHub::answering(vec![Ok(json!({"data": {
        "u0": {"pullRequests": {"nodes": []}},
        "u1": {"pullRequest": node(11, "MERGED")},
        "u2": {"pullRequest": node(12, "OPEN")},
    }}))]);

    let reading = github.read(&wanted, &mut open);

    assert_eq!(
        reading.lines,
        [
            holds("changes/github.com/jsama/tern/11", "merged", true),
            holds("changes/github.com/jsama/tern/12", "open", false),
        ]
    );
    assert_eq!(asked_after(&github.asked), [11, 12], "each asked once");
    assert_eq!(
        open, was,
        "an ending is counted down once nothing else says it"
    );

    // One its own unit is refused of is refused once, and not asked
    // after beside that.
    let mut github = GitHub::answering(vec![Ok(json!({
        "data": {
            "u0": {"pullRequests": {"nodes": []}},
            "u1": {"pullRequest": node(11, "MERGED")},
            "u2": {"pullRequest": null},
        },
        "errors": [{"type": "FORBIDDEN", "path": ["u2", "pullRequest"]}],
    }))]);

    let reading = github.read(&wanted, &mut open);

    assert_eq!(
        reading.lines,
        [
            holds("changes/github.com/jsama/tern/11", "merged", true),
            refused(
                "changes/github.com/jsama/tern/12",
                "GitHub answered FORBIDDEN"
            ),
        ]
    );
    assert_eq!(github.asked.len(), 1);
    assert_eq!(open, was);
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
fn with_every_open_change_asked_after_the_next_reading_starts_afresh() {
    let mut open = Open::default();
    open.add(TERN, 1..=3);
    open.turn(TERN, Some(2));
    let mut answers = vec![Ok(json!({"data": {"u0": {"pullRequests": {"nodes": []}}}}))];
    answers.extend(by_number(&[1, 3, 2], |_| "OPEN"));
    let mut github = GitHub::answering(answers);

    github.read(&[TERN], &mut open);

    assert_eq!(asked_after(&github.asked), [1, 3, 2]);
    assert_eq!(open.kept(TERN).reached, None);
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
fn an_ended_change_that_couldn_t_be_asked_after_is_asked_after_next_time() {
    let mut open = Open::default();
    open.add(TERN, [12, 13]);
    let mut github = GitHub::answering(vec![
        Ok(json!({"data": {"u0": {"pullRequests": {"nodes": [node(13, "OPEN")]}}}})),
        Err("can't reach GitHub".to_owned()),
    ]);

    let reading = github.read(&[TERN], &mut open);

    assert_eq!(
        reading.lines,
        [holds("changes/github.com/jsama/tern/13", "open", false)]
    );
    assert_eq!((reading.answered, reading.refused), (1, 0));
    assert_eq!(open.of(TERN), [12, 13].into(), "12 is still to be heard of");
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
fn a_change_github_errs_on_is_asked_after_and_kept_while_it_can_t_be_read() {
    let mut open = Open::default();
    open.add(TERN, [12, 14]);
    open.ended(TERN, 9, 2);
    // GitHub errs on a field of 14 that can't be null, so answers no 14.
    let mut github = GitHub::answering(vec![
        Ok(json!({
            "data": {"u0": {"pullRequests": {"nodes": [node(12, "OPEN"), null]}}},
            "errors": [{"type": "FORBIDDEN", "path": ["u0", "pullRequests", "nodes", 1, "number"]}],
        })),
        Ok(json!({
            "data": {"u0": {"pullRequest": null}, "u1": {"pullRequest": null}},
            "errors": [
                {"type": "FORBIDDEN", "path": ["u0", "pullRequest", "number"]},
                {"type": "FORBIDDEN", "path": ["u1", "pullRequest", "number"]},
            ],
        })),
    ]);

    let reading = github.read(&[TERN], &mut open);

    assert_eq!(
        reading.lines,
        [holds("changes/github.com/jsama/tern/12", "open", false)]
    );
    assert_eq!((reading.answered, reading.refused), (1, 0));
    assert_eq!(
        open.kept(TERN),
        Kept {
            open: [12, 14].into(),
            ended: [(9, 1)].into(),
            ..Kept::default()
        },
        "14 is asked after until it is read, and 9 is given up on in time"
    );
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
