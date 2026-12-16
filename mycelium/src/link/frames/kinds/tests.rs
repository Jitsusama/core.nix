//! `stuck`, `Away`, `Back`, `Bidding`, `Arrangement` and `EndedHere`,
//! each read from the line that crosses and written back, and what
//! `tally.rs`, `turns.rs`, `copies.rs` and `unread.rs` make of the
//! five frames; a case names no variant or key of them.

use serde_json::{Value, json};

use super::*;
use crate::link::frames::copies::{Side, Way, crosses};
use crate::link::frames::tally::kind;
use crate::link::frames::turns::{awaited, heard_ahead, jumps_shares};
use crate::link::frames::unread::{Unread, unread};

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

// What a presence says its session is stuck on is kept beside it and
// is no part of what it says of the session, so one that bears it is
// weighed as one that says its body alone: a worker's word of a
// session elsewhere stands with it or without.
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
// out: such a line is no frame.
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

// A bidding crosses as the node that keeps it laid it, whatever it
// holds: the end that hears one reads none of it, so one a later
// node writes in a shape this build doesn't know crosses whole, for
// the node that takes it to read and refuse.
#[test]
fn a_bidding_is_a_frame_read_and_written_as_it_crosses() {
    let told = json!({"Bidding": {"bidding": {
        "change": "o/r#1", "person": "wren", "mode": "post",
        "by": "press", "surface": "launcher", "at": "2026-12-15T12:00:00Z",
    }}});
    let later = json!({"Bidding": {"bidding": ["a later node's", {"shape": 2}]}});

    assert_eq!(written(&read(&told)), told, "a bidding written back");
    assert_eq!(
        written(&read(&later)),
        later,
        "one in a shape this build doesn't know, written back"
    );
}

// Nobody waits on a bidding told: it is no ask, it is heard ahead
// of the shares before it, as it reads nothing they bring, it is
// counted under its own name, and it is no word for the machine
// that keeps copies.
#[test]
fn a_bidding_goes_as_what_nothing_waits_on() {
    let frame = read(&json!({"Bidding": {"bidding": {"change": "o/r#1"}}}));

    assert_eq!(kind(&frame), "Bidding", "the name it is counted under");
    assert!(!awaited(&frame), "nobody waits on what comes of it");
    assert!(heard_ahead(&frame), "heard ahead of shares before it");
    for side in [Side::Dialled, Side::DialledIn] {
        for way in [Way::Said, Way::Heard] {
            assert!(
                !crosses(&frame, side, way),
                "it crosses no link with the machine that keeps copies"
            );
        }
    }
}

// No ask waits on a bidding, and one that ended its link would end
// the next too, told again as the link opens. So one whose body
// can't be read is let go, as word of a node away or back is, and
// the link stands.
#[test]
fn a_bidding_whose_body_cant_be_read_is_let_go_where_another_frames_ends_its_link() {
    for line in [r#"{"Bidding":7}"#, r#"{"Bidding":{}}"#] {
        assert!(
            serde_json::from_str::<Frame>(line).is_err(),
            "{line} reads as a frame"
        );
        assert_eq!(
            unread(line),
            Some(Unread::Body("Bidding".to_owned())),
            "what the link makes of {line}"
        );
    }
    assert_eq!(
        unread(r#"{"Hands":7}"#),
        None,
        "a lend handed whose body can't be read still ends its link"
    );
}

// An arrangement crosses as a bidding does: as the node that keeps it
// laid it, whatever it holds, with nobody waiting on it, heard ahead
// of the shares before it, counted under its own name, over no link
// with the machine that keeps copies, and let go where its body
// can't be read.
#[test]
fn an_arrangement_is_a_frame_that_crosses_as_a_bidding_does() {
    let told = json!({"Arrangement": {"arrangement": {
        "person": "wren", "host": "harbour.example", "author": "heron",
        "repository": "harbour/tide", "paths": [], "mode": "post", "state": "stands",
        "by": "press", "surface": "launcher", "at": "2026-12-15T12:00:00Z",
    }}});
    let later = json!({"Arrangement": {"arrangement": ["a later node's", {"shape": 2}]}});
    let frame = serde_json::from_value::<Frame>(told.clone());
    let frame = frame.unwrap_or_else(|error| panic!("an arrangement told is no frame: {error}"));

    assert_eq!(written(&frame), told, "an arrangement written back");
    assert_eq!(
        written(&read(&later)),
        later,
        "one in a shape this build doesn't know, written back"
    );
    assert_eq!(kind(&frame), "Arrangement", "the name it is counted under");
    assert!(!awaited(&frame), "nobody waits on what comes of it");
    assert!(heard_ahead(&frame), "heard ahead of shares before it");
    for side in [Side::Dialled, Side::DialledIn] {
        for way in [Way::Said, Way::Heard] {
            assert!(
                !crosses(&frame, side, way),
                "it crosses no link with the machine that keeps copies"
            );
        }
    }
    for line in [r#"{"Arrangement":7}"#, r#"{"Arrangement":{}}"#] {
        assert_eq!(
            unread(line),
            Some(Unread::Body("Arrangement".to_owned())),
            "what the link makes of {line}"
        );
    }
}

// How holds ended crosses as what a node's book says of each: the
// hold, how long it was held, and the code or the signal it ended
// by where one was read, a key left out where none was. Nobody waits
// on it, it is heard ahead of the shares before it, as it reads
// nothing they bring, it is counted under its own name, it crosses
// no link with the machine that keeps copies, and one whose body
// can't be read is let go, since a link ended for it would be made
// again and ended again by the same word.
#[test]
fn how_holds_ended_is_a_frame_that_crosses_as_what_nothing_waits_on() {
    let told = json!({"EndedHere": {"ended": [
        {"held": "h-3", "after_ms": 40, "exit": 0},
        {"held": "h-2", "after_ms": 9000, "signal": 15},
        {"held": "h-1", "after_ms": 7},
    ]}});
    let frame = serde_json::from_value::<Frame>(told.clone());
    let frame = frame.unwrap_or_else(|error| panic!("how holds ended is no frame: {error}"));

    assert_eq!(written(&frame), told, "how holds ended, written back");
    assert_eq!(kind(&frame), "EndedHere", "the name it is counted under");
    assert!(!awaited(&frame), "nobody waits on what comes of it");
    assert!(heard_ahead(&frame), "heard ahead of shares before it");
    for side in [Side::Dialled, Side::DialledIn] {
        for way in [Way::Said, Way::Heard] {
            assert!(
                !crosses(&frame, side, way),
                "it crosses no link with the machine that keeps copies"
            );
        }
    }
    for line in [
        r#"{"EndedHere":7}"#,
        r#"{"EndedHere":{}}"#,
        r#"{"EndedHere":{"ended":[{"held":7,"after_ms":1}]}}"#,
    ] {
        assert_eq!(
            unread(line),
            Some(Unread::Body("EndedHere".to_owned())),
            "what the link makes of {line}"
        );
    }
}
