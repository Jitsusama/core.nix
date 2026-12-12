//! The tests of the word a machine says of its node: that it keeps
//! a start as one nobody attends.

use serde_json::{Value, json};

use super::super::{Machine, Sources, measure};

/// The word, as a machine's record keeps it.
const WORD: &str = "keeps_unattended";

/// Skiff as this build measures it, as a record keeps it.
fn measured() -> Value {
    serde_json::to_value(measure("skiff", &Sources::nowhere())).expect("a machine is JSON")
}

/// What a record says of the word once read and written again,
/// where it said `said` of it, or nothing of it where `said` is
/// none: none where it then says nothing.
fn kept(said: Option<Value>) -> Option<Value> {
    let mut record = measured();
    let fields = record.as_object_mut().expect("a record is an object");
    fields.remove(WORD);
    if let Some(said) = said {
        fields.insert(WORD.to_owned(), said);
    }
    let read: Machine =
        serde_json::from_value(record).expect("a record reads whatever it says of the word");
    let written = serde_json::to_value(read).expect("a machine is JSON");
    written.get(WORD).cloned()
}

// The lead's ruling of 12 December 2026: the word is said by the
// program that would begin the start, as its build says, so a link's
// end that measures alone says it as its node does. By hand: with
// the measure leaving the word untold, this fails.
#[test]
fn a_machine_measured_says_its_node_keeps_a_start_as_one_nobody_attends() {
    assert_eq!(
        measured().get(WORD),
        Some(&json!(true)),
        "this build's node keeps the word, and its measure doesn't say so"
    );
}

// A word that is anything but `true` costs its record only the word:
// it reads as untold and is written again as nothing, so no node is
// taken to keep the word on a word this build can't read. The rows
// after the first hold on a build from before the word too, which
// drops whatever a record says of it.
#[test]
fn a_record_keeps_the_word_where_it_says_true_and_reads_any_other_as_untold() {
    for (said, kept_as) in [
        (Some(json!(true)), Some(json!(true))),
        (None, None),
        (Some(json!(false)), None),
        (Some(json!("yes")), None),
        (Some(json!(1)), None),
        (Some(Value::Null), None),
    ] {
        assert_eq!(
            kept(said.clone()),
            kept_as,
            "a record that said {said:?} of the word is written again otherwise"
        );
    }
}
