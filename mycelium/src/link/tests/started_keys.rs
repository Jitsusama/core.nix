//! A start's answer that says a key this end doesn't know, read off
//! the link whole.
//!
//! A sprout's answer says the address its session is present as from
//! 10 December 2026, a key no end before then knows. An end from
//! before reads the answer by what it does know, as it reads any key
//! added since it was built: these hold that for the keys an end of
//! now doesn't know either.

use super::*;

// A link's end reads the other end's answer to a start whatever
// more it says, here an address and a key from after this build.
#[test]
fn a_start_answered_with_keys_this_end_doesnt_know_is_read_whole() {
    let line = json!({"Started": {"ask": 7, "reply": {"Ok": {"Started": {
        "machine": "tern",
        "held": "5e55",
        "folder": "/rows",
        "attach": ["mycelium", "--realm", "work", "attach", "5e55"],
        "address": "TEA001",
        "said_later": {"by": "an end built after this one"},
    }}}}})
    .to_string();

    let frame = serde_json::from_str::<Frame>(&line).expect("the frame reads");

    let Frame::Started {
        ask: 7,
        reply: Ok(Response::Started(started)),
    } = frame
    else {
        panic!("a start's answer: {frame:?}");
    };
    assert_eq!(
        (started.machine.as_str(), started.held.as_str()),
        ("tern", "5e55")
    );
    assert_eq!(started.folder, std::path::Path::new("/rows"));
    assert_eq!(started.attach.len(), 5, "{started:?}");
    assert_eq!(started.address.as_deref(), Some("TEA001"), "{started:?}");
}
