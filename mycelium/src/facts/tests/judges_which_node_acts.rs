//! The tests of which node stops and starts machines: how a node
//! reads, of the machines its store holds at each look, whether each
//! that says it stops and starts them is heard, silent or unknown,
//! and whether the node itself is then the one to act.

use std::time::Duration;

use serde_json::json;
use tokio::time::Instant;

use super::super::{HEARD_WITHIN, Judged, Looks, Machine, Seen, Sources, acts, measure};

// And which node empties machines, read apart.
mod to_empty;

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

/// The machine `name` as a store holds it: its node saying that it
/// last looked at `minute` past an hour, and that root armed it or
/// that it only looks.
fn saying_armed(name: &str, minute: u32, armed: bool) -> Machine {
    let mut record = serde_json::to_value(measure(name, &Sources::nowhere())).expect("a record");
    let looked = format!("2026-12-15T15:{minute:02}:00Z");
    record["stops_and_starts"] = json!({"looked": looked, "armed": armed});
    serde_json::from_value(record).expect("a machine")
}

/// What a node has seen once it looked each minute for three, at
/// what `each` says its store holds at that minute, and the instant
/// of its last look, from which it listens no more.
fn looked_three_minutes(each: impl Fn(u32) -> Vec<Machine>) -> (Looks, Instant) {
    let began = Instant::now();
    let mut looks = Looks::default();
    for minute in 0..=3 {
        looks.see(&each(minute), began + LOOK * minute);
    }
    (looks, began + HEARD_WITHIN)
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

// A machine whose record the store has held at no look for three
// minutes is forgotten, and met anew where the store holds it again:
// what a node keeps of the others is bounded by the records it held
// in that long.
#[test]
fn a_node_whose_record_is_gone_is_forgotten_and_met_anew() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("heron", Some(0))], began);
    let held = began + LOOK;
    looks.see(&[saying("heron", Some(1))], held);
    looks.see(&[], held + LOOK);
    assert_eq!(looks.seen(held + LOOK), Vec::new(), "its record is gone");
    let back = held + HEARD_WITHIN;
    looks.see(&[], back);
    looks.see(&[saying("heron", Some(1))], back);
    assert_eq!(
        looks.seen(back),
        stands("heron", Seen::Unknown),
        "its word of before forgotten three minutes from the last look that held its record"
    );
}

// A record that leaves the store and is back inside three minutes is
// no machine met anew: else one that comes and goes would stand
// unknown at each return and hold every node that hears it from
// acting. While it is gone it is judged no longer.
#[test]
fn a_node_whose_record_is_gone_under_three_minutes_is_met_still() {
    let began = Instant::now();
    let mut looks = Looks::default();
    for minute in 0..=3 {
        looks.see(&[saying("heron", Some(minute))], began + LOOK * minute);
    }
    let held = began + LOOK * 3;
    let gone = held + HEARD_WITHIN - Duration::from_secs(1);
    looks.see(&[], held + LOOK);
    looks.see(&[], gone);
    assert_eq!(looks.seen(gone), Vec::new(), "its record is gone");
    looks.see(&[saying("heron", Some(3))], gone);
    assert_eq!(
        looks.seen(gone),
        stands("heron", Seen::Heard),
        "back a second short of three minutes with the word it last said, heard as it stood"
    );
    assert_eq!(
        looks.seen(held + HEARD_WITHIN),
        stands("heron", Seen::Silent),
        "three minutes from the change seen before its record went"
    );
}

// The three minutes a gone record stays met run from the last look
// that held it, not from when its word last changed: one whose word
// has stood long silent, and whose record then leaves the store for
// a look, is silent still at its return.
#[test]
fn a_silent_node_whose_record_is_gone_a_look_is_silent_at_its_return() {
    let began = Instant::now();
    let mut looks = Looks::default();
    for minute in 0..=4 {
        looks.see(&[saying("heron", Some(0))], began + LOOK * minute);
    }
    looks.see(&[], began + LOOK * 5);
    let back = began + LOOK * 6;
    looks.see(&[saying("heron", Some(0))], back);
    assert_eq!(
        looks.seen(back),
        stands("heron", Seen::Silent),
        "its word as it was, back a look after its record left the store"
    );
}

