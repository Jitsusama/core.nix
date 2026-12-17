//! A machine declares that its node takes a bulk stream, and a node
//! reads that of the machine it would carry to.

use serde_json::{Value, json};

use super::super::{Declared, takes_bulk};

/// What a machine declares, read as a node reads its file, where it
/// says `word` of taking a bulk stream beside the rest, and nothing
/// of it where `word` is none.
fn read_saying(word: Option<&Value>) -> Declared {
    let mut said = serde_json::Map::new();
    for (key, rest) in [
        ("reach", json!(["internet"])),
        ("outlives", json!([])),
        ("costs_money", json!(false)),
        ("taints", json!([])),
    ] {
        said.insert(key.to_owned(), rest);
    }
    if let Some(word) = word {
        said.insert("takes_bulk".to_owned(), word.clone());
    }
    serde_json::from_value(Value::Object(said)).expect("what the machine declares reads")
}

/// What `read` says of itself written out again, as its node says it
/// to its realm.
fn said_again(read: &Declared) -> Value {
    serde_json::to_value(read).expect("what was read says itself")
}

// A carry's leaving session packs its scratch in parts only where
// the machine it goes to lands a bulk stream, which that machine's
// built configuration alone can say: `takes_bulk`, said as `true`.
// Its node says the word on to its realm as it read it, and the node
// that orders a carry there reads it of that machine's own record.
#[test]
fn a_machine_that_says_its_node_takes_a_bulk_stream_is_read_so_and_says_it_again() {
    let read = read_saying(Some(&json!(true)));
    assert_eq!(
        said_again(&read).get("takes_bulk"),
        Some(&json!(true)),
        "wanted the word said again as it was declared"
    );
    assert!(
        takes_bulk(Some(&read)),
        "wanted a machine that declares the word read as taking a bulk stream"
    );
}

// A machine built before the word says nothing of it, and a later
// build may say it in a shape this one doesn't read. Read as taking
// a bulk stream, either would have a session pack its scratch in
// parts for a road that ends in a refusal, so each takes none; a
// machine nothing is known of takes none either. The odd shape
// spoils nothing else the machine declares, and isn't said on.
#[test]
fn a_machine_from_before_the_word_or_saying_it_in_another_shape_takes_no_bulk_stream() {
    assert!(
        !takes_bulk(None),
        "wanted a machine nothing is known of read as taking none"
    );
    for (what, word) in [
        ("no word of it", None),
        ("a null", Some(Value::Null)),
        ("a false", Some(json!(false))),
        ("the word true as text", Some(json!("true"))),
        ("a one", Some(json!(1))),
        ("a list holding true", Some(json!([true]))),
        ("a map", Some(json!({"realm": "personal"}))),
    ] {
        let read = read_saying(word.as_ref());
        assert!(
            !takes_bulk(Some(&read)),
            "wanted a machine that says {what} read as taking no bulk stream"
        );
        let said = said_again(&read);
        assert_eq!(
            said.get("takes_bulk"),
            None,
            "wanted nothing said on of taking a bulk stream by {what}"
        );
        assert_eq!(
            said.get("reach"),
            Some(&json!(["internet"])),
            "wanted the rest to stand beside {what}"
        );
    }
}
