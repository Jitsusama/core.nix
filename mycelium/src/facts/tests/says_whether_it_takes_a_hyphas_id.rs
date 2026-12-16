//! The tests of the fact a machine says of whether its node's build
//! reads a hypha's id under `HYPH`: that it follows the reader and
//! is no constant, how a machine says it, and that only true is
//! heard as a yes of another machine.

use std::cell::RefCell;

use serde_json::{Value, json};

use super::hears_a_word_of_any_shape::said_alone;
use crate::facts::takes::A_HYPHAS;
use crate::facts::{Machine, Sources, TakesHyph, measure};

/// The key a machine says it under.
const KEY: &str = "takes_hyph";

// The fact is no constant: it is what the reader answers of a
// hypha's id, so a reader that takes one has the machine say it and
// one that doesn't has it say nothing; and what the reader is asked
// is an id under HYPH in the shape a quest's has.
#[test]
fn the_fact_follows_what_the_reader_answers_of_a_hyphas_id() {
    let (read, unread) = (TakesHyph::by(|_| true), TakesHyph::by(|_| false));
    assert_eq!(
        read,
        TakesHyph::Read,
        "a reader that takes it: the fact is so"
    );
    assert_eq!(
        unread,
        TakesHyph::Unread,
        "a reader that doesn't: it is not"
    );
    let asked = RefCell::new(String::new());
    let took = TakesHyph::by(|id| {
        asked.replace(id.to_owned());
        true
    });
    assert_eq!(
        took,
        TakesHyph::Read,
        "the reader that kept its asking said yes"
    );
    let asked = asked.into_inner();
    assert_eq!(
        asked.split('-').map(str::len).collect::<Vec<_>>(),
        [4, 8, 6],
        "the reader is asked a name, a date and six letters: {asked}"
    );
    assert!(
        asked.starts_with("HYPH-"),
        "the reader is asked an id under HYPH: {asked}"
    );
}

// A measure says what this build's own reader answers, whichever
// that is: the fact a machine says is the reader's answer.
#[test]
fn a_measure_says_what_this_builds_reader_answers() {
    let machine = measure("tern", &Sources::nowhere());
    assert_eq!(
        bool::from(machine.takes_hyph),
        crate::share::ledger::is_quest(A_HYPHAS),
        "a machine says it takes a hypha's id exactly where its build reads one"
    );
}

// A machine that takes one says true under the key, and one that
// doesn't says nothing there, as a node from before the word.
#[test]
fn a_machine_says_true_where_it_takes_one_and_nothing_where_it_doesnt() {
    let said = |takes: TakesHyph| {
        let mut machine = measure("tern", &Sources::nowhere());
        machine.takes_hyph = takes;
        serde_json::to_value(machine).expect("a record")
    };
    let (read, unread) = (said(TakesHyph::Read), said(TakesHyph::Unread));
    assert_eq!(read.get(KEY), Some(&json!(true)), "it takes one: true");
    assert_eq!(unread.get(KEY), None, "it doesn't: no key is said");
}

// What another node said is a yes only as true: a record that says
// nothing, false, or a word in another shape is read as no, and
// the rest of the record is read with it.
#[test]
fn only_true_is_heard_as_a_yes() {
    let heard = |record: &str| {
        let machine: Machine = serde_json::from_str(record)
            .unwrap_or_else(|why| panic!("{record} costs the record: {why}"));
        assert_eq!(machine.name, "tern", "the rest of the record with it");
        machine.takes_hyph
    };
    let yes = heard(&said_alone(KEY, "true"));
    assert_eq!(yes, TakesHyph::Read, "true is a yes");
    for word in ["false", "null", "\"true\"", "1", "[true]", "{}"] {
        let no = heard(&said_alone(KEY, word));
        assert_eq!(no, TakesHyph::Unread, "{word} is no yes");
    }
    let mut nothing = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    let said = nothing.as_object_mut().expect("a record is one object");
    said.remove(KEY);
    assert_eq!(
        heard(&Value::Object(said.clone()).to_string()),
        TakesHyph::Unread,
        "a record that says nothing of it is no yes"
    );
}
