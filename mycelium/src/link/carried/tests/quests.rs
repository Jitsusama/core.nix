//! A quest's ask as a node hands it to a link another machine
//! dialled: where the session that asked runs crosses the node's
//! socket with it, each word the node said and no other. And a
//! session's entries as it hands them: which session asks, where
//! one is named, crosses with them, and an ask that names one is
//! put to no end whose hello says no `entries_as` and handed to no
//! link whose `Carry` said none; one that names none crosses as it
//! did. And a carry as it hands one: the cell that started the lane
//! crosses with it where one asks, and such a carry is put to no
//! end whose hello says no `carries_starts` and handed to no link
//! whose `Carry` said none; a program's crosses as it did.

use super::*;
use crate::link::asks::older::cannot_carry;
use crate::link::membership::{Hello, Membership, Realm};

// The machine above a worker judges a session by its own book only
// where it hears which hold the asker runs in, with the session
// listed there where there is one. A worker's link is one the
// machine above dialled, so the hold and the session the worker's
// node names reach it only where they cross this socket.
#[test]
fn where_a_session_runs_crosses_the_nodes_socket_with_its_quests_ask() {
    let by = "the worker's session in 5e551011";
    let whole = json!({
        "quest": "QEST-20261101-OSPREY", "by": by,
        "held": "5e551011", "below": "ab12cd34", "session": "01a1",
    });
    let bare = json!({"quest": "QEST-20261101-OSPREY", "document": "README.md", "by": by});
    for said in [whole, bare] {
        let said = json!({"Hypha": said});
        let carried: Carried = serde_json::from_value(said.clone()).expect("the ask reads");
        assert_eq!(
            crossing(carried.asked().0),
            Some(said),
            "handed on as it was said, with no word where none was"
        );
    }
}

// Which session asks a session's entries is what the machine that
// answers them judges by, and an ask that lost it on its way is
// answered as the person's own. So a node hands it to the link
// another machine dialled on the line the entries cross by.
#[test]
fn the_session_that_asks_crosses_the_nodes_socket_with_its_entries_ask() {
    let asked_as = json!({"session": "5e551011", "asker": "ab12cd34"});
    let plain = json!({"session": "5e551011"});
    for said in [asked_as, plain] {
        let said = json!({"Entries": said});
        let carried: Carried = serde_json::from_value(said.clone()).expect("the ask reads");
        assert_eq!(
            crossing(carried.asked().0),
            Some(said),
            "handed on as it was said, with who asks where one does"
        );
    }
}

// An end from before the word reads the frame passing over which
// session asks, and its node answers the ask as the person's own.
// So what a link is handed with a session as its asker is put to
// no end whose hello lacks the word, and what names none still is.
#[test]
fn a_sessions_entries_ask_is_put_to_no_end_that_reads_no_asker() {
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let mut said = serde_json::to_value(tern.hello()).expect("a hello is said");
    said["entries_as"] = json!(false);
    let older: Hello = serde_json::from_value(said).expect("the hello reads");
    // An asker said as null is one said, of no shape: never none.
    for asker in [json!("ab12cd34"), Value::Null] {
        let asked_as = json!({"Entries": {"session": "5e551011", "asker": asker}});
        let asked_as: Carried = serde_json::from_value(asked_as).expect("the ask reads");
        assert_eq!(
            cannot_carry(&asked_as.asked().0, &older),
            Some("say a session's entries to the session that asks"),
            "an end that says only `entries` is asked none that a session asks: {asker}"
        );
    }
    let plain = json!({"Entries": {"session": "5e551011"}});
    let plain: Carried = serde_json::from_value(plain).expect("the ask reads");
    assert_eq!(
        cannot_carry(&plain.asked().0, &older),
        None,
        "entries no session asks cross to it as they did"
    );
}

// A link runs apart from its node and may be older than it: one
// from before the word reads the line passing over which session
// asks, and its end asks the entries as the person's own. So an ask
// that names a session is handed only to a link that said it
// carries one as it connected, which a link of this build says.
#[test]
fn a_sessions_entries_ask_is_handed_to_no_link_that_said_no_entries_as() {
    let asked_as = || {
        let said = json!({"Entries": {"session": "5e551011", "asker": "ab12cd34"}});
        let carried: Carried = serde_json::from_value(said).expect("the ask reads");
        (carried, ())
    };
    let said_by = |line: Value| {
        let line: Request = serde_json::from_value(line).expect("the line reads");
        Carries::asked(&line).expect("a link's line").1
    };
    let older = said_by(json!({"Carry": {"machine": "tern", "entries": true}}));
    assert_eq!(
        older.reads(asked_as(), "tern").map(|_| ()),
        Err(
            "tern's link is too old to carry entries asked as a session; it carries them \
             once this machine's way in starts a newer build and that machine dials \
             again; until then ask the hypha of the session they are of"
                .to_owned()
        ),
        "a link that said only `entries` is handed none that a session asks"
    );
    let plain = json!({"Entries": {"session": "5e551011"}});
    let plain: Carried = serde_json::from_value(plain).expect("the ask reads");
    assert_eq!(
        older.reads((plain, ()), "tern").map(|_| ()),
        Ok(()),
        "entries no session asks are handed to it as they were"
    );
    let word = json!({"machine": "tern", "entries": true, "entries_as": true});
    let newer = said_by(json!({ "Carry": word }));
    assert_eq!(
        newer.reads(asked_as(), "tern").map(|_| ()),
        Ok(()),
        "a link that said the word is handed the ask"
    );
    let this = Carries::asked(&carries("tern", false))
        .expect("a link's line")
        .1;
    assert_eq!(
        this.reads(asked_as(), "tern").map(|_| ()),
        Ok(()),
        "a link of this build says the word as it connects"
    );
}

