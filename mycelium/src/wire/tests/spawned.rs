//! What a pi host says of its spawner and what a session's tender says
//! of itself, as the socket reads each ask and writes its answer.

use crate::wire::{Request, Response, Spawned, Tends};

#[test]
fn a_spawner_is_said_and_answered_as_the_protocol_writes_it() {
    let said = r#"{"Spawned":{"pid":82,"started":5,"session":"s-one"}}"#;
    assert_eq!(
        serde_json::from_str::<Request>(said).expect("a spawner's word reads"),
        Request::Spawned(Spawned {
            pid: 82,
            started: 5,
            session: "s-one".to_owned(),
        }),
        "{said}"
    );
    assert_eq!(
        serde_json::to_string(&Response::Spawned).expect("its answer writes"),
        r#""Spawned""#,
        "the answer is the bare word"
    );
}

// Read from the bytes a tender writes and the bytes it is answered
// in, since a tender is no Rust and holds neither by a name of ours.
#[test]
fn a_tenders_word_is_said_and_answered_as_the_protocol_writes_it() {
    let said = r#"{"Tends":{"session":"s-one"}}"#;
    let tends = serde_json::from_str::<Request>(said).expect("a tender's word reads");
    assert_eq!(
        serde_json::to_string(&tends).expect("it writes"),
        said,
        "and is written back as it was read"
    );
    let answered = r#""Tends""#;
    let answer = serde_json::from_str::<Response>(answered).expect("its answer reads");
    assert_eq!(
        serde_json::to_string(&answer).expect("its answer writes"),
        answered,
        "the answer is the bare word"
    );
}

// A session's id is 36 bytes of letters, digits and dashes. A tender
// names one in a word a refusal can say back whole and a log can hold
// on one line, so nothing else is a session to tend.
#[test]
fn a_tender_names_a_session_in_a_plain_word_of_256_bytes_at_most() {
    for plain in ["s-one", "0199a3f2-7c1e-7b40-9d55-6f1c2a3b4c5d", "a.b_c"] {
        assert!(Tends::names_one(plain), "{plain} names one");
    }
    assert!(Tends::names_one(&"k".repeat(256)), "256 bytes name one");
    for other in [
        String::new(),
        "k".repeat(257),
        "s one".to_owned(),
        "s/one".to_owned(),
        "s\none".to_owned(),
        "sé".to_owned(),
    ] {
        assert!(!Tends::names_one(&other), "{other:?} names none");
    }
}
