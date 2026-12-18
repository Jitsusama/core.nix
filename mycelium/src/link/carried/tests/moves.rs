//! An ask of the moves a machine holds as a node hands it to a link
//! another machine dialled: its hours cross the node's socket as
//! they were said, and the ask is put to no end whose hello says no
//! `moves` and handed to no link whose `Carry` said none, its asker
//! told in words of the ask's own that the machine was asked
//! nothing, so it prints its own node's lines and says so.

use super::*;
use crate::link::asks::older::{cannot_carry, too_old_for};
use crate::link::membership::{Membership, Realm};

/// An ask of the moves a machine holds over a day, as a node says it
/// to a link.
fn said_of_a_day() -> Value {
    json!({"Moves": {"hours": 24}})
}

// The machine asked reads the hours named, so they reach the link
// that carries the ask as the node said them.
#[test]
fn the_hours_cross_the_nodes_socket_with_an_ask_of_the_moves_a_machine_holds() {
    let said = said_of_a_day();
    let carried: Carried = serde_json::from_value(said.clone()).expect("the ask reads");
    assert_eq!(
        crossing(carried.asked().0),
        Some(said),
        "handed on as it was said"
    );
}

// An end from before the ask skips its frame as one it can't read,
// and the asker would wait on an answer that never comes. So the
// ask is put to no end whose hello lacks the word, and its asker is
// told that machine was asked nothing, by the older word and never
// by a frame it couldn't read.
#[test]
fn an_ask_of_moves_is_put_to_no_end_whose_hello_says_no_moves() {
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let mut said = serde_json::to_value(tern.hello()).expect("a hello is said");
    let this = serde_json::from_value(said.clone()).expect("the hello reads");
    said["moves"] = json!(false);
    let before = serde_json::from_value(said).expect("the hello reads");
    let asked: Carried = serde_json::from_value(said_of_a_day()).expect("the ask reads");
    let asked = asked.asked().0;
    assert_eq!(
        cannot_carry(&asked, &this),
        None,
        "an end of this build says the word in its hello, and is asked"
    );
    let cannot = cannot_carry(&asked, &before).expect("an end that says no `moves` is asked none");
    assert_eq!(
        too_old_for("tern", "skiff", cannot),
        "tern runs a node from before this ask, so it was asked nothing of the moves it holds",
        "and its asker is told so in words of this ask's own"
    );
}

// A link runs apart from its node and may be from before it: one
// from before the ask reads its line as none of a node's. So the
// ask is handed only to a link that said it carries one as it
// connected, which a link of this build says.
#[test]
fn an_ask_of_moves_is_handed_to_no_link_that_said_no_moves() {
    let asked = || {
        let carried: Carried = serde_json::from_value(said_of_a_day()).expect("the ask reads");
        (carried, ())
    };
    let said_by = |line: Value| {
        let line: Request = serde_json::from_value(line).expect("the line reads");
        Carries::asked(&line).expect("a link's line").1
    };
    let before = said_by(json!({"Carry": {"machine": "tern", "settles": true}}));
    assert_eq!(
        before.reads(asked(), "tern").map(|_| ()),
        Err(
            "tern's link here is from before this ask, so tern was asked nothing of the \
             moves it holds"
                .to_owned()
        ),
        "a link that said no `moves` is handed none"
    );
    let newer = said_by(json!({"Carry": {"machine": "tern", "moves": true}}));
    assert_eq!(
        newer.reads(asked(), "tern").map(|_| ()),
        Ok(()),
        "a link that said the word is handed the ask"
    );
    let this = Carries::asked(&carries("tern", false))
        .expect("a link's line")
        .1;
    assert_eq!(
        this.reads(asked(), "tern").map(|_| ()),
        Ok(()),
        "a link of this build says the word as it connects"
    );
}
