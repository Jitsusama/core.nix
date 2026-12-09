//! What the telling of a seat nothing said again said untruly or to
//! the seat itself: the log's reason where a seat this node can't
//! read is told to nobody, a seat that names its own session's id
//! as its orchestrator, an unread seat the book names as its own
//! hold's starter, one the book names alone, and one that names an
//! address past those its connection keeps.

use serde_json::json;

use super::super::presence;
use super::connects;
use super::says;
use super::unsaid::{booked, hangs_up, later, told, told_to};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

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

/// Has the book of `shared` say OAR001 started what is held here as
/// 5e551011, for no owner.
fn started_alone(shared: &Shared<Memory>) {
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001"});
    let asked: crate::node::starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = shared.starts.admit(asked).expect("it may start");
    let landed = ("skiff".to_owned(), "5e551011".to_owned());
    shared.starts.keep(admitted, Ok(landed), 0);
}

// Where the book names the seat itself as its hold's starter, and
// no owner, nobody is told, and the log said the book named no
// starter or owner, which it did (council 000053). The log says the
// book names none but the seat itself.
#[tokio::test(start_paused = true)]
async fn a_seat_the_book_names_alone_is_said_so_in_the_log() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared);
    let seat = connects(&shared, &holdings, Some(500));
    let answer = seat.be(presence("05f6", "OAR001"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    seat.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    assert_eq!(
        says(
            "its last presence names no orchestrator but itself and the book none but \
             the seat itself as starter or owner of its hold"
        ),
        1,
        "and the log says whom the book names"
    );
    assert_eq!(
        says("the book no starter or owner of its hold"),
        0,
        "not that it names none"
    );
}

// A connection keeps the first 64 addresses its presence lists, and
// a seat's own names were taken from it in place of the presence
// read, not beside it: one that listed more and named its 65th as
// its orchestrator was told there, where nothing hears, and its
// hold's starter and owner were not (council 000053). Each address
// the presence read lists is its own too.
#[tokio::test(start_paused = true)]
async fn a_seat_that_names_its_65th_address_is_told_by_the_book() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let seat = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    let listed: Vec<String> = (1..=65).map(|nth| format!("ADDR{nth:02}")).collect();
    said["addresses"] = json!(listed);
    said["orchestratedBy"] = json!("ADDR65");
    let kept = crate::forage::addresses(&said["addresses"]);
    assert_eq!(kept.len(), 64, "a connection keeps 64 of them");
    assert!(!kept.iter().any(|one| one == "ADDR65"), "and not the 65th");
    let answer = seat.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    seat.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "its hold's starter and owner, and no address of its own"
    );
}

// A presence the store reads that lists no address reads as no
// session's, and what it named is not known: the log says the node
// can't read it, as of one the store reads none of, and its lead is
// not told (council 000055).
#[tokio::test(start_paused = true)]
async fn a_seat_whose_presence_lists_no_address_is_said_as_unread_in_the_log() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    let seat = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["addresses"] = json!([]);
    said["orchestratedBy"] = json!("LEAD01");
    let answer = seat.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    seat.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    assert_eq!(
        says(
            "this node can't read its last presence and the book names no starter or \
             owner of its hold"
        ),
        1,
        "and the log says it is unread"
    );
}
