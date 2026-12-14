//! What a node shows of a machine for a person to read, what an hour
//! of it costs and what it is called: its maker's word over the
//! machine's own where this node made it or its `--via-marks` say a
//! cost, the machine's own otherwise, and neither where its make is
//! in doubt.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::*;
use crate::made::{Doubt, Via};
use crate::node::demand::{self, Demand};

/// What a make of the suite costs an hour, as [`made_by`] makes one.
fn makers_cost() -> Value {
    json!({"hourly": "0.12", "currency": "USD"})
}

/// What a machine says an hour of itself costs, in these cases.
fn own_cost() -> Value {
    json!({"hourly": "9.99", "currency": "CAD"})
}

/// A make of `machine` as the book keeps one, its line saying `more`.
fn made_saying(machine: &str, more: &Value) -> Made {
    let made = made_by("/usr/bin/lend", machine, a_day_out());
    let mut line = serde_json::to_value(made).expect("a make's line");
    let more = more.as_object().expect("a map of what more it says");
    (line.as_object_mut().expect("a map")).extend(more.clone());
    serde_json::from_value(line).expect("the line reads as a make")
}

/// A machine named `name` that says an hour of it costs [`own_cost`]
/// and that it is called `a name of its own`.
fn saying_its_own(name: &str) -> facts::Machine {
    let mut machine = placement::tests::machine(name, "linux", 32, &[]);
    let declared = serde_json::to_value(&machine.declared).expect("what it declares");
    let mut declared = declared.as_object().expect("a map").clone();
    declared.insert("costs".to_owned(), own_cost());
    declared.insert("called".to_owned(), json!("a name of its own"));
    machine.declared = Some(serde_json::from_value(declared.into()).expect("it reads"));
    machine
}

/// What `machine` says an hour of it costs and what it is called
/// once `demand` marked it, each nothing where it says none.
fn shown(demand: &Demand, mut machine: facts::Machine, doubt: &Doubt) -> (Value, Value) {
    demand.mark(&mut machine, doubt);
    let said = serde_json::to_value(&machine.declared).expect("what it declares");
    (said["costs"].clone(), said["called"].clone())
}

// A machine this node made is shown at the cost its offer said and by
// the name its make gave, whatever the machine says of either; once
// it is let go, it is shown as it says itself.
#[test]
fn a_made_machine_is_shown_at_its_makers_cost_and_name_until_it_is_let_go() {
    let demand = Demand::of(demand::Given::default(), "work");
    let made = made_saying("tern", &json!({"called": "the first cloud machine"}));
    demand.booked(&made);

    assert_eq!(
        shown(&demand, saying_its_own("tern"), &Doubt::None),
        (makers_cost(), json!("the first cloud machine")),
        "its maker's word stands over its own"
    );

    demand.unbooked(&made);
    assert_eq!(
        shown(&demand, saying_its_own("tern"), &Doubt::None),
        (own_cost(), json!("a name of its own")),
        "let go, it is no machine this node made"
    );
}

// A make that gave no name leaves the machine the name it says
// itself, beside its maker's cost.
#[test]
fn a_made_machine_its_make_gave_no_name_keeps_its_own_beside_its_makers_cost() {
    let demand = Demand::of(demand::Given::default(), "work");
    demand.booked(&made_saying("tern", &json!({})));

    assert_eq!(
        shown(&demand, saying_its_own("tern"), &Doubt::None),
        (makers_cost(), json!("a name of its own"))
    );
}

// Where the book can't say whether this node made a machine, whose
// word would show isn't known, so it is shown neither: the maker's,
// which stood a read before, nor its own.
#[test]
fn a_machine_whose_make_is_in_doubt_is_shown_no_cost_and_no_name() {
    let demand = Demand::of(demand::Given::default(), "work");
    demand.booked(&made_saying(
        "tern",
        &json!({"called": "the first cloud machine"}),
    ));
    let known = shown(&demand, saying_its_own("tern"), &Doubt::None);
    assert_eq!(known.1, json!("the first cloud machine"), "known, it shows");

    let doubt = Doubt::Any("it can't be read".to_owned());

    assert_eq!(
        shown(&demand, saying_its_own("tern"), &doubt),
        (Value::Null, Value::Null),
        "in doubt, neither word is shown"
    );
}

// A made machine that has declared nothing, whose make marks no
// reach and no taint, is left so: what it declares stays unknown,
// never made up to carry its cost, while one that declares anything
// carries it.
#[test]
fn a_made_machine_that_declares_nothing_is_not_made_to_declare_by_its_cost() {
    let demand = Demand::of(demand::Given::default(), "work");
    demand.booked(&made_saying(
        "tern",
        &json!({"called": "the first cloud machine"}),
    ));
    let mut silent = saying_its_own("tern");
    silent.declared = None;

    demand.mark(&mut silent, &Doubt::None);

    assert!(silent.declared.is_none(), "it still declares nothing known");
    assert_eq!(
        shown(&demand, saying_its_own("tern"), &Doubt::None).0,
        makers_cost(),
        "though the cost is kept for it"
    );
}

