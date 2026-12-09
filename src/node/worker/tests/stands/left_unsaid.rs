//! What the telling of a seat nothing said again said untruly or to
//! the seat itself: the log's reason where a seat this node can't
//! read is told to nobody, a seat that names its own session's id
//! as its orchestrator, and an unread seat the book names as its
//! own hold's starter.

use serde_json::json;

use super::super::presence;
use super::connects;
use super::says;
use super::unsaid::{booked, hangs_up, later, told, told_to};
use crate::node::worker::Holdings;

// A seat still unread at ten minutes is told by the book, and where
// the book names nobody for its hold the log said its last presence
// named no orchestrator but itself, which the node could not know of
// a presence it never read (council 000052). The log says that the
// node can't read it.
#[tokio::test(start_paused = true)]
async fn an_unread_seat_the_book_names_nobody_for_is_said_so_in_the_log() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    shared.store.refuse_presences(&["05f6"]);
    later(10).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    let of = "05f6, which hung up in the hold 5e551011, was not said again there";
    assert_eq!(
        says(&format!(
            "nobody is told that {of}: this node can't read its last presence and the \
             book names no starter or owner of its hold"
        )),
        1,
        "and the log says why, as it is"
    );
    assert_eq!(
        says("its last presence names no orchestrator but itself"),
        0,
        "not what it could not have read"
    );
}

// A session's id reads as an address where it is short and plain,
// and is a name its session is reached by. One that named its own
// id as its orchestrator was told of itself (council 000052). It
// falls to the book, as one that names an address of its own does.
#[tokio::test(start_paused = true)]
async fn a_seat_that_names_its_own_sessions_id_is_told_by_the_book() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let seat = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["orchestratedBy"] = json!("05F6");
    let answer = seat.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    seat.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "its hold's starter and owner, and not itself"
    );
}

// What a seat answers to is kept with its connection, which stands
// through a reading that comes up short. An unread seat the book
// names as its own hold's starter was told of itself, since its own
// names were taken from the presence that could not be read
// (council 000052). It is told to the owner alone, as one read is.
#[tokio::test(start_paused = true)]
async fn an_unread_seat_the_book_names_as_its_own_starter_is_told_to_the_owner_alone() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let seat = connects(&shared, &holdings, Some(500));
    let answer = seat.be(presence("05f6", "OAR001"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    seat.leave();
    shared.store.refuse_presences(&["05f6"]);
    later(10).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared), ["peer.own001"], "never the seat itself");
}
