//! What far.rs reads again, and when: the to-dos are read again of the
//! sessions held only where an answer moves something read of one, so a
//! realm's sessions beating, turning and spending cost this nothing; and
//! only what is read of a session is kept of it.

use super::kept::{alone, states};
use super::*;

/// A session's presence as its harness writes it: what is read of it
/// here, and what isn't.
fn written(session: &Value, at: &str) -> Value {
    let mut presence = session["presence"].clone();
    presence["at"] = json!(at);
    presence["state"] = json!("listening");
    presence["busy"] = json!(false);
    presence["usage"] = json!({"context": 1200, "cost": 0.4});
    presence["title"] = json!("π - charting the reef");
    presence
}

/// What a node says as `session` changes by `more`, as a node says it:
/// with when it was heard, and the keys gone, none.
fn says(session: &Value, heard: u64, more: &Value) -> Value {
    let mut changed = more.clone();
    changed["key"] = session["key"].clone();
    changed["heard"] = json!(heard);
    json!({"id": 2, "changed": [changed], "gone": []})
}

/// A session heard whole that says its sign-in, its presence as its
/// harness writes it, and what was made of it.
fn heard_whole() -> (Value, Said) {
    let mut session = far("SKIFF1", &json!([sign_in()]));
    session["presence"] = written(&session, "2026-12-13T19:00:00Z");
    session["at"] = session["presence"]["at"].clone();
    session["state"] = json!("idle");
    let mut said = Said::default();
    assert!(said.heard(&whole(&session)), "a to-do newly said is judged");
    (session, said)
}

#[test]
fn a_session_that_moves_nothing_read_here_has_the_to_dos_read_again_for_nothing() {
    let (session, mut said) = heard_whole();
    let read = said.weighings;
    // A beat: its presence written again, as it was but for when.
    let beat = written(&session, "2026-12-13T19:00:04Z");
    let more = json!({"at": beat["at"], "presence": beat});
    assert!(!said.heard(&says(&session, 2, &more)), "a beat judges none");
    // A turn begun: busy by the node's word and by its own.
    let mut turning = written(&session, "2026-12-13T19:00:08Z");
    turning["state"] = json!("busy");
    turning["busy"] = json!(true);
    let more = json!({"at": turning["at"], "state": "busy", "presence": turning});
    assert!(!said.heard(&says(&session, 3, &more)), "nor a turn begun");
    // What it spends and what it is called, moved.
    let mut spent = turning.clone();
    spent["usage"] = json!({"context": 9000, "cost": 0.7});
    spent["title"] = json!("π - sounding the shoal");
    let more = json!({"step": "reading", "presence": spent});
    assert!(!said.heard(&says(&session, 4, &more)), "nor what it spends");
    // The turn over.
    let rested = written(&session, "2026-12-13T19:00:12Z");
    let more = json!({"state": "idle", "step": null, "presence": rested});
    assert!(!said.heard(&says(&session, 5, &more)), "nor a turn over");
    assert_eq!(
        said.weighings, read,
        "and the to-dos are read again of the sessions held for none of them"
    );
    assert_eq!(
        states(&said),
        alone(Value::Null),
        "its to-do standing as said"
    );
}

#[test]
fn each_thing_read_of_a_session_has_the_to_dos_read_again_as_it_moves() {
    let (session, mut said) = heard_whole();
    let presence = |change: &dyn Fn(&mut Value)| {
        let mut presence = written(&session, "2026-12-13T19:00:00Z");
        change(&mut presence);
        json!({ "presence": presence })
    };
    let moves: [(&str, Value); 11] = [
        ("out of reach", json!({"state": "unreachable"})),
        ("in reach again", json!({"state": "idle"})),
        ("parked", presence(&|said| said["state"] = json!("parked"))),
        ("woken", presence(&|_| {})),
        (
            "naming what it holds",
            presence(&|said| said["toDosHeld"] = json!(["QEST-1-REEF:sign-in"])),
        ),
        (
            "begun again",
            presence(&|said| said["began"] = json!("2026-12-13T20:00:00Z")),
        ),
        (
            "with another hypha loaded",
            presence(&|said| said["questInfo"] = json!({"id": "QEST-2-SHOAL", "title": "Shoal"})),
        ),
        ("on another machine", json!({"machine": "quay"})),
        ("going by another address", json!({"address": "SKIFF2"})),
        ("saying no presence", json!({"presence": null})),
        ("ended", json!({"state": "ended"})),
    ];
    for (at, (how, more)) in moves.iter().enumerate() {
        let read = said.weighings;
        let heard = u64::try_from(at).unwrap_or_default() + 2;
        let _ = said.heard(&says(&session, heard, more));
        assert_eq!(
            said.weighings,
            read + 1,
            "a session {how} has the to-dos read again, once"
        );
    }
}

#[test]
fn only_what_is_read_of_a_session_is_kept_of_it() {
    let (session, mut said) = heard_whole();
    let mut turning = written(&session, "2026-12-13T19:00:08Z");
    turning["state"] = json!("busy");
    let more = json!({"state": "busy", "step": "reading", "presence": turning});
    let _ = said.heard(&says(&session, 2, &more));
    let kept = said.sessions.get("session:s-SKIFF1");
    assert_eq!(
        kept,
        Some(&json!({
            "key": "session:s-SKIFF1", "address": "SKIFF1", "here": false,
            "machine": "harbour",
            "presence": {"session": "s-SKIFF1", "quest": "QEST-1-REEF", "began": BEGAN,
                "toDos": [sign_in()]},
        })),
        "what the to-dos are read from, and no word of how it stands that none is read by"
    );
}

#[test]
fn the_node_is_asked_for_what_is_read_of_a_session_and_when_it_was_heard() {
    assert_eq!(
        read::asked(),
        json!({"kind": "session", "fields": [
            "address", "here", "machine", "state", "presence.began", "presence.ended",
            "presence.quest", "presence.questInfo.id", "presence.session",
            "presence.state", "presence.toDos", "presence.toDosHeld", "heard",
        ]}),
        "each field read of a session's record, and the one that says it spoke"
    );
}
