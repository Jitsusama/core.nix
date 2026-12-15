//! The tests of which node stops and starts machines: how a node
//! reads, of the machines its store holds at each look, whether each
//! that says it stops and starts them is heard, silent or unknown,
//! and whether the node itself is then the one to act.

use std::time::Duration;

use serde_json::json;
use tokio::time::Instant;

use super::super::{HEARD_WITHIN, Looks, Machine, Seen, Sources, acts, measure};

/// How long lies between two looks.
const LOOK: Duration = Duration::from_secs(60);

/// The machine `name` as a store holds it: its node saying that it
/// last looked at `minute` past an hour, or saying no such word.
fn saying(name: &str, minute: Option<u32>) -> Machine {
    let mut record = serde_json::to_value(measure(name, &Sources::nowhere())).expect("a record");
    if let Some(minute) = minute {
        record["stops_and_starts"] = json!({"looked": format!("2026-12-15T15:{minute:02}:00Z")});
    }
    serde_json::from_value(record).expect("a machine")
}

/// How `name` stands by itself, as [`Looks::seen`] says each.
fn stands(name: &str, seen: Seen) -> Vec<(String, Seen)> {
    vec![(name.to_owned(), seen)]
}

// A node that hears no other acts at its first look: else one node
// holding the sign-in would never start a machine a run waits on.
// Its own record in its store is read past, and so is a machine that
// says no such word.
#[test]
fn a_node_that_hears_no_other_acts_at_its_first_look() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[], began);
    assert!(
        acts("skiff", &looks.seen(began)),
        "wanted skiff to act with no machine in its store"
    );
    looks.see(&[saying("skiff", Some(0)), saying("heron", None)], began);
    assert!(
        acts("skiff", &looks.seen(began)),
        "wanted skiff to act beside its own record and a machine that says no such word"
    );
}

// A node met and not yet seen to change may look still or may be
// long gone, so while it stands unjudged no node acts, not even one
// that would be first by name.
#[test]
fn a_node_met_and_not_yet_seen_to_change_is_unknown_and_nobody_acts() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("tern", Some(0))], began);
    let seen = looks.seen(began);
    assert_eq!(seen, stands("tern", Seen::Unknown), "met at this look");
    assert!(
        !acts("skiff", &seen),
        "wanted skiff, first by name, to wait on one unknown"
    );
    assert!(
        !acts("wren", &seen),
        "wanted wren, last by name, to wait on one unknown"
    );
}

// Once its word is seen to change it is heard, and the one that acts
// is the first by name among the judging node and the heard.
#[test]
fn a_node_seen_to_change_is_heard_and_the_first_by_name_acts() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("skiff", Some(0))], began);
    looks.see(&[saying("skiff", Some(1))], began + LOOK);
    let seen = looks.seen(began + LOOK);
    assert_eq!(seen, stands("skiff", Seen::Heard), "seen to change");
    assert!(
        acts("heron", &seen),
        "wanted heron to act, first by name beside skiff"
    );
    assert!(
        !acts("tern", &seen),
        "wanted tern to leave it to skiff, first by name"
    );
}

// A word that changed and then stands is heard until three minutes
// have passed since it changed, and silent from then: a node gone
// silent is passed over, and the next by name acts.
#[test]
fn a_node_whose_word_stands_three_minutes_is_silent_and_passed_over() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("heron", Some(0))], began);
    let changed = began + LOOK;
    looks.see(&[saying("heron", Some(1))], changed);
    let last = changed + HEARD_WITHIN - Duration::from_secs(1);
    looks.see(&[saying("heron", Some(1))], last);
    assert_eq!(
        looks.seen(last),
        stands("heron", Seen::Heard),
        "a second short of three minutes"
    );
    assert!(
        !acts("skiff", &looks.seen(last)),
        "wanted skiff to leave it to heron while heron is heard"
    );
    let over = changed + HEARD_WITHIN;
    assert_eq!(
        looks.seen(over),
        stands("heron", Seen::Silent),
        "at three minutes"
    );
    assert!(
        acts("skiff", &looks.seen(over)),
        "wanted skiff to act once heron is silent"
    );
}

// A word met and never seen to change stands unknown for three
// minutes and is silent from then, so a record kept of a node long
// gone holds the others at most that long.
#[test]
fn a_node_never_seen_to_change_is_silent_after_three_minutes() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("heron", Some(0))], began);
    let last = began + HEARD_WITHIN - Duration::from_secs(1);
    assert_eq!(
        looks.seen(last),
        stands("heron", Seen::Unknown),
        "a second short of three minutes"
    );
    let over = began + HEARD_WITHIN;
    assert_eq!(
        looks.seen(over),
        stands("heron", Seen::Silent),
        "at three minutes"
    );
    assert!(
        acts("skiff", &looks.seen(over)),
        "wanted skiff to act once the one never seen to change is silent"
    );
}

