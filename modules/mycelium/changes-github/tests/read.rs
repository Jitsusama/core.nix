//! Readings made against a stand-in GitHub that answers each query from
//! what it was told to and keeps what it was asked.

use changes_github::open::Open;
use changes_github::read::{Reading, read};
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
        read(units(wanted), open, &mut ask)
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

#[test]
fn a_change_no_longer_open_in_its_repository_is_read_once_more() {
    let mut open = Open::default();
    open.add(TERN, [11, 12, 13]);
    let mut github = GitHub::answering(vec![
        Ok(json!({"data": {"u0": {"pullRequests": {"nodes": [node(13, "OPEN")]}}}})),
        Ok(json!({"data": {
            "u0": {"pullRequest": node(12, "MERGED")},
            "u1": {"pullRequest": node(11, "CLOSED")},
        }})),
    ]);

    let reading = github.read(&[TERN], &mut open);

    assert_eq!(
        reading.lines,
        [
            holds("changes/github.com/jsama/tern/13", "open", false),
            holds("changes/github.com/jsama/tern/12", "merged", true),
            holds("changes/github.com/jsama/tern/11", "closed", true),
        ]
    );
    assert_eq!((reading.answered, reading.refused), (1, 0));
    assert!(
        github.asked[1].contains("pullRequest(number: 12)"),
        "{}",
        github.asked[1]
    );
    assert_eq!(
        open.of(TERN),
        [13].into(),
        "the ended ones are asked after no more"
    );

    let mut github = GitHub::answering(vec![Ok(
        json!({"data": {"u0": {"pullRequests": {"nodes": [node(13, "OPEN")]}}}}),
    )]);
    github.read(&[TERN], &mut open);
    assert_eq!(
        github.asked.len(),
        1,
        "nothing ended since, so nothing more is asked"
    );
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
            refused(
                "changes/github.com/jsama/tern/5",
                "GitHub answered FORBIDDEN"
            ),
            refused(
                "changes/github.com/jsama/yawl/1",
                "GitHub answered an error of no kind"
            ),
        ]
    );
    assert_eq!(
        (reading.answered, reading.refused, &reading.unasked),
        (1, 5, &None)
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
