//! The keys a session says ahead that it would refuse a carry under.
//!
//! There are two, `refusesCarry` and `refusesRooms`, called here the
//! first and the second, as a node that reads both reads them. Each
//! case has skiff's node look at one session saying `said` in its
//! presence and reads why the look carried it nowhere, or that it
//! carried it.

use serde_json::{Value, json};

use super::{carriable, carried_to, looks_at};
use crate::carry::ease;

/// Why a look at a session whose presence says `said` carried it
/// nowhere, in the look's own last line; none where it was carried.
fn kept_for(said: &Value) -> Option<String> {
    let lines = looks_at(&[carriable("s1", said)], ease::DAILY);
    carried_to(&lines).is_empty().then(|| {
        let why = &lines.last().expect("a line")["why"];
        why.as_str().expect("why, in words").to_owned()
    })
}

/// Whether `why` says the session would refuse, in the words `its`.
fn refuses_in(why: Option<&str>, its: &str) -> bool {
    why.is_some_and(|why| {
        why.starts_with("S1 says it would refuse") && why.ends_with(&format!(": \"{its}\""))
    })
}

/// Whether `why` says that what the session says can't be read.
fn unread(why: Option<&str>) -> bool {
    why.is_some_and(|why| {
        why.starts_with("what S1 says of refusing") && why.ends_with("can't be read")
    })
}

// `null` under the first key says nothing under it, so what the
// session says under the second is what it means.
#[test]
fn the_second_key_is_read_where_the_first_is_null() {
    let why = kept_for(&json!({"refusesCarry": null, "refusesRooms": "the second"}));
    assert!(
        refuses_in(why.as_deref(), "the second"),
        "the second key's words are the ones said: {why:?}"
    );
}

// `null` under both says nothing, as the absence of both does, and
// the session is weighed as any is.
#[test]
fn null_under_both_keys_says_nothing() {
    assert_eq!(
        kept_for(&json!({"refusesCarry": null, "refusesRooms": null})),
        None,
        "it is carried, nothing keeping it"
    );
}

// Under a `null` first key the second is read whole, not for its
// words alone: in a shape nobody reads it keeps its session, as it
// does said alone.
#[test]
fn the_second_key_in_no_shape_read_keeps_its_session_under_a_null_first() {
    for said in [
        json!(""),
        json!("  "),
        json!(false),
        json!(true),
        json!(7),
        json!({"why": "a tree"}),
    ] {
        let why = kept_for(&json!({"refusesCarry": null, "refusesRooms": said.clone()}));
        assert!(unread(why.as_deref()), "{said} under a null first: {why:?}");
    }
}