// No clock of the other machine is held against this one's: a word
// that steps back has changed as one that steps on has, and a silent
// node whose word changes is heard again.
#[test]
fn a_looked_that_steps_back_counts_as_changed() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("heron", Some(5))], began);
    let silent = began + HEARD_WITHIN;
    looks.see(&[saying("heron", Some(5))], silent);
    assert_eq!(
        looks.seen(silent),
        stands("heron", Seen::Silent),
        "unchanged"
    );
    looks.see(&[saying("heron", Some(3))], silent + LOOK);
    assert_eq!(
        looks.seen(silent + LOOK),
        stands("heron", Seen::Heard),
        "a word two minutes earlier than the last"
    );
}

// A node that says the word no more is judged no longer, yet it
// stays met while the store holds its record. Said again unchanged
// it is no node met anew: else a record that drops the word for one
// look and says it again would stand unknown look after look, and
// hold every node that hears it from acting.
#[test]
fn a_node_that_says_the_word_no_more_is_judged_no_longer_and_is_met_still() {
    let began = Instant::now();
    let mut looks = Looks::default();
    let both = |heron: Option<u32>| [saying("heron", heron), saying("kite", Some(0))];
    let each = |heron: Seen, kite: Seen| [stands("heron", heron), stands("kite", kite)].concat();
    looks.see(&both(Some(0)), began);
    assert_eq!(
        looks.seen(began),
        each(Seen::Unknown, Seen::Unknown),
        "both met at the first look"
    );
    let next = began + LOOK;
    looks.see(&both(None), next);
    assert_eq!(
        looks.seen(next),
        stands("kite", Seen::Unknown),
        "heron says no such word"
    );
    looks.see(&both(Some(0)), next + LOOK);
    let over = began + HEARD_WITHIN;
    assert_eq!(
        looks.seen(over),
        each(Seen::Silent, Seen::Silent),
        "three minutes from heron's first sight, its word as it was"
    );
    assert!(
        acts("skiff", &looks.seen(over)),
        "wanted skiff held no longer by a record that dropped the word for a look"
    );
}

// One that says the word again, another than it last said, is heard:
// its node looked meanwhile.
#[test]
fn a_node_that_says_the_word_again_changed_is_heard() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("heron", Some(0))], began);
    looks.see(&[saying("heron", None)], began + LOOK);
    let again = began + LOOK + LOOK;
    looks.see(&[saying("heron", Some(2))], again);
    assert_eq!(
        looks.seen(again),
        stands("heron", Seen::Heard),
        "its word two minutes on from the one it last said"
    );
}

// The rule whole, of what a node has seen: one unknown holds it
// whatever else it hears; the silent and its own name are read past;
// and it acts where it is first by name among itself and the heard.
#[test]
fn a_node_acts_where_none_is_unknown_and_it_is_first_among_itself_and_the_heard() {
    let seen = |others: &[(&str, Seen)]| -> Vec<(String, Seen)> {
        (others.iter())
            .map(|(name, seen)| ((*name).to_owned(), *seen))
            .collect()
    };
    for (others, wanted, why) in [
        (&[][..], true, "none said the word"),
        (&[("tern", Seen::Heard)][..], true, "the one heard is later"),
        (&[("heron", Seen::Heard)][..], false, "one heard is earlier"),
        (
            &[("heron", Seen::Silent)][..],
            true,
            "the earlier is silent",
        ),
        (
            &[("heron", Seen::Silent), ("tern", Seen::Unknown)][..],
            false,
            "one later by name is unknown",
        ),
        (
            &[("skiff", Seen::Unknown), ("tern", Seen::Heard)][..],
            true,
            "its own name is read past, unknown or not",
        ),
        (
            &[("Tern", Seen::Heard)][..],
            false,
            "names are held byte against byte, so a capital is earlier",
        ),
    ] {
        assert_eq!(acts("skiff", &seen(others)), wanted, "{why}: {others:?}");
    }
}

// Two nodes that don't hear each other both act: the known cost of
// each judging by its own store, which a machine that stops only on
// its own word bounds.
#[test]
fn two_nodes_that_dont_hear_each_other_both_act() {
    let began = Instant::now();
    for own in ["heron", "skiff"] {
        let mut looks = Looks::default();
        looks.see(&[saying(own, Some(0))], began);
        looks.see(&[saying(own, Some(1))], began + LOOK);
        assert!(
            acts(own, &looks.seen(began + LOOK)),
            "wanted {own} to act, hearing no other"
        );
    }
}

// A machine whose record the store holds no longer is forgotten, and
// met anew where the store holds it again: what a node keeps of the
// others is bounded by the records it holds.
#[test]
fn a_node_whose_record_is_gone_is_forgotten_and_met_anew() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("heron", Some(0))], began);
    looks.see(&[saying("heron", Some(1))], began + LOOK);
    let gone = began + LOOK + LOOK;
    looks.see(&[], gone);
    assert_eq!(looks.seen(gone), Vec::new(), "its record is gone");
    let back = gone + LOOK;
    looks.see(&[saying("heron", Some(1))], back);
    assert_eq!(
        looks.seen(back),
        stands("heron", Seen::Unknown),
        "its word of before forgotten with its record"
    );
}
