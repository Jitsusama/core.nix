//! `stuck`, `Away` and `Back`, each read from the line that crosses
//! and written back, and what `tally.rs`, `turns.rs` and `copies.rs`
//! make of the two frames; a case names no variant or key of them.

use serde_json::{Value, json};

use super::*;
use crate::link::frames::copies::{Side, Way, crosses};
use crate::link::frames::tally::kind;
use crate::link::frames::turns::{heard_ahead, jumps_shares};

/// `line` read as a frame, as the end that hears it reads it.
fn read(line: &Value) -> Frame {
    serde_json::from_value(line.clone()).expect("the line is a frame")
}

/// `frame` as the line the end that says it writes.
fn written(frame: &Frame) -> Value {
    serde_json::to_value(frame).expect("a frame writes")
}

// What a node says a session is stuck on is the node's word, never
// the session's, so it crosses beside the body and whole, as the
// node laid it.
#[test]
fn a_presence_keeps_what_its_node_says_it_is_stuck_on() {
    let stuck = json!({"why": "its turn ended on a question", "since": 1_000,
                       "by": "node", "of": "QEST-20261115-3QK7XW"});
    let line = json!({"Presence": {
        "session": "tern01",
        "body": {"session": "tern01"},
        "stuck": stuck,
    }});

    let back = written(&read(&line));
    assert_eq!(
        back["Presence"]["stuck"], stuck,
        "what the frame says of it, written back: {back}"
    );
    assert_eq!(
        back["Presence"]["body"],
        json!({"session": "tern01"}),
        "its body gains no key by it: {back}"
    );
}

// A presence that says no such word is written with no key for it,
// nor any other beside its body, so the line an end older than the
// key reads is the line it read before.
#[test]
fn a_presence_that_says_no_stuck_is_written_with_no_such_key() {
    let alone = json!({"Presence": {"session": "tern01", "body": {"session": "tern01"}}});

    assert_eq!(
        written(&read(&alone)),
        alone,
        "a presence of a body alone, written back"
    );
}

// No end keeps what a presence says its session is stuck on, so one
// that bears it is weighed as one that says its body alone: a
// worker's word of a session elsewhere stands with it or without.
#[test]
fn a_presence_that_says_its_session_stuck_is_weighed_as_one_that_says_none() {
    let alone = json!({"Presence": {"session": "tern01", "body": {"session": "tern01"}}});
    let mut stuck = alone.clone();
    stuck["Presence"]["stuck"] = json!({"why": "waits", "since": 1_000, "by": "node"});

    assert!(
        says_its_body_alone(&read(&alone)),
        "one that says its body and no more"
    );
    assert!(
        says_its_body_alone(&read(&stuck)),
        "one that says it is stuck besides"
    );
}

// An end whose node answers it no more says so with when it found
// the node gone and which sessions that node's process kept, and
// says when the node answers again. Neither reads with a word left
// out: such a line is no frame, and a link that carries one ends,
// as it does at any kind an end knows whose body it can't read.
#[test]
fn away_and_back_are_frames_read_and_written_as_they_cross() {
    let away = json!({"Away": {"since": 1_000, "sessions": ["tern01", "tern02"]}});
    let back = json!({"Back": {"at": 2_000}});

    assert_eq!(written(&read(&away)), away, "an away written back");
    assert_eq!(written(&read(&back)), back, "a back written back");
    for short in [
        json!({"Away": {"since": 1_000}}),
        json!({"Away": {"sessions": ["tern01"]}}),
        json!({"Back": {}}),
    ] {
        let read = serde_json::from_value::<Frame>(short.clone());
        let why = read.expect_err("a frame that leaves a word out is none");
        assert!(
            why.to_string().contains("missing field"),
            "why {short} is no frame: {why}"
        );
    }
}

// Each is what an end says of its sessions: said at once and heard
// ahead of the shares before it, as an end is, counted under its
// own name, and no word for the machine that keeps copies.
#[test]
fn away_and_back_go_as_what_an_end_says_of_its_sessions() {
    let frames = [
        (
            "Away",
            read(&json!({"Away": {"since": 1_000, "sessions": ["tern01"]}})),
        ),
        ("Back", read(&json!({"Back": {"at": 2_000}}))),
    ];
    for (name, frame) in &frames {
        assert_eq!(kind(frame), *name, "the name it is counted under");
        assert!(
            jumps_shares(frame),
            "{name} is said ahead of shares that wait"
        );
        assert!(
            heard_ahead(frame),
            "{name} is heard ahead of shares before it"
        );
        for side in [Side::Dialled, Side::DialledIn] {
            for way in [Way::Said, Way::Heard] {
                assert!(
                    !crosses(frame, side, way),
                    "{name} crosses no link with the machine that keeps copies"
                );
            }
        }
    }
}
