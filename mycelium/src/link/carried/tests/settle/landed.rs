//! An ask to take the scratch a carry left as a node hands it to a
//! link another machine dialled: the session and the arrival file it
//! hands cross the node's socket as they were said, and the ask is
//! put to no end whose hello says no `settles_landed` and handed to
//! no link whose `Carry` said none, its asker told in words of the
//! ask's own that the machine was asked nothing.

use super::super::*;
use crate::link::asks::older::{cannot_carry, too_old_for};
use crate::link::membership::{Membership, Realm};

/// An ask to take the scratch the carry of a session left, handing
/// its arrival file, as a node says it to a link.
fn said() -> Value {
    let arrival = json!({"whole": true, "from": "tern", "files": 12});
    json!({"SettleLanded": {"session": "5e551011", "arrival": arrival}})
}

// The machine asked holds the arrival against what its own carry
// wrote, so the session and the file reach the link that carries
// the ask as the node said them, and no machine, which the other
// end names by its link.
#[test]
fn the_session_and_its_arrival_cross_the_nodes_socket_with_an_ask_to_take_a_scratch() {
    let carried: Carried = serde_json::from_value(said()).expect("the ask reads");
    assert_eq!(
        crossing(carried.asked().0),
        Some(said()),
        "handed on as it was said"
    );
}

// An end from before the ask skips its frame as one it can't read,
// and the asker would wait half an hour on an answer that never
// comes. So the ask is put to no end whose hello lacks the word,
// one that says it false or one from before that says none, and
// its asker is told at once that the machine was asked nothing and
// when it is asked again.
#[test]
fn an_ask_to_take_a_scratch_is_put_to_no_end_whose_hello_says_no_settles_landed() {
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let mut said_hello = serde_json::to_value(tern.hello()).expect("a hello is said");
    let this = serde_json::from_value(said_hello.clone()).expect("the hello reads");
    let asked: Carried = serde_json::from_value(said()).expect("the ask reads");
    let asked = asked.asked().0;
    assert_eq!(
        cannot_carry(&asked, &this),
        None,
        "an end of this build says the word in its hello, and is asked"
    );
    said_hello["settles_landed"] = json!(false);
    let says_none = serde_json::from_value(said_hello.clone()).expect("the hello reads");
    let fields = said_hello.as_object_mut().expect("a hello is an object");
    fields.remove("settles_landed");
    let before = serde_json::from_value(said_hello).expect("the hello reads");
    for (older, which) in [(says_none, "false"), (before, "nothing")] {
        let cannot = cannot_carry(&asked, &older);
        let cannot = cannot.expect("an end that says no `settles_landed` is asked none");
        assert_eq!(
            too_old_for("tern", "skiff", cannot),
            "tern runs a node from before this ask, so it was asked nothing and took no \
             scratch; it is asked again once its node starts on a build that holds the ask",
            "an end whose hello says {which} of it: its asker is told so in words of this \
             ask's own"
        );
    }
}

// A link runs apart from its node and may be from before it: one
// from before the ask reads its line as none of a node's. So the
// ask is handed only to a link that said it carries one as it
// connected, which a link of this build says; that it carries an
// ask to settle says nothing of this one.
#[test]
fn an_ask_to_take_a_scratch_is_handed_to_no_link_that_said_no_settles_landed() {
    // Whether the ask is handed to tern's link, which connected by
    // `line`, or what its asker is told in its place.
    let handed = |line: &Request| {
        let ask: Carried = serde_json::from_value(said()).expect("the ask reads");
        let (_, link) = Carries::asked(line).expect("a link's line");
        link.reads((ask, ()), "tern").map(|_| ())
    };
    // The line of a link that says `word` and no other as it connects.
    let saying = |word: &str| -> Request {
        let line = json!({"Carry": {"machine": "tern", word: true}});
        serde_json::from_value(line).expect("the line reads")
    };
    let why = "tern's link here is from before this ask, so tern was asked nothing and took no \
               scratch; it is asked again once that link is made afresh";
    assert_eq!(
        handed(&saying("settles")),
        Err(why.to_owned()),
        "a link that said no `settles_landed` is handed none"
    );
    assert_eq!(
        handed(&saying("settles_landed")),
        Ok(()),
        "a link that said the word is handed the ask"
    );
    assert_eq!(
        handed(&carries("tern", false)),
        Ok(()),
        "a link of this build says the word as it connects"
    );
}
