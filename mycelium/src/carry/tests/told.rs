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

// The steward's ruling of 16 December 2026 (WCJQSG 9893e521): a
// carry the person asks of sessions nothing shows to be work goes
// all the same on one word of theirs, which their node takes from
// their own login alone. The command says it to the node beside the
// carry it tells each session, as `though_unshown`, and only where
// the person gave it: a carry without it is told as it always was.
#[test]
fn the_persons_word_that_a_carry_goes_though_unshown_is_said_with_each_session_told() {
    let word = json!(true);
    for though in [true, false] {
        let mut realm = realm();
        let mut say = |_: &Value| {};
        let _ = carry(
            &mut realm,
            QUEST,
            "skiff",
            "tern",
            Asked::Person(though),
            &mut say,
        );
        let said: Vec<_> = (realm.steered.iter())
            .map(|(_, steer)| steer.get("though_unshown"))
            .collect();
        assert!(
            !said.is_empty() && said.iter().all(|said| *said == though.then_some(&word)),
            "given ({though}), each session told hears it or none does: {:?}",
            realm.steered
        );
    }
}

// The hands a command asks its node by are to write a look's words
// as it was made, or the word never reaches the node. The look is
// read from the wire's words, and what the hands put to the node is
// read as they write it.
#[test]
fn the_hands_that_ask_a_node_pass_on_that_a_look_is_of_those_told() {
    use std::sync::Mutex;

    use crate::carry::through::Through;
    use crate::share::exchange::Places;

    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = Places {
        quests: dir.path().join("quests"),
        scratch: dir.path().join("scratch"),
        home: dir.path().join("home"),
        state: dir.path().join("state"),
    };
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&asked);
    let within = Duration::from_secs(1);
    let mut hands = Through::new(dir.path().join("work.sock"), places, QUEST, within).asking(
        Box::new(move |request| {
            let written = serde_json::to_value(request).expect("a request is written");
            heard.lock().expect("unpoisoned").push(written);
            Err("refused".to_owned())
        }),
    );
    let told = json!({"starts": [], "ordered": true, "told": true});
    let look: Taking = serde_json::from_value(told.clone()).expect("a look is read");
    assert_eq!(
        hands.takes(&look),
        Err(Untaken::Refused("refused".to_owned())),
        "the node here refuses each ask"
    );
    assert_eq!(
        *asked.lock().expect("unpoisoned"),
        [json!({"Takes": told})],
        "the node is asked the look as it was made"
    );
}
