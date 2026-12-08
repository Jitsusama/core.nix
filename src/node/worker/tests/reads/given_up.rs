//! The pin of a place given up: a seat that hangs up while its ask
//! of how a room's take went waits leaves its place to the next, a
//! module of `../reads.rs` that shares `stood.rs`'s helpers.

use serde_json::json;

use super::stood::{asked, beside, handed_nothing, soon, unanswered, went};
use super::{client_of, room};
use crate::node::tests::carried::{carried, handed, said};

// Council 202 (F13), 7 December 2026, the pin: the count of a
// room's asks in hand was tested only where every ask is answered.
// A seat that hangs up while it waits gives its place up, which the
// seats asked after it are owed: asked one after another, each is
// taken once the node has heard the one before hang up, and none is
// refused for a place a seat gone still kept.
#[tokio::test]
async fn a_seat_that_hangs_up_while_it_waits_leaves_its_place_to_the_next() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let (mut lines, mut writing) = carried(&room, &beside("wigeon")).await;
    let of_wigeon = json!({"Stood": {"machine": "wigeon"}});
    let mut first = asked(&room, of_wigeon.clone());
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "wigeon's link is handed the first seat's ask"
    );
    // Six, one after another, each hanging up as it waits: more than
    // a room's places behind the first, were any kept.
    for _ in 0..6 {
        let waits = soon(async {
            loop {
                let mut seat = client_of(&room);
                seat.say(&of_wigeon);
                let read = handed_nothing(&mut lines, asked(&room, json!("Builders")))
                    .await
                    .expect("the seat's run");
                assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
                // Refused only until the node has heard the seat
                // before it hang up; then it is taken and waits.
                if unanswered(&seat) {
                    break seat;
                }
            }
        })
        .await;
        drop(waits);
    }
    said(&mut writing, &json!({"ask": 0, "reply": went("wigeon")})).await;
    assert_eq!(first.await.expect("the seat's run"), went("wigeon"));
    let mut after = asked(&room, of_wigeon);
    assert_eq!(
        handed(&mut lines, &mut after).await,
        json!({"ask": 1, "asked": "Stood"}),
        "one asked after them is handed on, none of the six having been"
    );
    said(&mut writing, &json!({"ask": 1, "reply": went("wigeon")})).await;
    assert_eq!(after.await.expect("the seat's run"), went("wigeon"));
}
