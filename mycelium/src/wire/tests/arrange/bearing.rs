//! The realm's bearing, the person's standing words to every session
//! of the realm, as the socket reads the ask that lays one and writes
//! it back, and as it reads and writes the bearing a node answers.

use serde_json::{Value, json};

use crate::wire::{Request, Response};

/// The ask that lays two lines as the realm's bearing.
fn asked() -> Value {
    json!({"LayBearing": {"text": "Ship by Friday.\nOne realm, one say.\n"}})
}

/// The bearing a node answers it keeps of those lines.
fn answered() -> Value {
    json!({"Bearing": {"text": "Ship by Friday.\nOne realm, one say.\n",
        "sha256": "5f0f1bd0f42b4a30ad2c2f7a5a1d0a6f0d2f3b8f6a4b9d1c0e7f8a9b0c1d2e3f",
        "at": "2026-12-16T20:13:00Z"}})
}

// A bearing is laid whole, and the node says when and sums it: an ask
// that named either would let its asker say what the node alone knows.
#[test]
fn a_bearing_laid_is_read_as_asked_written_back_the_same_and_names_its_text_alone() {
    let read = serde_json::from_value::<Request>(asked());
    let read = read.unwrap_or_else(|error| panic!("the ask doesn't read: {error}"));
    let written = serde_json::to_value(&read).expect("the ask writes");
    assert_eq!(written, asked(), "the ask is written otherwise than read");
    let mut bare = asked();
    bare["LayBearing"]
        .as_object_mut()
        .expect("an ask")
        .remove("text");
    let unread = serde_json::from_value::<Request>(bare);
    assert!(unread.is_err(), "one with no text read: {unread:?}");
    for more in ["sha256", "at", "from", "by"] {
        let mut said = asked();
        said["LayBearing"][more] = json!("2026-12-16T20:13:00Z");
        let unread = serde_json::from_value::<Request>(said);
        assert!(unread.is_err(), "one naming its `{more}` read: {unread:?}");
    }
}

// Every session of the realm holds the bearing a node answers, so one
// that says more than this build reads is none: a reader that took
// what it could would hand each of them words nobody laid.
#[test]
fn a_bearing_answered_is_written_as_read_with_the_machine_a_link_brought_it_from() {
    let read = serde_json::from_value::<Response>(answered());
    let read = read.unwrap_or_else(|error| panic!("the answer doesn't read: {error}"));
    let written = serde_json::to_value(&read).expect("the answer writes");
    assert_eq!(
        written,
        answered(),
        "one laid at the node that keeps it names no machine"
    );
    let mut brought = answered();
    brought["Bearing"]["from"] = json!("osprey");
    let read = serde_json::from_value::<Response>(brought.clone());
    let read = read.unwrap_or_else(|error| panic!("one a link brought doesn't read: {error}"));
    let written = serde_json::to_value(&read).expect("the answer writes");
    assert_eq!(written, brought, "one a link brought names the machine");
    for key in ["text", "sha256", "at"] {
        let mut said = answered();
        said["Bearing"]
            .as_object_mut()
            .expect("an answer")
            .remove(key);
        let unread = serde_json::from_value::<Response>(said);
        assert!(unread.is_err(), "one with no `{key}` read: {unread:?}");
    }
    let mut more = answered();
    more["Bearing"]["by"] = json!("the person");
    let unread = serde_json::from_value::<Response>(more);
    assert!(unread.is_err(), "one saying who laid it read: {unread:?}");
}
