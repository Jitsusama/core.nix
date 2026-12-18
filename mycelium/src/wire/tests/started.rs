//! What a start's answer says of its starter: the word left out
//! wherever it isn't true, kept as the answer is passed on, and
//! no answer at all where it is anything but a yes.

use serde_json::{Value, json};

use crate::wire::Started;

/// A start's answer as a node says it, naming its machine, its
/// hold and the words that join it, and `more` beside them.
fn answered(more: &Value) -> Value {
    let mut said = json!({
        "machine": "tern",
        "held": "5e55aa01",
        "folder": "/work",
        "attach": ["mycelium", "attach", "5e55aa01"],
    });
    for (key, value) in more.as_object().expect("the keys said beside them") {
        said[key.as_str()] = value.clone();
    }
    said
}

/// `said` read as a start's answer and written again, as a node
/// that passes another's answer on writes it.
fn passed_on(said: &Value) -> Value {
    let read: Started = serde_json::from_value(said.clone()).expect("a start's answer reads");
    serde_json::to_value(&read).expect("it writes")
}

// A node from before the word says nothing of a start's starter,
// and most starts have one: the key is left out wherever it isn't
// true, so an answer reads the same from either node.
#[test]
fn a_start_answered_with_no_word_of_its_starter_is_written_with_none() {
    let bare = answered(&json!({}));
    assert_eq!(
        passed_on(&bare),
        bare,
        "an answer that says nothing of its starter is written as it was said"
    );
    assert_eq!(
        passed_on(&answered(&json!({"no_starter": false}))),
        bare,
        "one saying it has a starter is written with the key left out"
    );
}

// An agent no session is proved to stand behind asks a start, and
// the book names it no starter: no cell ends it after. The node
// says so in the start's answer, where its asker reads it.
#[test]
fn a_start_answered_as_having_no_starter_is_read_and_written_so() {
    let said = answered(&json!({"no_starter": true}));
    assert_eq!(
        passed_on(&said),
        said,
        "an answer saying its start has no starter keeps the word as it is passed on"
    );
}

// The word is a yes or nothing. An answer that says it as
// anything else is no answer.
#[test]
fn a_start_answered_with_a_starter_word_that_is_no_yes_does_not_read() {
    for other in [json!("yes"), json!(1), json!(null), json!({})] {
        let said = answered(&json!({"no_starter": other}));
        assert!(
            serde_json::from_value::<Started>(said).is_err(),
            "an answer whose `no_starter` is {other} is read as no answer"
        );
    }
}

// A link's end asks its node which holds on other machines its book
// names an address the starter of. The ask and its answer are read
// as they are written, and an entry of the answer is read past a
// key this build doesn't know, as a later node may say one.
#[test]
fn an_ask_of_the_holds_an_address_started_elsewhere_reads_as_it_is_written() {
    let asks = json!({"StartedOn": ["OAR001", "oar002"]});
    let read: crate::wire::Request = serde_json::from_value(asks.clone()).expect("an ask reads");
    assert_eq!(
        serde_json::to_value(&read).expect("it writes"),
        asks,
        "the ask is written as it was read, each address as it was said"
    );
    let holds = json!([
        {"machine": "tern", "held": "aa000001"},
        {"machine": "wren", "held": "aa000002"},
    ]);
    let mut later = holds.clone();
    later[0]["since"] = json!(7);
    let answer = json!({"StartedOn": {"OAR001": later}});
    let read: crate::wire::Response = serde_json::from_value(answer).expect("an answer reads");
    assert_eq!(
        serde_json::to_value(&read).expect("it writes"),
        json!({"StartedOn": {"OAR001": holds}}),
        "each hold by its machine and its id, in the order said, the unknown key read past"
    );
}
