//! Which session asked a start: the id of the asking session, as its
//! own machine's node proved it, said as `asker` among who asked the
//! start, as the socket reads it and writes it back.

use serde_json::json;

use super::behind::{words, written_of};

/// Who asked a start, the cell OSPREY, saying `more` after the hash
/// of its seed, each key as written.
fn asked_by_osprey(more: &str) -> String {
    let words = words();
    format!(r#"{{"by":{{"cell":"OSPREY"}},"at":1,"words":"{words}"{more}}}"#)
}

// An agent may read the entries of a session it started itself, so
// a start carries, among who asked it, which session did: an id of
// 1 to 64 lowercase letters, digits and dashes, written back as it
// was read.
#[test]
fn a_start_says_which_session_asked_it_and_writes_it_back() {
    let longest = "a".repeat(64);
    for id in ["s-osprey-01", "7", longest.as_str()] {
        let written = written_of(&asked_by_osprey(&format!(r#","asker":"{id}""#)));
        assert_eq!(
            written.get("asker"),
            Some(&json!(id)),
            "wanted the asking session written back as it was read: {written}"
        );
        assert_eq!(
            written.get("by"),
            Some(&json!({"cell": "OSPREY"})),
            "wanted who asked to stand beside it: {written}"
        );
    }
}
