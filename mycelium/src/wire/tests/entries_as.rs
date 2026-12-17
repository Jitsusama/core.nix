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
/// it, the line a node that saw the session asked for begin in no
/// hold answers: one text for the cases that hold either.
const LINES: &str = include_str!("entries_as.jsonl");

/// What the socket writes of `line` read as a request, or why the
/// line is none.
fn written(line: &str) -> Result<Value, String> {
    let read: Request = serde_json::from_str(line).map_err(|none| none.to_string())?;
    serde_json::to_value(&read).map_err(|unwritten| unwritten.to_string())
}

/// The line of such an ask that says who asks as `asker`, its key
/// and the comma after it or nothing at all, and says neither that
/// a key proved the link nor that tern made the machine asked.
fn bare(asker: &str) -> String {
    format!(r#"{{"EntriesAs":{{{asker}"from":"tern","asked":{{"session":"s-tern-02"}}}}}}"#)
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

// No linter reads the kept text, and each case that takes it reads
// its first line or its first two, so the text is held here to
// those two and no more: each one JSON value with nothing around
// it, on a line of its own that a newline ends.
#[test]
fn the_kept_text_is_two_lines_of_json_and_no_more() {
    let mut lines = LINES.lines();
    let ask = lines.next().expect("the kept text's first line");
    let refusal = lines.next().expect("the kept text's second line");
    assert_eq!(
        LINES,
        format!("{ask}\n{refusal}\n"),
        "wanted the kept text to be its first two lines, a newline after each"
    );
    for line in [ask, refusal] {
        let read = serde_json::from_str::<Value>(line).map_err(|none| none.to_string());
        assert!(
            read.is_ok(),
            "wanted the kept line {line:?} one JSON value: {read:?}"
        );
        assert_eq!(
            line,
            line.trim(),
            "wanted nothing before or after the kept line's value"
        );
    }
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

// The line each shape of no session is tried in below is a request
// where it names one by an id, so each of them is none for who asks
// alone: that a key proved the link and that tern made the machine
// are read as not so where left out, and left out when written.
#[test]
fn entries_asked_as_a_session_are_a_request_that_says_no_more_than_who_asks() {
    let read = json!({"EntriesAs": {
        "from": "tern",
        "asker": "s-osprey-01",
        "asked": {"session": "s-tern-02"},
    }});
    assert_eq!(
        written(&bare(r#""asker":"s-osprey-01","#)),
        Ok(read),
        "wanted the ask read, with neither word it left out written back"
    );
}

// The node of the machine a session runs on judges the fence it
// runs in, and no other node can: so the ask keeps that node's
// word that the session runs looser than strictly fenced, which
// the node asked reads it a session it may send by, and leaves the
// key out where it isn't so, as a node from before the word reads.
#[test]
fn entries_asked_as_a_session_keep_that_it_runs_looser_and_say_nothing_where_not() {
    let mut said = asked_as("s-osprey-01");
    said["EntriesAs"]["looser"] = json!(true);
    assert_eq!(
        written(&said.to_string()),
        Ok(said.clone()),
        "wanted the word read and written back"
    );
    said["EntriesAs"]["looser"] = json!(false);
    assert_eq!(
        written(&said.to_string()),
        Ok(asked_as("s-osprey-01")),
        "wanted the key left out where it says no"
    );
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
        let read = written(&bare(asker));
        assert!(
            read.is_err(),
            "wanted no request of an asker said {how}: {read:?}"
        );
    }
}

// The ask a link's end makes for the person takes no asking
// session: one that bears the key stands, and the key is left out
// of what is written back.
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