// A made machine that has declared nothing, whose make marks a
// reach, is said to declare that reach, as its marks have it, and
// then carries its maker's cost and name beside it.
#[test]
fn a_silent_machine_its_make_marks_declares_by_them_and_carries_its_makers_cost_and_name() {
    let demand = Demand::of(demand::Given::default(), "work");
    let marking = json!({
        "called": "the first cloud machine",
        "marks": {"reach": ["cove"], "taints": []},
    });
    demand.booked(&made_saying("tern", &marking));
    let mut silent = saying_its_own("tern");
    silent.declared = None;

    demand.mark(&mut silent, &Doubt::None);

    let said = serde_json::to_value(&silent.declared).expect("what it declares");
    assert_eq!(
        (&said["reach"], &said["costs"], &said["called"]),
        (
            &json!(["cove"]),
            &makers_cost(),
            &json!("the first cloud machine")
        ),
        "it declares what its marks say, with its maker's cost and name"
    );
}

// A doubt that names a machine, what is left of a line cut short,
// shows neither word of it though this node keeps no make of it:
// the machine's own word is taken out too.
#[test]
fn a_doubt_that_names_a_machine_no_make_is_kept_of_shows_neither_word_of_it() {
    let demand = Demand::of(demand::Given::default(), "work");
    let doubt = Doubt::Of {
        machines: BTreeMap::from([("tern".to_owned(), BTreeSet::from([None]))]),
        why: "a line was cut short".to_owned(),
    };

    assert_eq!(
        shown(&demand, saying_its_own("tern"), &doubt),
        (Value::Null, Value::Null),
        "named by the doubt, it shows neither its maker's word nor its own"
    );
    assert_eq!(
        shown(&demand, saying_its_own("skiff"), &doubt),
        (own_cost(), json!("a name of its own")),
        "and a machine the doubt doesn't name shows its own"
    );
}

// Where the whole book is in doubt, a machine this node keeps no
// make of shows its own word, as its marks are left its own: only a
// machine booked here is in that doubt.
#[test]
fn a_machine_no_make_is_kept_of_shows_its_own_word_while_the_whole_book_is_in_doubt() {
    let demand = Demand::of(demand::Given::default(), "work");
    let doubt = Doubt::Any("it can't be read".to_owned());

    assert_eq!(
        shown(&demand, saying_its_own("tern"), &doubt),
        (own_cost(), json!("a name of its own")),
        "no make of it kept, it says what it says itself"
    );
}

// A machine dialled `--via` is shown at the cost its `--via-marks`
// say, by its own name; one whose marks say no cost, and one no node
// made, are shown as they say themselves.
#[test]
fn a_via_machine_is_shown_at_its_via_marks_cost_and_any_other_as_it_says_itself() {
    let harbour = Program::parse("/usr/bin/lend:harbour-1").expect("a --via");
    let osprey = Program::parse("/usr/bin/lend:osprey-1").expect("a --via");
    let costing =
        r#"harbour-1={"reach":[],"taints":[],"costs":{"hourly":"1.16","currency":"USD"}}"#;
    let marks = vec![
        Via::of(costing).expect("marks with a cost"),
        Via::of(r#"osprey-1={"reach":[],"taints":[]}"#).expect("marks with none"),
    ];
    let via_marks = demand::via_marks(&[harbour.clone(), osprey.clone()], marks).expect("marks");
    harbour.named.set("harbour".to_owned()).expect("named once");
    osprey.named.set("osprey".to_owned()).expect("named once");
    let given = demand::Given {
        via_marks,
        ..demand::Given::default()
    };
    let demand = Demand::of(given, "work");
    let its_own = (own_cost(), json!("a name of its own"));

    assert_eq!(
        shown(&demand, saying_its_own("harbour"), &Doubt::None),
        (
            json!({"hourly": "1.16", "currency": "USD"}),
            its_own.1.clone()
        ),
        "the person's word of its cost stands over its own"
    );
    assert_eq!(
        shown(&demand, saying_its_own("osprey"), &Doubt::None),
        its_own,
        "marks that say no cost leave its own"
    );
    assert_eq!(
        shown(&demand, saying_its_own("skiff"), &Doubt::None),
        its_own,
        "and so is a machine no node made shown"
    );
}

// A machine this node made that a `--via` names too is shown as its
// make says, whatever cost the `--via-marks` say.
#[test]
fn a_made_machine_a_via_names_too_is_shown_as_its_make_says_not_its_marks() {
    let harbour = Program::parse("/usr/bin/lend:harbour-1").expect("a --via");
    let costing =
        r#"harbour-1={"reach":[],"taints":[],"costs":{"hourly":"1.16","currency":"USD"}}"#;
    let marks = vec![Via::of(costing).expect("marks with a cost")];
    let via_marks = demand::via_marks(std::slice::from_ref(&harbour), marks).expect("marks");
    harbour.named.set("harbour".to_owned()).expect("named once");
    let given = demand::Given {
        via_marks,
        ..demand::Given::default()
    };
    let demand = Demand::of(given, "work");
    demand.booked(&made_saying("harbour", &json!({})));

    assert_eq!(
        shown(&demand, saying_its_own("harbour"), &Doubt::None),
        (makers_cost(), json!("a name of its own")),
        "its make's cost stands, and not the cost its marks say"
    );
}
