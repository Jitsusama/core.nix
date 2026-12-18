//! An ask of starts that names the machine whose starts they are, as
//! a node hands it to a link another machine dialled: handed to no
//! link whose `Carry` never said it carries one, while the ask that
//! names none is handed as it always was, and written to a link that
//! reads it word for word.

use super::*;

/// An ask of starts as a node hands it to a link: tern's, named,
/// where `named`, and else the starts of the machine asked.
fn asked(named: bool, act: &str) -> Value {
    if named {
        json!({"StartsOf": {"machine": "tern", "act": act}})
    } else {
        json!({"StartsOf": act})
    }
}

// A worker machine's node asks the machine that made it of a
// machine's starts it names. The link between them runs apart from
// that node and is older after each update: one from before the ask
// named a machine would read the line as none of a node's, or as an
// ask of its own machine's starts.
#[test]
fn a_named_ask_of_starts_is_handed_to_no_link_that_never_said_it_carries_one() {
    let reads = |link: &Carries, named: bool, act: &str| {
        let carried: Carried = serde_json::from_value(asked(named, act)).expect("the ask reads");
        link.reads((carried, ()), "kestrel").map(|_| ())
    };
    let said_by = |line: Value| {
        let line: Request = serde_json::from_value(line).expect("the line reads");
        Carries::asked(&line).expect("a link's line").1
    };
    let too_old = "kestrel's link here is too old to carry an ask of a room's starts";
    let older = said_by(json!({"Carry": {"machine": "kestrel", "starts_of": true}}));
    let newer = said_by(json!({"Carry": {
        "machine": "kestrel", "starts_of": true, "starts_named": true,
    }}));
    for act in ["stop", "resume", "list"] {
        assert_eq!(
            reads(&older, true, act),
            Err(too_old.to_owned()),
            "a link that never said `starts_named` is handed none that names a machine, \
             to {act}"
        );
        assert_eq!(
            reads(&older, false, act),
            Ok(()),
            "and is handed the ask that names none, to {act}, as it always was"
        );
        assert_eq!(
            reads(&newer, true, act),
            Ok(()),
            "one that says it is handed the ask that names a machine, to {act}"
        );
        assert_eq!(
            reads(&newer, false, act),
            Ok(()),
            "and the ask that names none, to {act}"
        );
    }
}

// What a link is handed is what it asks its end, so each shape is
// written as it was read: the ask that names none as its act alone,
// which a link from before any named one reads.
#[test]
fn an_ask_of_starts_crosses_to_a_link_as_it_was_handed_named_or_not() {
    for named in [true, false] {
        for act in ["stop", "resume", "list"] {
            let handed = asked(named, act);
            let carried: Carried = serde_json::from_value(handed.clone()).expect("the ask reads");
            assert_eq!(
                crossing(carried.asked().0),
                Some(handed.clone()),
                "{handed} is asked of the link's end and written back word for word"
            );
        }
    }
}

// The link this build runs says the word as it connects, so a node
// of this build hands it the ask that names a machine.
#[test]
fn a_link_says_it_carries_a_named_ask_of_starts_as_it_connects() {
    let said = serde_json::to_value(carries("kestrel", false)).expect("a line of JSON");
    assert_eq!(
        (&said["Carry"]["starts_of"], &said["Carry"]["starts_named"]),
        (&json!(true), &json!(true)),
        "it says both words of an ask of starts: {said}"
    );
}
