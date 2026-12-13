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

/// What a key is tried as where it is said in no shape read: a
/// line empty or blank, and what is no line at all.
fn in_no_shape_read() -> [Value; 10] {
    [
        json!(""),
        json!("  "),
        json!(false),
        json!(true),
        json!(7),
        json!(0),
        json!({"why": "a tree"}),
        json!({}),
        json!(["a tree"]),
        json!([]),
    ]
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
    for said in in_no_shape_read() {
        let why = kept_for(&json!({"refusesCarry": null, "refusesRooms": said.clone()}));
        assert!(unread(why.as_deref()), "{said} under a null first: {why:?}");
    }
}

// A session saying the first key alone is passed over in its own
// words. A node that read the second alone would weigh it as one
// that said nothing, and carry it into the refusal it foretold.
#[test]
fn a_session_saying_it_would_refuse_under_the_first_key_is_carried_nowhere() {
    let why = kept_for(&json!({"refusesCarry": "it holds a tree no other machine takes"}));
    assert!(
        refuses_in(why.as_deref(), "it holds a tree no other machine takes"),
        "the look passes it over in its own words: {why:?}"
    );
}

// A harness may say both, for a node that reads the second alone.
// Where both are read, the first is the one said.
#[test]
fn the_first_key_is_read_ahead_of_the_second() {
    let why = kept_for(&json!({"refusesCarry": "the first", "refusesRooms": "the second"}));
    assert!(
        refuses_in(why.as_deref(), "the first"),
        "the first key's words are the ones said: {why:?}"
    );
}

// Where the first key says its words the second isn't read at all,
// so no shape of the second stands between those words and the
// look's line, `null` among them.
#[test]
fn the_first_keys_words_are_said_whatever_shape_the_second_is_in() {
    for second in [
        json!(null),
        json!(""),
        json!("  "),
        json!(false),
        json!(true),
        json!(7),
        json!({"why": "a tree"}),
        json!(["a tree"]),
    ] {
        let why = kept_for(&json!({"refusesCarry": "the first", "refusesRooms": second.clone()}));
        assert!(
            refuses_in(why.as_deref(), "the first"),
            "beside {second} under the second: {why:?}"
        );
    }
}

// The first key said in a shape nobody reads keeps its session, as
// the second does, and nothing the second says beside it stands in
// for it, its words no more than `null` or a shape nobody reads: the
// key read first is the one that can't be read.
#[test]
fn the_first_key_in_no_shape_read_keeps_its_session() {
    for said in in_no_shape_read() {
        let alone = kept_for(&json!({"refusesCarry": said.clone()}));
        assert!(unread(alone.as_deref()), "{said} alone: {alone:?}");
        for second in [json!("the second"), json!(null), json!(false), json!({})] {
            let beside =
                kept_for(&json!({"refusesCarry": said.clone(), "refusesRooms": second.clone()}));
            assert!(
                unread(beside.as_deref()),
                "{said} beside {second} under the second: {beside:?}"
            );
        }
    }
}
