//! A session's entries asked as a session, and the word by which a
//! link says it carries such an ask, as the socket reads each and
//! writes it back.

use serde_json::{Value, json};

use crate::wire::Request;

/// The entries of s-tern-02 that tern's node asks for the session
/// `asker`, by a link whose key proved tern the machine that made
/// the one asked.
fn asked_as(asker: &str) -> Value {
    json!({"EntriesAs": {
        "from": "tern",
        "asker": asker,
        "asked": {"session": "s-tern-02"},
        "proven": true,
        "made": true,
    }})
}

/// The line a link's end writes its node for such an ask and, after
/// it, the line a node that judges none answers: one text for the
/// cases that hold either.
const LINES: &str = include_str!("entries_as.jsonl");

/// What the socket writes of `line` read as a request, or why the
/// line is none.
fn written(line: &str) -> Result<Value, String> {
    let read: Request = serde_json::from_str(line).map_err(|none| none.to_string())?;
    serde_json::to_value(&read).map_err(|unwritten| unwritten.to_string())
}

// A session's entries asked for a session are an ask of their own,
// which names the session that asks by its id: 1 to 64 lowercase
// letters, digits and dashes, written back as it was read.
#[test]
fn entries_asked_as_a_session_are_written_back_as_read() {
    let longest = "a".repeat(64);
    for asker in ["s-osprey-01", "7", longest.as_str()] {
        let ask = asked_as(asker);
        assert_eq!(
            written(&ask.to_string()),
            Ok(ask),
            "wanted the ask of {asker} written back as it was read"
        );
    }
}

// The line kept for a link's case and a node's is that ask as tern's
// node makes it for s-osprey-01, and is written back as it stands.
#[test]
fn the_line_a_links_end_writes_for_a_session_is_read_and_written_the_same() {
    let line = LINES.lines().next().expect("the kept text's first line");
    let ask = asked_as("s-osprey-01");
    assert_eq!(
        serde_json::from_str::<Value>(line).map_err(|none| none.to_string()),
        Ok(ask.clone()),
        "wanted the kept line to be the ask tern's node makes for s-osprey-01"
    );
    assert_eq!(
        written(line),
        Ok(ask),
        "wanted the kept line written back as a link's end wrote it"
    );
}

// A link from before the ask would hand it on as one the person
// made, so a link says as it connects whether it carries one, and
// one that doesn't say carries none.
#[test]
fn a_link_says_whether_it_carries_entries_asked_as_a_session() {
    let said = [
        (r#","entries_as":true"#, true),
        (r#","entries_as":false"#, false),
        ("", false),
    ];
    for (more, carries) in said {
        let written = written(&format!(r#"{{"Carry":{{"machine":"tern"{more}}}}}"#));
        let word = (written.as_ref().ok()).and_then(|carry| carry.pointer("/Carry/entries_as"));
        assert_eq!(
            word,
            Some(&json!(carries)),
            "wanted a link that says {more:?} written as carrying one or not: {written:?}"
        );
    }
}

// An ask that names no session, or one in no id's shape, is none
// at all: nothing is left of it that a node could answer as the
// person's.
#[test]
fn entries_asked_as_no_session_are_no_request() {
    let longer = format!(r#""asker":"{}","#, "a".repeat(65));
    let shapes = [
        ("left out", ""),
        ("twice", r#""asker":"s-osprey-01","asker":"s-osprey-01","#),
        ("as a number", r#""asker":7,"#),
        ("as null", r#""asker":null,"#),
        ("as nothing", r#""asker":"","#),
        ("in capitals", r#""asker":"S-OSPREY","#),
        ("with a blank", r#""asker":"s osprey","#),
        ("in 65 characters", longer.as_str()),
    ];
    for (how, asker) in shapes {
        let line = format!(
            r#"{{"EntriesAs":{{{asker}"from":"tern","asked":{{"session":"s-tern-02"}}}}}}"#
        );
        let read = written(&line);
        assert!(
            read.is_err(),
            "wanted no request of an asker said {how}: {read:?}"
        );
    }
}

// The ask a link's end makes for the person stays as it was: one
// that bears an asking session stands, and that key is left out of
// what is written back.
#[test]
fn entries_asked_for_a_machine_stand_and_say_no_asking_session() {
    let line = r#"{"EntriesFor":{"from":"tern","asker":"s-osprey-01",
        "asked":{"session":"s-tern-02"},"proven":true,"made":true}}"#;
    let stands = json!({"EntriesFor": {
        "from": "tern",
        "asked": {"session": "s-tern-02"},
        "proven": true,
        "made": true,
    }});
    assert_eq!(
        written(line),
        Ok(stands),
        "wanted the ask to stand with its asking session left out"
    );
}
