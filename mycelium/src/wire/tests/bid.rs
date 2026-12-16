//! What a surface asks as the person bids on a change, and the bidding
//! the node answers, as the socket reads each and writes it back.

use serde_json::{Value, json};

use crate::record::bidding::{Bidding, Mode};
use crate::wire::{Bid, Bidden, Request, Response};

const TIDE: &str = "https://harbour.example/tide/pull/12";

/// Why `said` reads as no ask, in the reader's own words.
pub(super) fn unread(said: Value) -> String {
    match serde_json::from_value::<Request>(said) {
        Ok(read) => panic!("wanted no ask, and it read: {read:?}"),
        Err(error) => error.to_string(),
    }
}

/// The ask a launcher makes as the person bids to post on [`TIDE`].
fn asked() -> Value {
    json!({"Bid": {"change": TIDE, "mode": "post", "by": "press", "surface": "launcher"}})
}

#[test]
fn a_bid_is_read_as_its_surface_asks_it_and_written_back_the_same() {
    let read: Request = serde_json::from_value(asked()).expect("the ask reads");
    let bid = Bid {
        change: TIDE.to_owned(),
        mode: Mode::Post,
        by: "press".to_owned(),
        surface: "launcher".to_owned(),
        showing: None,
    };
    assert_eq!(read, Request::Bid(bid), "the ask read as another");
    let written = serde_json::to_value(&read).expect("the ask writes");
    assert_eq!(written, asked(), "the ask is written otherwise than read");
}

#[test]
fn a_bid_that_leaves_a_field_out_or_says_one_more_is_no_ask() {
    for key in ["change", "mode", "by", "surface"] {
        let mut said = asked();
        said["Bid"].as_object_mut().expect("a bid").remove(key);
        assert_eq!(
            unread(said),
            format!("missing field `{key}`"),
            "a bid with no `{key}` is refused for another reason"
        );
    }
    for more in ["person", "at"] {
        let mut said = asked();
        let bid = said["Bid"].as_object_mut().expect("a bid");
        bid.insert(more.to_owned(), json!("2026-12-14T15:00:00Z"));
        assert_eq!(
            unread(said),
            format!(
                "unknown field `{more}`, expected one of `change`, `mode`, `by`, `surface`, \
                 `showing`"
            ),
            "a bid naming its `{more}` is refused for another reason"
        );
    }
}

// A press is on what its row showed, so a bid may name that showing.
// The socket reads any text there, which the node holds to a
// showing's shape, and a bid that names none is the ask it always
// was, to the byte.
#[test]
fn a_bid_that_names_its_showing_is_read_and_written_back_with_it() {
    let shown = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let mut said = asked();
    said["Bid"]["showing"] = json!(shown);
    let read = serde_json::from_value::<Request>(said.clone());
    let read = read.expect("a bid that names its showing reads");
    let written = serde_json::to_value(&read).expect("the ask writes");
    assert_eq!(written, said, "the ask is written otherwise than read");
    let plain: Request = serde_json::from_value(asked()).expect("the ask reads");
    assert_eq!(
        serde_json::to_value(&plain).expect("the ask writes"),
        asked(),
        "a bid that names no showing is written with one"
    );
    said["Bid"]["showing"] = json!(null);
    assert_eq!(
        unread(said),
        "invalid type: null, expected a string",
        "a bid whose showing is said as nothing is refused for another reason"
    );
}

#[test]
fn a_bid_in_a_mode_this_node_doesnt_know_is_no_ask() {
    let mut said = asked();
    let bid = said["Bid"].as_object_mut().expect("a bid");
    bid.insert("mode".to_owned(), json!("arrange"));
    assert_eq!(
        unread(said),
        "unknown variant `arrange`, expected one of `post`, `show`, `decline`",
        "a bid to `arrange` is refused for another reason"
    );
}

#[test]
fn the_bidding_kept_is_answered_as_the_bid_with_its_person_and_its_instant() {
    let Request::Bid(bid) = serde_json::from_value(asked()).expect("the ask reads") else {
        panic!("the ask read as another");
    };
    // What the bid said, by the same four names, and what the node wrote.
    let said = json!({"Bidding": {
        "change": bid.change,
        "person": "person",
        "mode": bid.mode,
        "by": bid.by,
        "surface": bid.surface,
        "at": "2026-12-14T15:00:00Z",
    }});
    let read: Response = serde_json::from_value(said.clone()).expect("the answer reads");
    let Response::Bidding(kept) = &read else {
        panic!("the answer read as another: {read:?}");
    };
    let Bidding { person, at, .. } = &**kept;
    assert_eq!(person, "person");
    assert_eq!(at.to_string(), "2026-12-14T15:00:00Z");
    let written = serde_json::to_value(&read).expect("the answer writes");
    assert_eq!(written, said, "the answer is written otherwise than read");
}

// A later node may tell a bidding in a shape this one doesn't know:
// the socket reads the ask all the same, and the node says what it
// can't read.
#[test]
fn a_bidding_a_link_heard_is_read_whatever_it_holds_and_written_back_the_same() {
    let told = json!({"change": TIDE, "person": "person", "mode": "narrow", "until": 7});
    let asked = json!({"Bidden": {"from": "osprey", "bidding": told}});
    let read: Request = serde_json::from_value(asked.clone()).expect("the ask reads");
    let heard = Bidden {
        from: "osprey".to_owned(),
        bidding: told,
    };
    assert_eq!(read, Request::Bidden(heard), "the ask read as another");
    let written = serde_json::to_value(&read).expect("the ask writes");
    assert_eq!(written, asked, "the ask is written otherwise than read");
    let more = json!({"Bidden": {"from": "osprey", "bidding": {}, "to": "skiff"}});
    assert_eq!(
        unread(more),
        "unknown field `to`, expected `from` or `bidding`",
        "a field the ask doesn't hold is refused for another reason"
    );
}

// Who told it and what was told are both the ask: with either left
// out the node would have no name to say in its refusal, or nothing
// to refuse.
#[test]
fn a_bidding_a_link_heard_that_leaves_out_who_told_it_or_what_is_no_ask() {
    for (said, missing) in [
        (json!({"Bidden": {"bidding": {}}}), "from"),
        (json!({"Bidden": {"from": "osprey"}}), "bidding"),
    ] {
        assert_eq!(
            unread(said),
            format!("missing field `{missing}`"),
            "one with no `{missing}` is refused for another reason"
        );
    }
}
