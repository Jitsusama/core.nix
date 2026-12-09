//! What the store refused of a seat nothing said again: a finding
//! the store refuses for a cell is owed to that cell, and told it
//! once more as its hold's pace ends, saying so, whichever other
//! cell the store took it for.

use super::super::presence;
use super::connects;
use super::unsaid::{booked, hangs_up, later, told, told_to};
use crate::node::worker::Holdings;

/// What a finding told again says of why.
const AGAIN: &str = "This node tells this again: its store did not take it for this cell \
                     the first time.";

// A five-minute telling was spent once the store took it for any
// cell, so one it took for the orchestrator a seat named and refused
// for its hold's starter and owner was never tried again (council
// 000064): the session's word was heard and the node's own record
// was left out. What the store refused is owed to the cells it
// refused, and told them as the pace ends, the orchestrator not a
// second time.
#[tokio::test(start_paused = true)]
async fn what_the_store_refused_the_books_cells_is_told_them_as_the_pace_ends() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    shared.store.refuse_messages_to(&["@OAR001", "@OWN001"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01"],
        "the store takes it for the orchestrator alone"
    );

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.lead01", "peer.oar001", "peer.own001"],
        "the starter and owner are told as the pace ends, the orchestrator once"
    );
    assert!(
        !said[0].1.contains(AGAIN),
        "the orchestrator read it the first time: {}",
        said[0].1
    );
    for (to, text) in &said[1..] {
        assert!(text.contains(AGAIN), "{to} reads why it is late: {text}");
        assert!(
            text.contains("for the last 5 min"),
            "{to} reads it as it was written: {text}"
        );
    }

    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 3, "and each is told once");
}

// The owner alone refused, the starter told: the telling was spent
// all the same (council 000064). The owner is told as the pace ends.
#[tokio::test(start_paused = true)]
async fn an_owner_the_store_refused_is_told_though_the_starter_was() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OWN001"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared), ["peer.oar001"], "the starter alone");

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.oar001", "peer.own001"],
        "the owner is told as the pace ends, the starter once"
    );
    assert!(
        said[1].1.contains(AGAIN),
        "it reads why it is late: {}",
        said[1].1
    );
}

// A seat let go as another session presents is told at once and of
// no more, so what the store refused of that telling was in the log
// alone, though the seat is gone and no later look finds it. It is
// told as the pace ends, as any the store refused.
#[tokio::test(start_paused = true)]
async fn a_telling_at_once_the_store_refused_is_told_as_the_pace_ends() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OAR001", "@OWN001"]);
    let other = connects(&shared, &holdings, Some(500));
    let answer = other.be(presence("06a7", "2WRKR6"));
    assert!(answer.is_ok(), "another presents in its hold: {answer:?}");
    assert!(told(&shared).is_empty(), "the store refuses each");

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.oar001", "peer.own001"],
        "each is told as the pace ends"
    );
    for (to, text) in &said {
        assert!(
            text.contains("another session, 06a7, has presented in its hold"),
            "{to} reads what became of it: {text}"
        );
        assert!(text.contains(AGAIN), "{to} reads why it is late: {text}");
    }
}
