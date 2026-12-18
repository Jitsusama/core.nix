//! The tests of which node empties machines, which is read apart
//! from which stops and starts them: among the nodes that say they
//! empty, one on a machine some machine made goes before one on a
//! machine no machine made, and a node waits for an emptying on what
//! it waits on for a stop.

use serde_json::json;
use tokio::time::Instant;

use super::super::super::{HEARD_WITHIN, JudgedToEmpty, Looks, Machine, Sources, measure};
use super::{LOOK, looked_three_minutes, saying_armed};

/// The machine `name` as a store holds it: its node saying that it
/// last looked at `minute` past an hour, that root armed it and
/// that it empties machines, none of them now, and its record
/// saying `made_by` made it, or that no machine did.
fn emptying(name: &str, minute: u32, made_by: Option<&str>) -> Machine {
    let mut record = serde_json::to_value(measure(name, &Sources::nowhere())).expect("a record");
    let looked = format!("2026-12-15T15:{minute:02}:00Z");
    record["stops_and_starts"] = json!({"looked": looked, "armed": true, "empties": []});
    if let Some(maker) = made_by {
        record["made_by"] = json!(maker);
    }
    serde_json::from_value(record).expect("a machine")
}

/// `machine`, its node saying it only looks.
fn only_looking(machine: Machine) -> Machine {
    let mut record = serde_json::to_value(machine).expect("a record");
    record["stops_and_starts"]["armed"] = json!(false);
    serde_json::from_value(record).expect("a machine")
}

/// A reading of a node that is the one to empty.
fn the_one() -> JudgedToEmpty {
    JudgedToEmpty {
        empties: true,
        yields_to: None,
    }
}

/// A reading of a node that stands down to `other` for emptyings.
fn yielding_to(other: &str) -> JudgedToEmpty {
    JudgedToEmpty {
        empties: false,
        yields_to: Some(other.to_owned()),
    }
}

// An emptying is hours of carries, and a machine paid for by the
// hour is up for them where the person's own may be shut: so of two
// nodes that empty, the one on a machine some machine made is the
// one, whatever their names, while who stops and starts is read by
// name as it was.
#[test]
fn of_two_nodes_that_empty_the_one_on_a_machine_some_machine_made_is_the_one() {
    let (looks, now) = looked_three_minutes(|minute| {
        vec![
            emptying("heron", minute, None),
            emptying("wren", minute, Some("heron")),
        ]
    });
    assert_eq!(
        looks.judged_to_empty("wren", now),
        the_one(),
        "wanted wren, on a machine heron made, to empty though heron is before it by name"
    );
    assert_eq!(
        looks.judged_to_empty("heron", now),
        yielding_to("wren"),
        "wanted heron, on a machine no machine made, to stand down to wren for emptyings"
    );
    assert_eq!(
        (
            looks.judged("heron", now).acts,
            looks.judged("wren", now).yields_to.as_deref()
        ),
        (true, Some("heron")),
        "wanted stops and starts read as before: heron, first by name, acts and wren yields"
    );
}

// Two nodes on machines of one kind, both made or neither, are
// ordered by their names, so one of them empties and never both.
#[test]
fn two_nodes_on_machines_of_one_kind_are_ordered_by_name_for_emptyings() {
    for made_by in [None, Some("kestrel")] {
        let (looks, now) = looked_three_minutes(|minute| {
            vec![
                emptying("heron", minute, made_by),
                emptying("wren", minute, made_by),
            ]
        });
        assert_eq!(
            looks.judged_to_empty("heron", now),
            the_one(),
            "wanted heron, first by name, to empty where both are made by {made_by:?}"
        );
        assert_eq!(
            looks.judged_to_empty("wren", now),
            yielding_to("heron"),
            "wanted wren to stand down to heron where both are made by {made_by:?}"
        );
    }
}

