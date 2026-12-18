//! What a placer's list short of two machines or more asks, where a
//! list is said beside it: that many more, at once, however short
//! a time its runs have waited and whatever the cores say.

use serde_json::{Value, json};

use super::{Machine, four, hub, listing, pack};
use crate::facts::{Readiness, RunsListed};

/// `hub`, saying too that its placer lists osprey and skiff to
/// place runs on.
fn listed(mut hub: Machine) -> Machine {
    hub.runs_listed = Some(Box::new(RunsListed {
        machines: vec!["osprey".to_owned(), "skiff".to_owned()],
        lets_go: None,
    }));
    hub
}

/// The verdict, how many more and how many machines are listed, as
/// the four with twenty-one cores taken say them `beside` a hub.
fn said(beside: Machine) -> (Value, Value, Value) {
    let pack = pack(&four(21, vec![beside]));
    let listed = pack["unplaced"].get("listed").cloned();
    (
        pack["verdict"].clone(),
        pack["more"].clone(),
        listed.unwrap_or(Value::Null),
    )
}

// A list stood two to six machines under its need for thirty-six
// minutes and a reading asked for none: its gates waited two
// minutes each, and what is held asked only once a run had waited
// fifteen.
#[test]
fn a_list_two_or_more_short_asks_for_that_many_at_once_where_a_list_is_said() {
    let short = |by: u32, age: i64| listing(hub(1, 28, 60, age), "heron", by);
    assert_eq!(
        [said(listed(short(3, 0))), said(listed(short(2, 0)))],
        [
            (json!("one_more"), json!(3), json!(2)),
            (json!("one_more"), json!(2), json!(2)),
        ],
        "a run of twenty-eight cores held a minute fits the four and asked for none; \
         a list three short asks for three more at once, and one two short for two"
    );
    assert_eq!(
        said(listed(short(1, 0))),
        (json!("as_is"), Value::Null, json!(2)),
        "a list one short asks as it did: nothing, until a run has waited a quarter \
         of an hour"
    );
    assert_eq!(
        said(short(3, 0)),
        (json!("as_is"), Value::Null, Value::Null),
        "where no machine says a list nothing tells which machines the count is of, \
         so three short asks as it did"
    );
    assert_eq!(
        said(listed(short(3, 700))),
        (json!("as_is"), Value::Null, json!(2)),
        "a word said too long ago asks for nothing at once: what it lacked may be \
         met since"
    );
    let mut afar = listed(short(3, 0));
    afar.state = Readiness::Unreachable;
    assert_eq!(
        said(afar),
        (json!("as_is"), Value::Null, Value::Null),
        "a list is taken only from a machine a link reaches, so one out of reach for \
         a look says what it holds and no list"
    );
}
