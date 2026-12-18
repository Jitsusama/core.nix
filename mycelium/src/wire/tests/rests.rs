//! How many looks a node's links made, said beside which of them
//! it would let rest, as the socket reads the answer and writes it
//! back: left out where none was counted and by a node from before
//! the key, each name kept as it was said, and whole or not at
//! all, so counts in a shape not known cost no reader the
//! judgement they ride on.

use serde_json::{Value, json};

use super::relayed_ended::answered_back;

/// A node's answer of its rests, of two machines, with no count
/// beside them: as a node from before the key says it.
fn rests() -> Value {
    json!({"Rests": {
        "says": "1 of 2 linked machines would rest",
        "weighs": ["lasting", "sessions"],
        "machines": [{"machine": "tern", "rests": true},
                     {"machine": "wren", "keeps": ["sessions"]}],
    }})
}

/// [`rests`] with `looks` beside its machines.
fn with_looks(looks: Value) -> Value {
    let mut said = rests();
    said["Rests"]["link_looks"] = looks;
    said
}

/// The looks of two links, as a node says them.
fn looks() -> Value {
    json!({"tern": {"rested": 40, "narrow": 3, "whole": 2, "by_floor": 1, "by_mark": 1,
                    "read_marks": 1},
           "wren": {"whole": 1, "by_unstood": 1}})
}

// The names under a machine are open: a later node counts by one
// more, and a reader that fails on it, or drops it, reads a newer
// node's answer wrong.
#[test]
fn the_looks_a_nodes_links_made_are_written_back_as_read_and_left_out_where_none_are_said() {
    assert_eq!(
        answered_back(&with_looks(looks())),
        with_looks(looks()),
        "wanted each machine's counts written back as they were read"
    );
    let mut later = looks();
    later["tern"]["by_a_road_a_later_node_names"] = json!(7);
    assert_eq!(
        answered_back(&with_looks(later.clone())),
        with_looks(later),
        "wanted a name this build knows nothing of kept with its count"
    );
    assert_eq!(
        answered_back(&rests()),
        rests(),
        "wanted an older node's answer written back as it was read, with no key"
    );
    assert_eq!(
        answered_back(&with_looks(json!({}))),
        rests(),
        "wanted no key written where no look was counted"
    );
}

// The counts are a rider: the answer's cargo is which links would
// rest. Counts cut to the part that reads would say less than was
// counted, and counts that fail the answer would lose the judgement,
// so one misshapen in any part reads as an answer that said none.
#[test]
fn the_looks_of_links_misshapen_in_any_part_read_as_not_said_and_the_machines_are_kept() {
    assert_eq!(
        answered_back(&with_looks(looks())),
        with_looks(looks()),
        "wanted counts in the shape known read"
    );
    let unsaid = [
        ("a list", json!([looks()])),
        ("a string", json!("none")),
        ("a number", json!(3)),
        ("null", Value::Null),
        (
            "a machine whose looks are no object",
            json!({"tern": {"whole": 1}, "wren": 4}),
        ),
        ("a count that is a word", json!({"tern": {"whole": "many"}})),
        ("a count below nothing", json!({"tern": {"whole": -1}})),
        ("a count in parts", json!({"tern": {"whole": 1.5}})),
        (
            "a count that holds counts",
            json!({"tern": {"whole": {"by_floor": 1}}}),
        ),
    ];
    for (what, looks) in unsaid {
        assert_eq!(
            answered_back(&with_looks(looks)),
            rests(),
            "wanted {what} read as not said, the judgement kept"
        );
    }
}
