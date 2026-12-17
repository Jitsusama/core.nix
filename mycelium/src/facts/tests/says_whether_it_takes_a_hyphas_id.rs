//! The tests of the fact a machine says of whether its node's build
//! reads a hypha's id under `HYPH`: that it follows the reader and
//! is no constant, that a node alone asks its reader and a measure
//! says what its sources hold, how a machine says it, and that
//! only true is heard as a yes of another machine, by each reader.

use std::cell::RefCell;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};

use super::hears_a_word_of_any_shape::named;
use super::hears_each_key_in_any_shape::kept_by_each;
use super::notes_what_it_reads_as_none::noted;
use crate::facts::{Machine, Sources, TakesHyph, measure};
use crate::share::ledger::is_quest;

/// The key a machine says it under.
const KEY: &str = "takes_hyph";

// The fact is no constant: it is what the reader answers of a
// hypha's id, so a reader that takes one has the machine say it and
// one that doesn't has it say nothing; and what the reader is asked
// is an id under HYPH that, named a quest's, this build's own reader
// takes, so the asking fails for no reason but the name.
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
    assert!(
        asked.starts_with("HYPH-"),
        "the reader is asked an id under HYPH: {asked}"
    );
    assert!(
        is_quest(&asked.replacen("HYPH", "QEST", 1)),
        "what the reader is asked is an id it takes but for its name: {asked}"
    );
}

// A node alone asks its build's reader: the sources a node gathers
// hold what the reader answers of a hypha's id, and those of any
// other program that measures hold no yes, so the end of a link
// that measures for a node that gives it no answer says nothing of
// a build that isn't its node's.
#[test]
fn a_node_alone_asks_its_builds_reader_and_no_other_program_says_it() {
    let builds = crate::take::Given::here(Path::new("/nowhere"), "tern", Arc::new(|| ()));
    assert_eq!(
        Sources::taking(&builds).takes_hyph,
        TakesHyph::by(is_quest),
        "a node's sources hold what this build's reader answers of a hypha's id"
    );
    for (whose, sources) in [
        ("a program that is no node", Sources::here()),
        ("one measured from nowhere", Sources::nowhere()),
    ] {
        assert_eq!(
            sources.takes_hyph,
            TakesHyph::Unread,
            "the sources of {whose} hold no yes of a node's reader"
        );
    }
}

// This build's reader takes a hypha's id under HYPH, so what a node
// of this build gathers holds a yes: a build whose reader stopped
// taking one would have every node of it say nothing, and whoever
// asks a machine before writing it such an id would never write one.
#[test]
fn this_builds_reader_takes_a_hyphas_id_so_a_node_of_it_holds_a_yes() {
    let builds = crate::take::Given::here(Path::new("/nowhere"), "tern", Arc::new(|| ()));
    assert_eq!(
        Sources::taking(&builds).takes_hyph,
        TakesHyph::Read,
        "a node's sources hold a yes, since this build's reader takes a hypha's id"
    );
}

// A measure says what its sources hold of it, and a machine says
// that as true under the key where it takes one and as nothing
// there where it doesn't, as a node from before the word.
#[test]
fn a_measure_says_what_its_sources_hold_as_true_or_as_nothing() {
    let said = |takes: TakesHyph| {
        let sources = Sources {
            takes_hyph: takes,
            ..Sources::nowhere()
        };
        let machine = measure("tern", &sources);
        assert_eq!(
            machine.takes_hyph, takes,
            "the fact measured is the one its sources hold"
        );
        serde_json::to_value(machine).expect("a record")
    };
    let (read, unread) = (said(TakesHyph::Read), said(TakesHyph::Unread));
    assert_eq!(read.get(KEY), Some(&json!(true)), "it takes one: true");
    assert_eq!(unread.get(KEY), None, "it doesn't: no key is said");
}

// What another node said is a yes only as true, by each reader a
// record is read by, the ones that hold it whole first among them:
// a record that says nothing, false, or a word in another shape,
// the private name's map over true or over its text among those, is
// read as no, and the rest of the record is read with it. Each word
// that is no yes, no and nothing is noted too, so the log is told
// of the shapes nearest a yes that a newer node may say.
#[test]
fn only_true_is_heard_as_a_yes() {
    for (reader, kept) in kept_by_each(KEY, "true") {
        assert_eq!(kept, json!(true), "true read from {reader} is a yes");
    }
    let (under_name, text_under_name) = (named("true"), named("\"true\""));
    let words = ["false", "null", "\"true\"", "1", "[true]", "{}"];
    for word in words.into_iter().chain([&*under_name, &*text_under_name]) {
        for (reader, kept) in kept_by_each(KEY, word) {
            assert_eq!(kept, Value::Null, "{word} read from {reader} is no yes");
        }
        let odd = !["false", "null"].contains(&word);
        assert_eq!(
            noted(KEY, word),
            if odd { vec![KEY] } else { Vec::new() },
            "{word} is noted where it is a word not read, and not where it is a no or nothing"
        );
    }
    let mut nothing = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    let said = nothing.as_object_mut().expect("a record is one object");
    said.remove(KEY);
    let record = Value::Object(said.clone()).to_string();
    let machine: Machine = serde_json::from_str(&record)
        .unwrap_or_else(|why| panic!("{record} costs the record: {why}"));
    assert_eq!(
        machine.takes_hyph,
        TakesHyph::Unread,
        "a record that says nothing of it is no yes"
    );
}
