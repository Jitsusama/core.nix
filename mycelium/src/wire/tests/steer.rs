//! Which surface asks a steer, as the socket reads the ask and its
//! answer and writes each back.

use serde_json::{Value, json};

use crate::wire::{Request, Response};

/// A steer of the person's words, as a client asks one.
fn steer() -> Value {
    json!({"Steer": {"address": "HERE01", "steer": {"text": "carry on", "from": "person"}}})
}

/// The answer of a steer told on skiff.
fn steered() -> Value {
    json!({"Steered": {"machine": "skiff"}})
}

/// `said` with `key` laid as `value` inside its one word, `word`.
fn with(mut said: Value, word: &str, key: &str, value: Value) -> Value {
    let inside = said.get_mut(word).and_then(Value::as_object_mut);
    let inside = inside.unwrap_or_else(|| panic!("wanted an object under {word}"));
    inside.insert(key.to_owned(), value);
    said
}

// A node reads a steer that bears a key it doesn't know as one
// without the key, and a client reads its answer so too: so a build
// from before a word passes the word over and refuses nothing.
#[test]
fn a_key_its_reader_doesnt_know_is_passed_over_in_a_steer_and_its_answer() {
    let later = json!("a word of a later build");
    let asked = with(steer(), "Steer", "of-a-later-build", later.clone());
    assert_eq!(
        serde_json::from_value::<Request>(asked).expect("wanted the steer read"),
        serde_json::from_value::<Request>(steer()).expect("a steer reads"),
        "wanted a steer bearing an unknown key read as one without it"
    );
    let answered = with(steered(), "Steered", "of-a-later-build", later);
    assert_eq!(
        serde_json::from_value::<Response>(answered).expect("wanted the answer read"),
        serde_json::from_value::<Response>(steered()).expect("an answer reads"),
        "wanted an answer bearing an unknown key read as one without it"
    );
}
