//! An ask of who started a hold names nothing its node reads: one
//! that names a `conversation` is answered as one that names none,
//! with the start of its asker's own hold.

use serde_json::json;

use super::super::asker::{asked, present};
use super::super::reads::{client_with, worker_machine};
use super::{AT, booked};
use crate::node::worker::Holdings;

// No node tells who is joined to a conversation a pi host holds, so
// an ask of a start that names one, whatever it says of it, is of
// the asker's own hold's start, as an ask that names none is: on a
// connection whose one ask it is, and on the one that holds a
// presence, which goes on after.
#[tokio::test]
async fn an_ask_of_a_start_that_names_a_conversation_is_told_its_own_holds_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let by_osprey = json!({"at": AT, "by": {"Agent": "fence"}, "started_by": "OSPREY"});
    booked(&machine, by_osprey, "skiff", "5e551011");
    let own = json!({"Ok": {"StartedOwn": {
        "held": "5e551011",
        "by": {"cell": "OSPREY"},
        "at": AT,
    }}});
    let mut session = present(&machine, &Holdings::default(), "01c3").await;
    for named in [
        json!({}),
        json!({"conversation": null}),
        json!({"conversation": "c-kite"}),
        json!({"conversation": "k".repeat(257)}),
        json!({"conversation": 7}),
    ] {
        let ask = json!({"StartedOwn": named});
        let alone = client_with(&machine, &Holdings::default());
        let (_, told) = asked(alone, ask.clone()).await;
        assert_eq!(
            told, own,
            "wanted the start of its own hold, of a connection whose one ask is {ask}"
        );
        let (went_on, after) = asked(session, ask.clone()).await;
        assert_eq!(
            after, own,
            "wanted the start of its own hold, of {ask} asked after a presence"
        );
        session = went_on;
    }
    let (_, tidies) = asked(session, json!({"Tidies": {}})).await;
    assert!(
        tidies["Ok"]["Tidies"].is_object(),
        "wanted the connection that holds a presence to go on to what the node tidies: {tidies}"
    );
}
