//! What the cases of a word a machine declares as `true` alone
//! share: a declaration read with one word beside the rest, what it
//! says of itself written out again, and the shapes of a word that
//! say nothing.

use serde_json::{Value, json};

use super::super::Declared;

/// What a machine declares, read as a node reads its file, where it
/// says `word` under `key` beside the rest, and nothing more where
/// `word` is none.
pub(super) fn read_saying(key: &str, word: Option<&Value>) -> Declared {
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
        said.insert(key.to_owned(), word.clone());
    }
    serde_json::from_value(Value::Object(said)).expect("what the machine declares reads")
}

/// What `read` says of itself written out again, as its node says it
/// to its realm.
pub(super) fn said_again(read: &Declared) -> Value {
    serde_json::to_value(read).expect("what was read says itself")
}

/// Each shape a word may be said in that isn't `true` alone, and
/// none of it, with what a case calls it: a node reads every one as
/// the word unsaid.
pub(super) fn unsaid() -> [(&'static str, Option<Value>); 7] {
    [
        ("no word of it", None),
        ("a null", Some(Value::Null)),
        ("a false", Some(json!(false))),
        ("the word true as text", Some(json!("true"))),
        ("a one", Some(json!(1))),
        ("a list holding true", Some(json!([true]))),
        ("a map", Some(json!({"realm": "personal"}))),
    ]
}
