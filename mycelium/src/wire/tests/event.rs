//! A watch's events as this build reads them: each kind it knows,
//! one a later build sends that it doesn't, and what is no event.

use serde_json::{Value, json};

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
