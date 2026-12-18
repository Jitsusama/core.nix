//! An ask to lay a pass ahead as a node hands it to a link another
//! machine dialled: what it names crosses the node's socket as it
//! was said, and the ask is put to no end whose hello says no
//! `lays_ahead` and handed to no link whose `Carry` said none, its
//! asker told in words of the ask's own that the machine was asked
//! nothing.

use super::*;
use crate::link::asks::older::{cannot_carry, too_old_for};
use crate::link::membership::{Membership, Realm};

/// An ask to lay the pass ahead of a session, or with `drop` to
/// drop its landing, as a node says it to a link.
fn said_of(drop: bool) -> Value {
    let mut asked =
        json!({"quest": "QEST-20261115-HARBOR", "session": "5e551011", "fence": "fence"});
    if drop {
        asked["drop"] = json!(true);
    }
    json!({ "LayAhead": asked })
}

// The machine asked lays the pass of the hypha and session named,
// in the fence said, so each reaches the link that carries the ask
// as the node said it: no `drop` where it asks none, and no
// machine, which the other end names by its link.
#[test]
fn what_an_ask_to_lay_ahead_names_crosses_the_nodes_socket_as_it_was_said() {
    for said in [said_of(false), said_of(true)] {
        let carried: Carried = serde_json::from_value(said.clone()).expect("the ask reads");
        assert_eq!(
            crossing(carried.asked().0),
            Some(said),
            "handed on as it was said, with no drop where none was"
        );
    }
}

// An end from before the ask skips its frame as one it can't read,
// and the asker would wait on an answer that never comes, with
// nothing to bound the wait. So the ask is put to no end whose
// hello lacks the word, and its asker is told that machine was
// asked nothing and what to do.
#[test]
fn an_ask_to_lay_ahead_is_put_to_no_end_whose_hello_says_no_lays_ahead() {
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let mut said = serde_json::to_value(tern.hello()).expect("a hello is said");
    let this = serde_json::from_value(said.clone()).expect("the hello reads");
    said["lays_ahead"] = json!(false);
    let before = serde_json::from_value(said).expect("the hello reads");
    let asked: Carried = serde_json::from_value(said_of(false)).expect("the ask reads");
    let asked = asked.asked().0;
    assert_eq!(
        cannot_carry(&asked, &this),
        None,
        "an end of this build says the word in its hello, and is asked"
    );
    let cannot =
        cannot_carry(&asked, &before).expect("an end that says no `lays_ahead` is asked none");
    assert_eq!(
        too_old_for("tern", "skiff", cannot),
        "tern runs a node from before this ask, so it was asked nothing and laid no pass; \
         send nothing ahead and carry without a pass",
        "and its asker is told so in words of this ask's own"
    );
}

// A link runs apart from its node and may be from before it: one
// from before the ask reads its line as none of a node's. So the
// ask is handed only to a link that said it carries one as it
// connected, which a link of this build says.
#[test]
fn an_ask_to_lay_ahead_is_handed_to_no_link_that_said_no_lays_ahead() {
    let asked = || {
        let carried: Carried = serde_json::from_value(said_of(false)).expect("the ask reads");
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
            "tern's link here is from before this ask, so tern was asked nothing and laid \
             no pass; send nothing ahead and carry without a pass"
                .to_owned()
        ),
        "a link that said no `lays_ahead` is handed none"
    );
    let newer = said_by(json!({"Carry": {"machine": "tern", "lays_ahead": true}}));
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

/// An ask that the machine asked hold a session's hypha for a pass
/// ahead, as a node says it to a link: an ask to lay that says
/// `bind`.
fn said_to_hold() -> Value {
    let mut asked = said_of(false);
    asked["LayAhead"]["bind"] = json!(true);
    asked
}

// A hold is asked as a lay is, saying `bind`. A link that dropped
// the word would ask a lay, and the machine asked would run its
// harness for a pass nobody sent: so it crosses as it was said.
#[test]
fn an_ask_to_hold_a_hypha_for_a_pass_crosses_the_nodes_socket_saying_so() {
    let carried: Carried = serde_json::from_value(said_to_hold()).expect("the ask reads");
    assert_eq!(
        crossing(carried.asked().0),
        Some(said_to_hold()),
        "handed on as it was said, a hold"
    );
}

// An end that lays a pass and is from before a hold could be asked
// reads the frame with no `bind`, as a lay. So a hold is put to no
// end whose hello lacks a word of its own, which a lay isn't held
// to, and its asker is told that machine was asked nothing.
#[test]
fn an_ask_to_hold_is_put_to_no_end_whose_hello_says_no_binds_ahead() {
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let mut said = serde_json::to_value(tern.hello()).expect("a hello is said");
    let this = serde_json::from_value(said.clone()).expect("the hello reads");
    said["binds_ahead"] = json!(false);
    let before = serde_json::from_value(said).expect("the hello reads");
    let asked = |said: Value| {
        let carried: Carried = serde_json::from_value(said).expect("the ask reads");
        carried.asked().0
    };
    assert_eq!(
        cannot_carry(&asked(said_to_hold()), &this),
        None,
        "an end of this build says the word in its hello, and is asked"
    );
    assert_eq!(
        cannot_carry(&asked(said_of(false)), &before),
        None,
        "an end that says `lays_ahead` alone is still asked to lay"
    );
    let cannot = cannot_carry(&asked(said_to_hold()), &before)
        .expect("an end that says no `binds_ahead` is asked no hold");
    assert_eq!(
        too_old_for("tern", "skiff", cannot),
        "tern runs a node from before a hypha could be held for a pass ahead, so it was asked \
         nothing and holds none; carry the session with no pass",
        "and its asker is told so in words of this ask's own"
    );
}

// The same of a link here that is from before the word: it would
// read the node's line with no `bind` and ask a lay. It is handed
// a hold only where it said it carries one as it connected, and a
// lay as before.
#[test]
fn an_ask_to_hold_is_handed_to_no_link_that_said_no_binds_ahead() {
    let asked = |said: Value| {
        let carried: Carried = serde_json::from_value(said).expect("the ask reads");
        (carried, ())
    };
    let said_by = |line: Value| {
        let line: Request = serde_json::from_value(line).expect("the line reads");
        Carries::asked(&line).expect("a link's line").1
    };
    let before = said_by(json!({"Carry": {"machine": "tern", "lays_ahead": true}}));
    assert_eq!(
        before.reads(asked(said_to_hold()), "tern").map(|_| ()),
        Err(
            "tern's link here is from before a hypha could be held for a pass ahead, so tern \
             was asked nothing and holds none; carry the session with no pass"
                .to_owned()
        ),
        "a link that said no `binds_ahead` is handed no hold"
    );
    assert_eq!(
        before.reads(asked(said_of(false)), "tern").map(|_| ()),
        Ok(()),
        "and is handed a lay as before"
    );
    let this = Carries::asked(&carries("tern", false))
        .expect("a link's line")
        .1;
    assert_eq!(
        this.reads(asked(said_to_hold()), "tern").map(|_| ()),
        Ok(()),
        "a link of this build says the word as it connects"
    );
}
