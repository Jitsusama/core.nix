//! Readings made against a stand-in GitHub that answers each query from
//! what it was told to and keeps what it was asked.

use std::collections::BTreeMap;

use changes_github::open::{Kept, Open, SAID_ENDED};
use changes_github::read::{Reading, read};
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
                unread: 0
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
            "u3": {"pullRequest": node(5, "OPEN")},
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
fn a_change_beneath_a_wanted_repository_is_read_with_it_alone() {
    let mut github = GitHub::answering(vec![Ok(
        json!({"data": {"u0": {"pullRequests": {"nodes": [node(12, "OPEN")]}}}}),
    )]);

    let reading = github.read(
        &["changes/github.com/jsama/tern/12", TERN],
        &mut Open::default(),
    );

    assert_eq!(
        reading.lines,
        [holds("changes/github.com/jsama/tern/12", "open", false)]
    );
    assert!(!github.asked[0].contains("u1:"), "{}", github.asked[0]);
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
            unread: 1
        },
        "a change that ends meanwhile is still asked after"
    );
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
            unread: 0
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
            ended: BTreeMap::new(),
            unread: 1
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
