//! A session to regrow and the session regrown, as the socket reads
//! each and writes it back. Each is said here as the JSON a client
//! writes, so these cases read the socket's words and no type of
//! this build's.

use serde_json::{Value, json};

use crate::wire::{Request, Response};

/// The ask `mycelium regrow GONE01` makes.
fn asked() -> Value {
    json!({"Regrow": {"session": "GONE01"}})
}

/// What a node answers once the session it regrew is present: with
/// the hold it ended where `ended` names one.
fn answered(ended: Option<&str>) -> Value {
    let mut regrew = json!({
        "session": "019b2c4e-7d1a-7c3e-9f10-5a6b7c8d9e0f",
        "address": "GONE01",
        "started": {
            "machine": "skiff",
            "held": "5c0ffee1",
            "address": "GONE01",
            "folder": "/home/tern/src/tide",
            "attach": ["mycelium", "--realm", "work", "attach", "5c0ffee1"]
        },
        "took_ms": 4210
    });
    if let Some(ended) = ended {
        regrew["ended"] = json!(ended);
    }
    json!({"Regrew": regrew})
}

/// Why `said` reads as no ask, in the reader's own words.
fn unread(said: Value) -> String {
    match serde_json::from_value::<Request>(said) {
        Ok(read) => panic!("wanted no ask, and it read: {read:?}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn a_regrow_is_read_as_it_is_asked_and_written_back_the_same() {
    let read = serde_json::from_value::<Request>(asked()).map_err(|error| error.to_string());
    let written = read.map(|read| serde_json::to_value(&read).expect("the ask writes"));
    assert_eq!(
        written,
        Ok(asked()),
        "a regrow isn't read and written as asked"
    );
}

// The ask names a session and nothing more: where it begins, in what
// fence and as what program are the node's own record's, so a key
// that would say one is no ask at all, never a word left unread.
#[test]
fn a_regrow_that_says_more_than_its_session_is_no_ask() {
    assert!(
        serde_json::from_value::<Request>(asked()).is_ok(),
        "a regrow that names its session alone isn't read"
    );
    for more in ["folder", "fence", "tree", "command", "held"] {
        let mut said = asked();
        let regrow = said["Regrow"].as_object_mut().expect("a regrow");
        regrow.insert(more.to_owned(), json!("/home/tern"));
        assert_eq!(
            unread(said),
            format!("unknown field `{more}`, expected `session`"),
            "a regrow that says its `{more}` is refused for another reason"
        );
    }
    assert_eq!(
        unread(json!({"Regrow": {}})),
        "missing field `session`",
        "a regrow of no session is refused for another reason"
    );
}

#[test]
fn a_session_regrown_is_written_as_read_with_the_hold_ended_where_one_was() {
    for ended in [Some("0ddba11e"), None] {
        let said = answered(ended);
        let read =
            serde_json::from_value::<Response>(said.clone()).map_err(|error| error.to_string());
        let written = read.map(|read| serde_json::to_value(&read).expect("the answer writes"));
        let written = written.map(|written| written["Regrew"].clone());
        let mut wanted = said["Regrew"].clone();
        // A start says more of itself than these cases give it, each
        // word of it left out or said empty: only what was given is
        // held to.
        let started = written.as_ref().map(|written| written["started"].clone());
        for key in ["machine", "held", "address", "folder", "attach"] {
            assert_eq!(
                started.as_ref().map(|started| &started[key]),
                Ok(&wanted["started"][key]),
                "a session regrown says its start's `{key}` otherwise than read"
            );
        }
        let rest = written.map(|mut written| {
            written
                .as_object_mut()
                .expect("an answer")
                .remove("started");
            written
        });
        wanted.as_object_mut().expect("an answer").remove("started");
        assert_eq!(
            rest,
            Ok(wanted),
            "a session regrown is written otherwise than read"
        );
    }
}
