//! A watch's events as this build reads them: each kind it knows,
//! one a later build sends that it doesn't, and what is no event.

use serde_json::{Value, json};

use crate::record::{Message, Session};
use crate::wire::Event;

/// What this build reads `said` as, written back, from its text and
/// from a line held whole first; or that it reads none.
fn read(said: &Value) -> [Option<Value>; 2] {
    let written = |event: Event| serde_json::to_value(event).expect("an event is written");
    [
        serde_json::from_str(&said.to_string()).ok().map(written),
        serde_json::from_value(said.clone()).ok().map(written),
    ]
}

// A node of a later build may send a watch a kind this build doesn't
// know. A watcher that can't read a line of its watch has lost the
// watch, so such a kind is read as one of its own, whatever it
// holds, and is written on as that.
#[test]
fn an_event_of_a_kind_this_build_doesnt_know_is_read_as_otherwise() {
    for later in [
        json!({"StartEnded": {"held": "034cc3ec", "machine": "skiff", "after_ms": 4000}}),
        json!({"StartEnded": ["034cc3ec", 4000]}),
        json!({"StartEnded": null}),
        json!("StartEnded"),
        json!("Otherwise"),
    ] {
        let otherwise = Some(json!("Otherwise"));
        assert_eq!(
            read(&later),
            [otherwise.clone(), otherwise],
            "a kind from a later build is read, as none it knows: {later}"
        );
    }
}

// The kinds it knows are read as they were and written back the
// same.
#[test]
fn an_event_of_a_kind_this_build_knows_is_read_as_that_kind() {
    for known in [
        json!({"SessionsChanged": {"sessions": []}}),
        json!({"SessionForgotten": {"id": "s-harbour"}}),
        json!({"MessagesChanged": {"messages": []}}),
    ] {
        let same = Some(known.clone());
        assert_eq!(
            read(&known),
            [same.clone(), same],
            "wanted a kind it knows read as that kind and written back the same: {known}"
        );
    }
}

/// What this build writes of `said` once it has read it as the record
/// an event holds, so the event is said as a node writes it.
fn kept<Record>(said: Value) -> Value
where
    Record: serde::de::DeserializeOwned + serde::Serialize,
{
    let read: Record = serde_json::from_value(said).expect("the record is read");
    serde_json::to_value(read).expect("the record is written")
}

// The two kinds that hold one record each are read with all the
// record says, a field this build has no name for among a
// message's, and written back the same.
#[test]
fn an_event_of_one_session_or_one_message_is_read_whole_and_written_back_the_same() {
    let session = kept::<Session>(json!({
        "id": "0e50",
        "address": "HERON",
        "machine": "skiff",
        "title": "Harbour work",
        "groups": [],
        "state": "idle",
        "held": "5e55",
        "at": "2026-11-16T10:00:00Z",
    }));
    let message = kept::<Message>(json!({
        "id": "m-0e50",
        "at": "2026-11-16T10:00:00Z",
        "from": "HERON",
        "groups": [],
        "text": "the tide turns",
        "starts": "2026-11-16T11:00:00Z",
    }));
    for (known, holds) in [
        (
            json!({"SessionChanged": {"session": session}}),
            "Harbour work",
        ),
        (
            json!({"Message": {"message": message}}),
            "2026-11-16T11:00:00Z",
        ),
    ] {
        assert!(
            known.to_string().contains(holds),
            "wanted the record to say {holds} as it is written: {known}"
        );
        let same = Some(known.clone());
        assert_eq!(
            read(&known),
            [same.clone(), same],
            "wanted it read whole and written back the same: {known}"
        );
    }
}

// A kind it knows whose body it can't read, or said as its name
// alone, is no event, as is a line that names no kind, two, or one
// beside a kind it doesn't know.
#[test]
fn an_event_it_knows_but_cant_read_and_a_line_of_no_kind_are_no_events() {
    for unread in [
        json!({"SessionsChanged": 7}),
        json!({"SessionChanged": 7}),
        json!({"SessionForgotten": {"name": "s-harbour"}}),
        json!({"MessagesChanged": {"messages": 7}}),
        json!({"Message": 7}),
        json!("SessionsChanged"),
        json!("SessionChanged"),
        json!("SessionForgotten"),
        json!("MessagesChanged"),
        json!("Message"),
        json!({}),
        json!({"SessionForgotten": {"id": "a"}, "StartEnded": null}),
        json!({"Later": null, "SessionForgotten": {"id": "a"}}),
        json!(7),
        json!([]),
        json!(null),
    ] {
        assert_eq!(
            read(&unread),
            [None, None],
            "wanted no event read of {unread}"
        );
    }
}
