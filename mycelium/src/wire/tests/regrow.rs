//! A session to regrow and the session regrown, and a session's
//! fence to lower and the fence lowered, as the socket reads each
//! and writes it back. Each is said here as the JSON a client
//! writes, so these cases read the socket's words and no type of
//! this build's.

use serde_json::{Value, json};

use super::bid::unread;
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
    let beside = ["folder", "fence", "tree", "command", "held"];
    // Nor a word of the ask another machine's node makes, which is
    // an ask of its own.
    for more in beside.into_iter().chain(["from", "by", "asker"]) {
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

/// The ask that lowers the fence of a session seen in the agent
/// fence by mistake.
fn lowers() -> Value {
    json!({"LowerFence": {"session": "019b2c4e-7d1a-7c3e-9f10-5a6b7c8d9e0f",
                          "why": "listed for the fence by hand, by mistake"}})
}

#[test]
fn a_fence_to_lower_is_read_as_it_is_asked_and_written_back_the_same() {
    let read = serde_json::from_value::<Request>(lowers()).map_err(|error| error.to_string());
    let written = read.map(|read| serde_json::to_value(&read).expect("the ask writes"));
    assert_eq!(
        written,
        Ok(lowers()),
        "a fence to lower isn't read and written as asked"
    );
}

// The ask names a session and says why, and nothing more: who asks
// it is the node's own judging, and what it is lowered from and to
// is the node's own record's. A key that would say one is no ask at
// all, so no asker's word of who vouches is ever left unread, and
// one that leaves the session or the why out is none either.
#[test]
fn a_fence_to_lower_that_says_more_or_less_than_its_session_and_why_is_no_ask() {
    for more in ["by", "asker", "surface", "from", "to", "fence", "was"] {
        let mut said = lowers();
        let lower = said["LowerFence"]
            .as_object_mut()
            .expect("a fence to lower");
        lower.insert(more.to_owned(), json!("person"));
        assert_eq!(
            unread(said),
            format!("unknown field `{more}`, expected `session` or `why`"),
            "a fence to lower that says its `{more}` is refused for another reason"
        );
    }
    for less in ["session", "why"] {
        let mut said = lowers();
        let lower = said["LowerFence"]
            .as_object_mut()
            .expect("a fence to lower");
        lower.remove(less);
        assert_eq!(
            unread(said),
            format!("missing field `{less}`"),
            "a fence to lower that says no `{less}` is refused for another reason"
        );
    }
}

// What a node answers: the session, and the lowering it keeps of it,
// which is left out of a session it never saw in a fence. An agent's
// lowering names the session that asked, and the person's names none.
#[test]
fn a_fence_lowered_is_written_as_read_with_the_lowering_where_one_is_kept() {
    let session = "019b2c4e-7d1a-7c3e-9f10-5a6b7c8d9e0f";
    let by_an_agent = json!({"was": "fence", "at": "2026-12-09T05:00:00Z", "by": "agent",
                             "asker": "HARBOR", "asker_session": "s-harbour",
                             "why": "listed for the fence by hand, by mistake"});
    let by_the_person = json!({"was": "fence", "at": "2026-12-09T05:00:00Z", "by": "person",
                               "why": "listed for the fence by hand, by mistake"});
    for lowered in [Some(by_an_agent), Some(by_the_person), None] {
        let mut said = json!({"FenceLowered": {"session": session}});
        if let Some(lowered) = &lowered {
            said["FenceLowered"]["lowered"] = lowered.clone();
        }
        let read =
            serde_json::from_value::<Response>(said.clone()).map_err(|error| error.to_string());
        let written = read.map(|read| serde_json::to_value(&read).expect("the answer writes"));
        assert_eq!(
            written,
            Ok(said),
            "a fence lowered is written otherwise than read, its lowering: {lowered:?}"
        );
    }
}
