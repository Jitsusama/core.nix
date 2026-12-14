//! What a surface asks as the person bids on a change, and the bidding
//! the node answers, as the socket reads each and writes it back.

use serde_json::{Value, json};

use crate::record::bidding::{Bidding, Mode};
use crate::wire::{Bid, Request, Response};

const TIDE: &str = "https://harbour.example/tide/pull/12";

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
        let read = serde_json::from_value::<Request>(said);
        assert!(read.is_err(), "a bid with no `{key}` read: {read:?}");
    }
    for more in ["person", "at"] {
        let mut said = asked();
        said["Bid"][more] = json!("2026-12-14T15:00:00Z");
        let read = serde_json::from_value::<Request>(said);
        assert!(read.is_err(), "a bid naming its `{more}` read: {read:?}");
    }
}

#[test]
fn a_bid_in_a_mode_this_node_doesnt_know_is_no_ask() {
    let mut said = asked();
    said["Bid"]["mode"] = json!("arrange");
    let read = serde_json::from_value::<Request>(said);
    assert!(read.is_err(), "a bid to `arrange` read: {read:?}");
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
    let Response::Bidding(Bidding { person, at, .. }) = &read else {
        panic!("the answer read as another: {read:?}");
    };
    assert_eq!(person, "person");
    assert_eq!(at.to_string(), "2026-12-14T15:00:00Z");
    let written = serde_json::to_value(&read).expect("the answer writes");
    assert_eq!(written, said, "the answer is written otherwise than read");
}
