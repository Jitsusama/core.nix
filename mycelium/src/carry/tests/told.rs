//! What a command says of the sessions a look names: whether it
//! already told them to carry.
//!
//! A command asks its node whether the starts of a carry would be
//! taken before it tells any session, and again, of those it told,
//! once the node refuses to tell one after them. The node asks an
//! agent's look said ordered the count of failed carries, as it
//! asked each order that agent made, so the second look says
//! `told` and the first never does. The person's carry looks again
//! the same way and says the word too, though the node asks a look
//! nobody ordered no count.

use super::*;

// The order of the second session is refused, so the command looks
// again at the first, which it told. Each look is read as it is
// written to the node.
#[test]
fn the_look_again_of_those_told_says_told_and_the_look_before_does_not() {
    let mut realm = Realm {
        by: Some("WCJQSG".to_owned()),
        untold: Some(("NAPS02".to_owned(), STOPPED.to_owned())),
        ..realm()
    };
    let (_, lines) = ordered(&mut realm);
    let [before, again] = realm.asked_takes.as_slice() else {
        panic!("asked twice: {:?} in {lines:?}", realm.asked_takes);
    };
    let says = |look: &Taking| serde_json::to_value(look).expect("a look is written");
    let (before, again) = (says(before), says(again));
    assert_eq!(before["ordered"], json!(true), "each is of an order");
    assert_eq!(again["ordered"], json!(true), "each is of an order");
    assert_eq!(
        before.get("told"),
        None,
        "the look before any is told says nothing of it: {before}"
    );
    assert_eq!(
        again["told"],
        json!(true),
        "the look again of those told says so: {again}"
    );
}

// The person's carry is refused the tell of its second session, so
// it looks again at the first as an ordered carry does. The word is
// of the carry having told them, whoever runs it, so that look says
// `told` too; nobody ordered the carry, so neither look says
// `ordered`.
#[test]
fn the_persons_look_again_of_those_told_says_told_too() {
    let mut realm = Realm {
        untold: Some(("NAPS02".to_owned(), STOPPED.to_owned())),
        ..realm()
    };
    let (_, lines) = carried(&mut realm, "tern");
    let [before, again] = realm.asked_takes.as_slice() else {
        panic!("asked twice: {:?} in {lines:?}", realm.asked_takes);
    };
    let says = |look: &Taking| serde_json::to_value(look).expect("a look is written");
    let (before, again) = (says(before), says(again));
    assert_eq!(
        (before.get("ordered"), again.get("ordered")),
        (None, None),
        "nobody ordered the carry: {before} then {again}"
    );
    assert_eq!(
        before.get("told"),
        None,
        "the look before any is told says nothing of it: {before}"
    );
    assert_eq!(
        again["told"],
        json!(true),
        "the person's look again of those told says so: {again}"
    );
}
