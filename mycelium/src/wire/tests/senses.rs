//! What a machine asks to be told of what its cells sense, and what a
//! place that is no cell asks to sense of the node, as the socket
//! writes each ask and reads it back.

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

// A place's ask is the node's own words that a surface in another
// language writes by hand, so its shape is held here: the senses and
// the count read up to, the count left out read as none, and the
// answer one word before the lines it opens.
#[test]
fn a_places_sense_is_written_as_a_place_writes_it_by_hand() {
    let asked = Request::Sense {
        senses: vec!["cells/tern on=state".to_owned()],
        after: 7,
    };
    let written = serde_json::to_value(&asked).expect("it writes");
    assert_eq!(
        written,
        serde_json::json!({"Sense": {"senses": ["cells/tern on=state"], "after": 7}}),
        "the senses and the count read up to"
    );
    let unread = r#"{"Sense":{"senses":["machines/tern"]}}"#;
    assert_eq!(
        serde_json::from_str::<Request>(unread).expect("an ask reads"),
        Request::Sense {
            senses: vec!["machines/tern".to_owned()],
            after: 0
        },
        "a count left out is none"
    );
    assert_eq!(
        serde_json::to_value(Response::Sensing).expect("it writes"),
        serde_json::json!("Sensing"),
        "the answer is one word"
    );
}
