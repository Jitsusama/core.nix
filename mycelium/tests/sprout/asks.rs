//! The asks a node standing in kept, read as JSON: for the tests that
//! read more than one ask of a sprout, or count them. A program that
//! reads none leaves this out, so it is a file of its own that each
//! program using it names.

use std::sync::Mutex;

/// Each ask in `asked`, read as JSON, in the order asked.
pub fn asks_of(asked: &Mutex<Vec<String>>) -> Vec<serde_json::Value> {
    let asked = asked.lock().expect("the asks kept");
    asked
        .iter()
        .map(|ask| serde_json::from_str(ask).expect("an ask is JSON"))
        .collect()
}
