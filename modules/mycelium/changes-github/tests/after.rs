//! Readings of a repository that asks after the changes it no longer
//! shows open, made against the stand-in GitHub: which are asked after
//! and in what order, what is said of each, and what is kept of the
//! repository for the next reading.

mod common;

use std::collections::BTreeMap;

use changes_github::open::{Kept, Open, SAID_ENDED};
use serde_json::{Value, json};

use common::{GitHub, TERN, holds, node, refused};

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
