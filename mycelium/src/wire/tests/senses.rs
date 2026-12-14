//! What a machine asks to be told of what its cells sense, as the
//! socket writes the ask and reads it back.

use crate::wire::{Request, Response};

// The ask and its answer are to say machine where they say room, and a
// node may be a build older or newer than the end that asks it, so the
// words move readers first: each reads either and writes the older,
// which every node reads, until no node runs that knows the older
// alone.
#[test]
fn a_machines_senses_and_what_it_is_told_read_by_either_word_and_write_the_older() {
    let ask = |said: &str| serde_json::from_str::<Request>(said).expect("an ask reads");
    let older = ask(r#"{"RoomSenses":{"room":"tern","source":"threads","units":[]}}"#);
    let later = ask(r#"{"MachineSenses":{"machine":"tern","source":"threads","units":[]}}"#);
    assert_eq!(later, older, "the later words read as the older");
    let written = serde_json::to_value(&later).expect("it writes");
    assert_eq!(
        written,
        serde_json::to_value(&older).expect("it writes"),
        "and write as the older"
    );
    assert_eq!(
        written["RoomSenses"]["room"],
        serde_json::json!("tern"),
        "the machine is written under the older key"
    );
    let told = |said: &str| serde_json::from_str::<Response>(said).expect("an answer reads");
    let older = told(r#"{"RoomSensed":{"lines":[],"count":4}}"#);
    let later = told(r#"{"MachineSensed":{"lines":[],"count":4}}"#);
    assert_eq!(later, older, "its answer's later word reads as the older");
    let written = serde_json::to_value(&later).expect("it writes");
    assert_eq!(
        written["RoomSensed"]["count"],
        serde_json::json!(4),
        "and writes as the older"
    );
}
