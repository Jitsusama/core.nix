//! What the store refused of a seat nothing said again: a finding
//! the store refuses for a cell is owed to that cell, and told it
//! once more as its hold's pace ends, saying so, whichever other
//! cell the store took it for.

use super::super::presence;
use super::connects;
use super::unsaid::{booked, hangs_up, later, presents, told, told_to};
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

// A five-minute telling the store refused for every cell stands on
// and is tried whole once the pace is over, as before any was owed
// (council 000065, F4): it is written anew then, and none of it
// reads as told again. It fails where that telling is spent and
// owed to its cells instead.
#[tokio::test(start_paused = true)]
async fn a_five_minute_telling_the_store_refused_each_cell_is_tried_whole() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OAR001", "@OWN001"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert!(told(&shared).is_empty(), "the store refuses each");

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001", "peer.own001"], "each is told");
    for (to, text) in &said {
        assert!(!text.contains(AGAIN), "{to} reads it as a first: {text}");
        assert!(
            text.contains("for the last 10 min"),
            "{to} reads it as written now: {text}"
        );
    }
}

// What the store refuses a cell twice is told it no more, however
// long the store then takes it (council 000065, F9). It fails where
// what is left of a finding told again is owed again.
#[tokio::test(start_paused = true)]
async fn what_the_store_refuses_a_cell_twice_is_told_it_no_more() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OWN001"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared), ["peer.oar001"], "refused both times");

    shared.store.refuse_messages_to(&[]);
    for _ in 0..3 {
        later(5).await;
        holdings.let_go_ended(&shared);
    }
    assert_eq!(told_to(&shared), ["peer.oar001"], "and tried no more");
}

// A finding a pace holds back keeps its turn whatever the store
// refused of the one told before it (council 000065, F11): it is
// told as the pace ends, saying it was held back. It fails where
// what is owed again takes the place of the one held back.
#[tokio::test(start_paused = true)]
async fn what_the_store_refused_takes_no_place_of_a_finding_held_back() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    later(5).await;
    shared.store.refuse_messages_to(&["@OWN001"]);
    third.leave();
    let _fourth = presents(&shared, &holdings, ("08c9", "4WRKR8", "LEAD04"));
    let to = told_to(&shared);
    assert!(
        to.contains(&"peer.lead02".to_owned()) && !to.contains(&"peer.lead03".to_owned()),
        "the older is told, the owner refused, and the newer held back: {to:?}"
    );

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let newer = said.iter().find(|(to, _)| to == "peer.lead03");
    let Some((_, text)) = newer else {
        panic!("the one held back is told as the pace ends: {said:?}");
    };
    for part in ["3WRKR7 on skiff", "This node held this back"] {
        assert!(text.contains(part), "it says {part:?}: {text}");
    }
}

// The orchestrator a seat named refused alone, its hold's starter
// and owner told: the telling is spent, and the orchestrator is told
// again as the pace ends, the book's cells once. One told again
// was held back by no pace and does not say it was (council 000065,
// F10 and F15).
#[tokio::test(start_paused = true)]
async fn an_orchestrator_the_store_refused_alone_is_told_again_and_the_book_once() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    shared.store.refuse_messages_to(&["@LEAD01"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "the book's cells alone"
    );

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.lead01", "peer.oar001", "peer.own001"],
        "the orchestrator is told as the pace ends, the book's cells once"
    );
    let text = &said[0].1;
    assert!(text.contains(AGAIN), "it reads why it is late: {text}");
    assert!(
        !text.contains("This node held this back"),
        "no pace held it back: {text}"
    );
}