// So it is of one that says the word no more: each look that holds
// its record counts, whether or not the record says the word.
#[test]
fn a_node_that_says_the_word_no_more_and_whose_record_is_gone_a_look_is_met_still() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("heron", Some(0))], began);
    for minute in 1..=4 {
        looks.see(&[saying("heron", None)], began + LOOK * minute);
    }
    looks.see(&[], began + LOOK * 5);
    let back = began + LOOK * 6;
    looks.see(&[saying("heron", Some(0))], back);
    assert_eq!(
        looks.seen(back),
        stands("heron", Seen::Silent),
        "its word as it was, back a look after its record left the store"
    );
}

// A node just begun has met no machine a link hasn't spoken of yet,
// so for three minutes from its first look it listens and is the one
// to act on nothing, whatever it has seen; one that never looked
// listens too.
#[test]
fn a_node_just_begun_listens_three_minutes_and_acts_on_nothing() {
    let began = Instant::now();
    let mut looks = Looks::default();
    let listens = Judged {
        listens: true,
        acts: false,
        unknown: Vec::new(),
        yields_to: None,
    };
    assert_eq!(
        looks.judged("skiff", began),
        listens,
        "before its first look"
    );
    looks.see(&[], began);
    let short = began + HEARD_WITHIN - Duration::from_secs(1);
    looks.see(&[], short);
    assert_eq!(
        looks.judged("skiff", short),
        listens,
        "a second short of three minutes from its first look"
    );
    assert_eq!(
        looks.judged("skiff", began + HEARD_WITHIN),
        Judged {
            listens: false,
            acts: true,
            unknown: Vec::new(),
            yields_to: None,
        },
        "three minutes from its first look, hearing no other"
    );
}

// One reading says the whole of why a node isn't the one: each other
// machine met and not yet seen to change, in the order of their
// names and never its own, and the first by name it hears before its
// own, the silent read past.
#[test]
fn one_reading_names_the_unknown_and_the_first_heard_before_its_own_name() {
    let began = Instant::now();
    let mut looks = Looks::default();
    for minute in 0..3 {
        let heard = [
            saying("gull", Some(0)),
            saying("heron", Some(minute)),
            saying("kite", Some(minute)),
        ];
        looks.see(&heard, began + LOOK * minute);
    }
    let over = began + HEARD_WITHIN;
    let late = [
        saying("gull", Some(0)),
        saying("heron", Some(3)),
        saying("kite", Some(3)),
        saying("skiff", Some(0)),
        saying("tern", Some(0)),
    ];
    looks.see(&late, over);
    let named =
        |names: &[&str]| -> Vec<String> { names.iter().map(|name| (*name).to_owned()).collect() };
    assert_eq!(
        looks.judged("skiff", over),
        Judged {
            listens: false,
            acts: false,
            unknown: named(&["tern"]),
            yields_to: Some("heron".to_owned()),
        },
        "skiff beside gull silent, heron and kite heard, itself and tern met at this look"
    );
    assert_eq!(
        looks.judged("heron", over),
        Judged {
            listens: false,
            acts: false,
            unknown: named(&["skiff", "tern"]),
            yields_to: None,
        },
        "heron, first by name among the heard, held by the two met at this look"
    );
}

// A node that listens no more, with none unknown and none heard
// before its own name, reads as the one to act, one heard later by
// name beside it.
#[test]
fn a_node_first_by_name_among_the_heard_reads_as_the_one_to_act() {
    let began = Instant::now();
    let mut looks = Looks::default();
    for minute in 0..=3 {
        looks.see(&[saying("tern", Some(minute))], began + LOOK * minute);
    }
    assert_eq!(
        looks.judged("skiff", began + HEARD_WITHIN),
        Judged {
            listens: false,
            acts: true,
            unknown: Vec::new(),
            yields_to: None,
        },
        "skiff beside tern, heard and later by name"
    );
}

// A machine that says no such word at look after look stays met as
// one that dropped it for a single look does: said again as it was,
// it is one whose word has stood since it was first met.
#[test]
fn a_node_that_says_the_word_no_more_for_two_looks_is_met_still() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("heron", Some(0))], began);
    looks.see(&[saying("heron", None)], began + LOOK);
    looks.see(&[saying("heron", None)], began + LOOK * 2);
    let over = began + HEARD_WITHIN;
    looks.see(&[saying("heron", Some(0))], over);
    assert_eq!(
        looks.seen(over),
        stands("heron", Seen::Silent),
        "three minutes from its first sight, its word as it was after two looks without it"
    );
}