// A node that no file of root's has empty machines says nothing of
// emptying, and is never the one: it names the one that does, and
// that one empties though the other is first by name and stops and
// starts machines.
#[test]
fn a_node_that_does_not_say_it_empties_is_never_the_one_and_names_the_one_that_does() {
    let (looks, now) = looked_three_minutes(|minute| {
        vec![
            saying_armed("heron", minute, true),
            emptying("wren", minute, None),
        ]
    });
    assert_eq!(
        looks.judged_to_empty("heron", now),
        yielding_to("wren"),
        "wanted heron, which says nothing of emptying, to name wren, which does"
    );
    assert_eq!(
        looks.judged_to_empty("wren", now),
        the_one(),
        "wanted wren to empty beside heron, first by name, which doesn't"
    );
    assert!(
        looks.judged("heron", now).acts,
        "wanted heron to stop and start machines still"
    );
    let (alone, now) = looked_three_minutes(|minute| vec![saying_armed("heron", minute, true)]);
    assert_eq!(
        alone.judged_to_empty("heron", now),
        JudgedToEmpty {
            empties: false,
            yields_to: None
        },
        "wanted heron, alone and saying nothing of emptying, to empty nothing and name none"
    );
}

// A node is the one to empty nothing while it listens, and none
// while a node it would not read past is met and not yet seen to
// change: that one may be a node on a made machine that empties.
#[test]
fn a_node_empties_nothing_while_it_listens_or_another_is_unknown() {
    let began = Instant::now();
    let mut looks = Looks::default();
    looks.see(&[emptying("skiff", 0, None)], began);
    assert!(
        !looks.judged_to_empty("skiff", began).empties,
        "wanted skiff, alone, to empty nothing at its first look"
    );
    looks.see(&[emptying("skiff", 1, None)], began + LOOK);
    let over = began + HEARD_WITHIN;
    assert_eq!(
        looks.judged_to_empty("skiff", over),
        the_one(),
        "wanted skiff, alone, to empty once it listens no more"
    );
    let met = [
        emptying("skiff", 1, None),
        emptying("wren", 0, Some("skiff")),
    ];
    looks.see(&met, over);
    assert_eq!(
        looks.judged_to_empty("skiff", over),
        JudgedToEmpty {
            empties: false,
            yields_to: None
        },
        "wanted skiff to wait on wren, met at this look and not yet seen to change"
    );
}

// A node that only looks says what it would do were it armed, and
// moves nothing: an armed node reads past it for emptyings as it
// does for stops, and the one that only looks stands down to the
// armed one whatever machine each is on.
#[test]
fn an_armed_node_yields_no_emptying_to_one_that_only_looks() {
    let (looks, now) = looked_three_minutes(|minute| {
        vec![
            emptying("heron", minute, None),
            only_looking(emptying("wren", minute, Some("heron"))),
        ]
    });
    assert_eq!(
        looks.judged_to_empty("heron", now),
        the_one(),
        "wanted heron, armed, to empty beside wren, on a made machine, which only looks"
    );
    assert_eq!(
        looks.judged_to_empty("wren", now),
        yielding_to("heron"),
        "wanted wren, which only looks, to stand down to heron, armed, for emptyings"
    );
}

// A node that empties and falls silent is passed over, as one that
// stops and starts is: the next that empties is the one from then.
#[test]
fn a_node_that_empties_and_falls_silent_is_passed_over() {
    let began = Instant::now();
    let mut looks = Looks::default();
    for minute in 0..=3 {
        let held = [
            emptying("heron", minute, None),
            emptying("wren", minute.min(1), Some("heron")),
        ];
        looks.see(&held, began + LOOK * minute);
    }
    assert_eq!(
        looks.judged_to_empty("heron", began + LOOK * 3),
        yielding_to("wren"),
        "the control: wanted heron to stand down to wren, heard two minutes ago"
    );
    let silent = began + LOOK + HEARD_WITHIN;
    looks.see(
        &[
            emptying("heron", 4, None),
            emptying("wren", 1, Some("heron")),
        ],
        silent,
    );
    assert_eq!(
        looks.judged_to_empty("heron", silent),
        the_one(),
        "wanted heron to empty once wren's word had stood three minutes"
    );
}
