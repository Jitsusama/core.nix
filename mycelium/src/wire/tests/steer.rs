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

// A steer says which surface asks it in one word beside its
// address, and the socket writes the word back as it read it. One
// that says none writes none, and one that names it as nothing
// names none.
#[test]
fn a_steer_says_the_surface_that_asks_it_and_writes_it_back() {
    let asked = with(steer(), "Steer", "surface", json!("launcher"));
    let read = serde_json::from_value::<Request>(asked.clone());
    let read = read.expect("wanted a steer that names its surface read");
    assert_eq!(
        serde_json::to_value(&read).expect("a steer writes"),
        asked,
        "wanted the surface written back as it was read"
    );
    let bare = serde_json::from_value::<Request>(steer()).expect("a steer reads");
    assert_eq!(
        serde_json::to_value(&bare).expect("a steer writes"),
        steer(),
        "wanted a steer that names no surface to write none"
    );
    let nothing = with(steer(), "Steer", "surface", Value::Null);
    assert_eq!(
        serde_json::from_value::<Request>(nothing).expect("wanted nothing read as none"),
        bare,
        "wanted a surface named as nothing read as none named"
    );
}

// A surface said as anything but text, or twice, is no word a node
// could prove or drop: such a line is no steer at all.
#[test]
fn a_steer_that_names_its_surface_as_no_text_or_twice_is_no_request() {
    for wrong in [json!(7), json!(["launcher"]), json!({"is": "launcher"})] {
        let asked = with(steer(), "Steer", "surface", wrong.clone());
        let read = serde_json::from_value::<Request>(asked);
        assert!(
            read.is_err(),
            "wanted no request read of a surface said as {wrong}: {read:?}"
        );
    }
    let twice = r#"{"Steer":{"address":"HERE01","steer":{"text":"carry on"},
                   "surface":"launcher","surface":"portal"}}"#;
    let read = serde_json::from_str::<Request>(twice);
    assert!(
        read.is_err(),
        "wanted no request read of a steer that names its surface twice: {read:?}"
    );
}

// The answer of a steer names the surface the node laid on its
// line, and the socket writes it back as it read it; an answer
// that names none writes none.
#[test]
fn a_steers_answer_names_the_surface_laid_on_its_line_and_writes_it_back() {
    let answered = with(steered(), "Steered", "surface", json!("launcher"));
    let read = serde_json::from_value::<Response>(answered.clone());
    let read = read.expect("wanted an answer that names a surface read");
    assert_eq!(
        serde_json::to_value(&read).expect("an answer writes"),
        answered,
        "wanted the surface written back as it was read"
    );
    let bare = serde_json::from_value::<Response>(steered()).expect("an answer reads");
    assert_eq!(
        serde_json::to_value(&bare).expect("an answer writes"),
        steered(),
        "wanted an answer that names no surface to write none"
    );
}