/// A carry of a hypha's sessions to wren as a node says it to a
/// link: asked by the cell that started the lane where `starters`,
/// and else by a program.
fn carry_said(starters: bool) -> Carried {
    let mut asked = json!({"unit": "ab12cd34", "why": "tern is to be emptied"});
    if starters {
        asked["starter"] = json!({"cell": "OSPREY", "held": "5e551011"});
    }
    let said = json!({"Carry": {"quest": "QEST-20261115-HARBOR", "to": "wren", "asked": asked}});
    serde_json::from_value(said).expect("the carry reads")
}

// The machine a lane stands on judges its carry by which cell asks,
// against its own book of who began each hold. A word the link read
// past on the node's socket would reach that machine as a program's
// carry, so the cell and the hold cross as the node said them.
#[test]
fn the_cell_that_started_a_lane_crosses_the_nodes_socket_with_its_carry() {
    let crossed = crossing(carry_said(true).asked().0).expect("the carry is said");
    assert_eq!(
        crossed["Carry"]["asked"]["starter"],
        json!({"cell": "OSPREY", "held": "5e551011"}),
        "handed on with the starter it named: {crossed}"
    );
    let plain = crossing(carry_said(false).asked().0).expect("the carry is said");
    assert_eq!(
        plain["Carry"]["asked"].get("starter"),
        None,
        "and a program's says no starter, null or other: {plain}"
    );
}

// An end from before the word reads the frame passing over which
// cell asks, and hands its node the carry as a program's, to be
// carried on the word of the machine that made it. So a carry its
// lane's starter asks is put to no end whose hello lacks the word,
// and a program's still is.
#[test]
fn a_starters_carry_is_put_to_no_end_whose_node_takes_none() {
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let mut said = serde_json::to_value(tern.hello()).expect("a hello is said");
    let newer: Hello = serde_json::from_value(said.clone()).expect("the hello reads");
    said["carries_starts"] = json!(false);
    let older: Hello = serde_json::from_value(said).expect("the hello reads");
    assert_eq!(
        cannot_carry(&carry_said(true).asked().0, &older),
        Some("carry a lane for its starter"),
        "an end that says only `carries` is asked no carry a lane's starter asks"
    );
    assert_eq!(
        cannot_carry(&carry_said(false).asked().0, &older),
        None,
        "a program's carry crosses to it as it did"
    );
    assert_eq!(
        cannot_carry(&carry_said(true).asked().0, &newer),
        None,
        "an end of this build says the word, and is asked"
    );
}

// A link runs apart from its node and may be older than it: one
// from before the word reads the line passing over which cell asks
// and sends the carry on as a program's. So a starter's carry is
// handed only to a link that said it carries one as it connected,
// and its asker is told that machine was asked nothing.
#[test]
fn a_starters_carry_is_handed_to_no_link_that_said_no_carries_starts() {
    let said_by = |line: Value| {
        let line: Request = serde_json::from_value(line).expect("the line reads");
        Carries::asked(&line).expect("a link's line").1
    };
    let older = said_by(json!({"Carry": {"machine": "tern", "settles": true}}));
    assert_eq!(
        older.reads((carry_said(true), ()), "tern").map(|_| ()),
        Err(
            "this machine's link with tern is from before a lane's starter could ask its \
             carry, so tern was asked nothing; ask again once that link is made afresh"
                .to_owned()
        ),
        "a link that said no `carries_starts` is handed none a starter asks"
    );
    assert_eq!(
        older.reads((carry_said(false), ()), "tern").map(|_| ()),
        Ok(()),
        "a program's carry is handed to it as it was"
    );
    let word = json!({"machine": "tern", "carries_starts": true});
    let newer = said_by(json!({ "Carry": word }));
    assert_eq!(
        newer.reads((carry_said(true), ()), "tern").map(|_| ()),
        Ok(()),
        "a link that said the word is handed the carry"
    );
    let this = Carries::asked(&carries("tern", false))
        .expect("a link's line")
        .1;
    assert_eq!(
        this.reads((carry_said(true), ()), "tern").map(|_| ()),
        Ok(()),
        "a link of this build says the word as it connects"
    );
}
