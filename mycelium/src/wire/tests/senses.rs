//! What a machine asks to be told of what its cells sense, and what a
//! place that is no cell asks to sense of the node, as the socket
//! writes each ask and reads it back.

use std::collections::BTreeMap;

use crate::wire::{MachineSenses, Request, Response};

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
    let asked = Request::Sense(crate::wire::SenseAsked {
        senses: vec!["cells/tern on=state".to_owned()],
        after: 7,
    });
    let written = serde_json::to_value(&asked).expect("it writes");
    assert_eq!(
        written,
        serde_json::json!({"Sense": {"senses": ["cells/tern on=state"], "after": 7}}),
        "the senses and the count read up to"
    );
    let unread = r#"{"Sense":{"senses":["machines/tern"]}}"#;
    assert_eq!(
        serde_json::from_str::<Request>(unread).expect("an ask reads"),
        Request::Sense(crate::wire::SenseAsked {
            senses: vec!["machines/tern".to_owned()],
            after: 0
        }),
        "a count left out is none"
    );
    assert_eq!(
        serde_json::to_value(Response::Sensing).expect("it writes"),
        serde_json::json!("Sensing"),
        "the answer is one word"
    );
}

// J181AW's 14e6c0d2 and KP0L6A's afd99a88, 6 December 2026: a node
// asked what a room senses couldn't tell a later ask of a source
// from the one it took the place of, nor one link's asks from the
// next's, since the request said neither the ask's number nor its
// link.
#[test]
fn a_worker_machines_senses_say_their_asks_number_and_when_their_link_opened() {
    let asked = Request::MachineSenses(MachineSenses {
        machine: "tern".to_owned(),
        source: "threads".to_owned(),
        units: vec!["threads/harbour/channels/1".to_owned()],
        after: 7,
        ask: 3,
        opened: 1_796_500_000_000,
        fences: BTreeMap::new(),
    });
    let written = serde_json::to_value(&asked).expect("it writes");
    assert_eq!(
        written["RoomSenses"]["ask"],
        serde_json::json!(3),
        "the number the room's end gave the ask"
    );
    assert_eq!(
        written["RoomSenses"]["opened"],
        serde_json::json!(1_796_500_000_000_i64),
        "and when the link it came over opened"
    );
    assert_eq!(
        serde_json::from_value::<Request>(written).expect("it reads back"),
        asked,
        "both read back as said"
    );
    let older = r#"{"RoomSenses":{"room":"tern","source":"threads","units":[]}}"#;
    assert_eq!(
        serde_json::from_str::<Request>(older).expect("an older end's reads"),
        Request::MachineSenses(MachineSenses {
            machine: "tern".to_owned(),
            source: "threads".to_owned(),
            units: Vec::new(),
            after: 0,
            ask: 0,
            opened: 0,
            fences: BTreeMap::new(),
        }),
        "one an end built before the words wrote reads as nought of each"
    );
}

// A row of 10 December 2026: the fence each unit's cell runs in on
// a room is said by the unit, in the words a fence reads by, and
// none is written where none is said.
#[test]
fn a_worker_machines_senses_say_the_fence_of_each_units_cell_and_write_none_unsaid() {
    use crate::declared::Kind;
    let fenced = BTreeMap::from([
        ("threads/harbour/channels/1".to_owned(), Kind::None),
        ("threads/harbour/channels/2".to_owned(), Kind::Strict),
    ]);
    let asked = |fences: BTreeMap<String, Kind>| {
        Request::MachineSenses(MachineSenses {
            machine: "tern".to_owned(),
            source: "threads".to_owned(),
            units: vec!["threads/harbour/channels/1".to_owned()],
            after: 7,
            ask: 3,
            opened: 1_796_500_000_000,
            fences,
        })
    };
    let written = serde_json::to_value(asked(fenced.clone())).expect("it writes");
    assert_eq!(
        written["RoomSenses"]["fences"],
        serde_json::json!({
            "threads/harbour/channels/1": "none",
            "threads/harbour/channels/2": "strict",
        }),
        "each unit's fence by the unit, in a fence's own words"
    );
    assert_eq!(
        serde_json::from_value::<Request>(written).expect("it reads back"),
        asked(fenced),
        "and reads back as said"
    );
    let unsaid = serde_json::to_value(asked(BTreeMap::new())).expect("it writes");
    assert_eq!(
        unsaid["RoomSenses"].get("fences"),
        None,
        "none is written where none is said, so an older node reads it as before"
    );
    let unknown = r#"{"RoomSenses":{"room":"tern","source":"threads","units":[],"fences":{"threads/harbour/channels/1":"loose"}}}"#;
    assert!(
        serde_json::from_str::<Request>(unknown).is_err(),
        "a fence of a word this end doesn't know fails the ask whole, as the page says"
    );
}
