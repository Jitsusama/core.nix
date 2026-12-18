//! An ask to settle a carry as a node hands it to a link another
//! machine dialled: the session and the tree it names cross the
//! node's socket as they were said, and the ask is put to no end
//! whose hello says no `settles` and handed to no link whose `Carry`
//! said none, its asker told in words of the ask's own that the
//! machine was asked nothing.

use super::*;
use crate::link::asks::older::{cannot_carry, too_old_for};
use crate::link::membership::{Membership, Realm};

mod landed;

/// An ask to settle the carry of a session, of the one tree `tree`
/// where one is given, as a node says it to a link.
fn said_of(tree: Option<&str>) -> Value {
    let mut asked = json!({"session": "5e551011"});
    if let Some(tree) = tree {
        asked["tree"] = json!(tree);
    }
    json!({ "Settle": asked })
}

/// Holds that `said`, an ask as a node says it to a link, is handed
/// to no link whose `Carry` said `older` and no `word`, its asker
/// told `why`, and is handed to one that said `word`, as a link of
/// this build says as it connects.
pub(super) fn handed_only_to_a_link_that_says(word: &str, said: &Value, older: &str, why: &str) {
    let asked = || {
        let carried: Carried = serde_json::from_value(said.clone()).expect("the ask reads");
        (carried, ())
    };
    let said_by = |word: &str| {
        let line = json!({"Carry": {"machine": "tern", word: true}});
        let line: Request = serde_json::from_value(line).expect("the line reads");
        Carries::asked(&line).expect("a link's line").1
    };
    assert_eq!(
        said_by(older).reads(asked(), "tern").map(|_| ()),
        Err(why.to_owned()),
        "a link that said no `{word}` is handed none"
    );
    assert_eq!(
        said_by(word).reads(asked(), "tern").map(|_| ()),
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

// The machine asked lets go the trees of the session named, or the
// one tree, so both reach the link that carries the ask as the
// node said them: no tree where it names none.
#[test]
fn the_session_and_the_tree_cross_the_nodes_socket_with_an_ask_to_settle() {
    for said in [said_of(None), said_of(Some("/w/harbour"))] {
        let carried: Carried = serde_json::from_value(said.clone()).expect("the ask reads");
        assert_eq!(
            crossing(carried.asked().0),
            Some(said),
            "handed on as it was said, with no tree where none was"
        );
    }
}

// An end from before the ask skips its frame as one it can't read,
// and the asker would wait on an answer that never comes. So the
// ask is put to no end whose hello lacks the word, and its asker
// is told that machine was asked nothing and when to ask again.
#[test]
fn an_ask_to_settle_is_put_to_no_end_whose_hello_says_no_settles() {
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let mut said = serde_json::to_value(tern.hello()).expect("a hello is said");
    let this = serde_json::from_value(said.clone()).expect("the hello reads");
    said["settles"] = json!(false);
    let before = serde_json::from_value(said).expect("the hello reads");
    let asked: Carried = serde_json::from_value(said_of(None)).expect("the ask reads");
    let asked = asked.asked().0;
    assert_eq!(
        cannot_carry(&asked, &this),
        None,
        "an end of this build says the word in its hello, and is asked"
    );
    let cannot =
        cannot_carry(&asked, &before).expect("an end that says no `settles` is asked none");
    assert_eq!(
        too_old_for("tern", "skiff", cannot),
        "tern runs a node from before this ask, so it was asked nothing and let no tree go; \
         ask again once its node starts on a build that holds the ask",
        "and its asker is told so in words of this ask's own"
    );
}

// A link runs apart from its node and may be from before it: one
// from before the ask reads its line as none of a node's. So the
// ask is handed only to a link that said it carries one as it
// connected, which a link of this build says.
#[test]
fn an_ask_to_settle_is_handed_to_no_link_that_said_no_settles() {
    handed_only_to_a_link_that_says(
        "settles",
        &said_of(None),
        "stands",
        "tern's link here is from before this ask, so tern was asked nothing and let no tree \
         go; ask again once that link is made afresh",
    );
}

/// An ask whether the carry of a session would land, as a node says
/// it to a link.
fn lands_said() -> Value {
    json!({"Lands": {"session": "5e551011", "quest": "QEST-20261115-HARBOR",
    "fence": "strict", "trees": [{
        "path": "~/w/harbour", "origin": "git@forge.example:quay/harbour.git",
        "branch": "harbour", "head": "0123456789abcdef0123456789abcdef01234567",
        "uncommitted": true,
    }]}})
}

// An ask whether a carry would land goes the way an ask to settle
// does: it crosses the node's socket to a link the other machine
// dialled as it was said, it is put to no end whose hello says no
// `lands`, and it is handed to no link that said none as it
// connected. Its asker is told each in the words every line that is
// no answer to it opens with, so it carries on as with no ask.
#[test]
fn an_ask_whether_a_carry_would_land_goes_only_where_it_is_read() {
    let read = || serde_json::from_value::<Carried>(lands_said()).expect("the ask reads");
    assert_eq!(
        crossing(read().asked().0),
        Some(lands_said()),
        "handed on as it was said, the fence and what a tree says of itself with it"
    );
    let tern = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let mut said = serde_json::to_value(tern.hello()).expect("a hello is said");
    let this = serde_json::from_value(said.clone()).expect("the hello reads");
    said["lands"] = json!(false);
    let before = serde_json::from_value(said).expect("the hello reads");
    let asked = read().asked().0;
    assert_eq!(
        cannot_carry(&asked, &this),
        None,
        "an end of this build says the word in its hello, and is asked"
    );
    let cannot = cannot_carry(&asked, &before).expect("an end that says no `lands` is asked none");
    assert_eq!(
        too_old_for("tern", "skiff", cannot),
        "tern can't say whether this carry would land: its node is from before this ask",
        "and its asker is told so as every line that is no answer is said"
    );
    let said_by = |line: Value| {
        let line: Request = serde_json::from_value(line).expect("the line reads");
        Carries::asked(&line).expect("a link's line").1
    };
    let older = said_by(json!({"Carry": {"machine": "tern", "settles": true}}));
    assert_eq!(
        older.reads((read(), ()), "tern").map(|_| ()),
        Err(
            "tern can't say whether this carry would land: the link that reaches it is from \
             before this ask"
                .to_owned()
        ),
        "a link that said no `lands` is handed none"
    );
    let newer = said_by(json!({"Carry": {"machine": "tern", "lands": true}}));
    assert_eq!(
        newer.reads((read(), ()), "tern").map(|_| ()),
        Ok(()),
        "a link that said the word is handed the ask"
    );
    let this = Carries::asked(&carries("tern", false))
        .expect("a link's line")
        .1;
    assert_eq!(
        this.reads((read(), ()), "tern").map(|_| ()),
        Ok(()),
        "a link of this build says the word as it connects"
    );
}
