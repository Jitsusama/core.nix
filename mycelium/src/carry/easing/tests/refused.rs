//! The keys a session says ahead that it would refuse a carry under.
//!
//! A harness says it under `refusesCarry`. Harnesses before it said
//! `refusesRooms`, which a node still reads where the later key says
//! nothing, so a node reads a session of either. Each case has
//! skiff's node look at one session saying `said` in its presence and
//! reads why the look carried it nowhere, or that it carried it.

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

// A harness that says the later key as `null` says nothing under
// it, so what it says under the earlier is what its session means.
#[test]
fn the_earlier_key_is_read_where_the_later_is_null() {
    let why = kept_for(&json!({"refusesCarry": null, "refusesRooms": "the earlier"}));
    assert!(
        refuses_in(why.as_deref(), "the earlier"),
        "the earlier key's words are the ones said: {why:?}"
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

// A harness that says the later key alone says nothing a node from
// before reads, and its session was carried into the refusal it had
// foretold.
#[test]
fn a_session_saying_it_would_refuse_under_the_later_key_is_carried_nowhere() {
    let why = kept_for(&json!({"refusesCarry": "it holds a tree no other machine takes"}));
    assert!(
        refuses_in(why.as_deref(), "it holds a tree no other machine takes"),
        "the look passes it over in its own words: {why:?}"
    );
}

// A harness may say both while nodes of both kinds stand. The later
// key is the one it means.
#[test]
fn the_later_key_is_read_ahead_of_the_earlier() {
    let why = kept_for(&json!({"refusesCarry": "the later", "refusesRooms": "the earlier"}));
    assert!(
        refuses_in(why.as_deref(), "the later"),
        "the later key's words are the ones said: {why:?}"
    );
}

// The later key said in a shape nobody reads keeps its session, as
// the earlier does, and the earlier key's words beside it don't
// stand in for it: what was said last is what can't be read.
#[test]
fn the_later_key_in_no_shape_read_keeps_its_session() {
    for said in [
        json!(""),
        json!("  "),
        json!(false),
        json!(7),
        json!({"why": "a tree"}),
    ] {
        let alone = kept_for(&json!({"refusesCarry": said.clone()}));
        assert!(unread(alone.as_deref()), "{said} alone: {alone:?}");
        let beside =
            kept_for(&json!({"refusesCarry": said.clone(), "refusesRooms": "the earlier"}));
        assert!(
            unread(beside.as_deref()),
            "{said} beside the earlier: {beside:?}"
        );
    }
}