// The three minutes of a word that returns as it was run from its
// first sight and end to the second: a second short of them it is
// unknown still, and at them silent.
#[test]
fn a_word_back_as_it_was_is_unknown_a_second_short_of_three_minutes_from_its_first_sight() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[saying("heron", Some(0))], began);
    looks.see(&[saying("heron", None)], began + LOOK);
    looks.see(&[saying("heron", Some(0))], began + LOOK * 2);
    let short = began + HEARD_WITHIN - Duration::from_secs(1);
    assert_eq!(
        looks.seen(short),
        stands("heron", Seen::Unknown),
        "a second short of three minutes from its first sight"
    );
    assert_eq!(
        looks.seen(began + HEARD_WITHIN),
        stands("heron", Seen::Silent),
        "three minutes from its first sight"
    );
}

// A node that only looks asks no machine and no provider anything.
// So a node root armed that stood down to one, first by name, would
// leave every machine up: it reads past each that says it only
// looks.
#[test]
fn an_armed_node_stands_down_to_no_node_that_says_it_only_looks() {
    let (looks, now) = looked_three_minutes(|minute| {
        vec![
            saying_armed("heron", minute, false),
            saying_armed("skiff", minute, true),
        ]
    });
    assert_eq!(
        looks.judged("skiff", now),
        Judged {
            listens: false,
            acts: true,
            unknown: Vec::new(),
            yields_to: None,
        },
        "wanted skiff, armed, to act beside heron, heard and before it by name, which only looks"
    );
}

// Nor does an armed node wait on one that only looks and that it
// has met and not yet seen change: whatever that one proves to be,
// it is none the armed node would stand down to.
#[test]
fn an_armed_node_waits_on_no_node_met_that_says_it_only_looks() {
    let (looks, now) = looked_three_minutes(|minute| {
        let mut held = vec![saying_armed("skiff", minute, true)];
        if minute == 3 {
            held.push(saying_armed("gull", 0, false));
        }
        held
    });
    assert_eq!(
        looks.judged("skiff", now),
        Judged {
            listens: false,
            acts: true,
            unknown: Vec::new(),
            yields_to: None,
        },
        "wanted skiff, armed, to act though gull, which only looks, was met at this look"
    );
}

// A node that only looks says what it would do were it the one to
// act. Where it hears a node root armed, that one acts, so the one
// that only looks stands down to it whatever their names.
#[test]
fn a_node_that_only_looks_stands_down_to_an_armed_one_it_hears_whatever_its_name() {
    let (looks, now) = looked_three_minutes(|minute| {
        vec![
            saying_armed("heron", minute, false),
            saying_armed("wren", minute, true),
        ]
    });
    assert_eq!(
        looks.judged("heron", now),
        Judged {
            listens: false,
            acts: false,
            unknown: Vec::new(),
            yields_to: Some("wren".to_owned()),
        },
        "wanted heron, which only looks, to stand down to wren, armed and after it by name"
    );
}

// A node from before the word of arming says nothing of it, and
// may be armed: one that only looks stands down to it as to one
// that says it is.
#[test]
fn a_node_that_only_looks_stands_down_to_one_that_says_nothing_of_arming() {
    let (looks, now) = looked_three_minutes(|minute| {
        vec![
            saying_armed("heron", minute, false),
            saying("wren", Some(minute)),
        ]
    });
    assert_eq!(
        looks.judged("heron", now).yields_to.as_deref(),
        Some("wren"),
        "wanted heron, which only looks, to stand down to wren, which may be armed"
    );
}

// A node's word of arming is read at each look, whether or not its
// `looked` moved since the look before: a node disarmed between
// two readings of one record is read past from that look on, while
// it is heard still.
#[test]
fn a_word_of_arming_that_changes_while_looked_stands_is_read_at_that_look() {
    let (mut looks, now) = looked_three_minutes(|minute| {
        vec![
            saying_armed("heron", minute, true),
            saying_armed("skiff", minute, true),
        ]
    });
    assert_eq!(
        looks.judged("skiff", now).yields_to.as_deref(),
        Some("heron"),
        "the control: wanted skiff to stand down to heron, armed, heard and before it by name"
    );

    let next = now + Duration::from_secs(1);
    looks.see(
        &[
            saying_armed("heron", 3, false),
            saying_armed("skiff", 3, true),
        ],
        next,
    );

    assert_eq!(
        looks.seen(next).first(),
        Some(&("heron".to_owned(), Seen::Heard)),
        "wanted heron heard still, its word of when it looked standing a second"
    );
    assert_eq!(
        looks.judged("skiff", next),
        Judged {
            listens: false,
            acts: true,
            unknown: Vec::new(),
            yields_to: None,
        },
        "wanted skiff, armed, to act at the look that read heron as only looking"
    );
}
