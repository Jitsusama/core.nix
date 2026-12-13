//! What the store refused of a seat nothing said again: a finding
//! the store refuses for a cell is owed to that cell, and told it
//! once more as its hold's pace ends, saying so, whichever other
//! cell the store took it for.

use super::super::presence;
use super::unsaid::{booked, hangs_up, later, presents, told, told_to};
use super::{connects, says};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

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
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let shared = super::super::reads::worker_machine(room.path(), None);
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

// A later finding of the hold, held back inside the pace, took the
// place of what the store had refused of the one told, and the cell
// it refused was never told it (council 000065, F1). What is owed
// again is kept apart from what a pace holds back, and both are told
// as the pace ends.
#[tokio::test(start_paused = true)]
async fn a_later_finding_of_the_hold_keeps_what_the_store_refused_owed() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OWN001"]);
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    assert_eq!(told_to(&shared), ["peer.oar001"], "the starter alone");
    shared.store.refuse_messages_to(&[]);
    second.leave();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    assert_eq!(told_to(&shared), ["peer.oar001"], "the next is held back");

    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let owner: Vec<&str> = (said.iter())
        .filter(|(to, _)| to == "peer.own001")
        .map(|(_, text)| text.as_str())
        .collect();
    assert_eq!(owner.len(), 2, "the owner is told both: {said:?}");
    let again = owner.iter().find(|text| text.contains("3WRKR5 on skiff"));
    assert!(
        again.is_some_and(|text| text.contains(AGAIN)),
        "the one the store refused it, again: {owner:?}"
    );
    let held = owner.iter().find(|text| text.contains("2WRKR6 on skiff"));
    let Some(held) = held else {
        panic!("and the one its pace held back: {owner:?}");
    };
    assert!(
        held.contains("This node held this back") && !held.contains("more of that hold"),
        "which counts none told to nobody: {held}"
    );
}

// What the store refused of a finding its pace held back, told as
// the pace ended, was in the log alone, though the words of the
// protocol read as if it were owed (council 000065, F3). It is owed
// as any, and told again as the next pace ends, once.
#[tokio::test(start_paused = true)]
async fn what_the_store_refused_of_a_finding_told_late_is_told_again() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    shared.store.refuse_messages_to(&["@OWN001"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let late = || -> Vec<String> {
        (told(&shared).into_iter())
            .filter(|(to, text)| to == "peer.own001" && text.contains("2WRKR6 on skiff"))
            .map(|(_, text)| text)
            .collect()
    };
    assert!(late().is_empty(), "the store refuses the owner");

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let owner = late();
    assert_eq!(owner.len(), 1, "the owner is told as the next pace ends");
    for part in [AGAIN, "This node held this back"] {
        assert!(owner[0].contains(part), "it says {part:?}: {}", owner[0]);
    }

    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(late().len(), 1, "and once");
}

// A finding told again said no time, so a cell that read it five
// minutes or more after it was written could not tell from when it
// was (council 000065, F6). It says when it was written, by the
// clock as it stood then.
#[tokio::test(start_paused = true)]
async fn a_finding_told_again_says_when_it_was_written() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OWN001"]);
    later(5).await;
    let before = jiff::Timestamp::now();
    holdings.let_go_ended(&shared);
    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);

    let said = told(&shared);
    let owner = said.iter().find(|(to, _)| to == "peer.own001");
    let Some((_, text)) = owner else {
        panic!("the owner is told again: {said:?}");
    };
    let from = text.split_once("the first time. It wrote it at ");
    let at = from.and_then(|(_, rest)| rest.get(..20));
    let at = at.and_then(|at| at.parse::<jiff::Timestamp>().ok());
    let Some(at) = at else {
        panic!("it says when it was written, to the second: {text}");
    };
    let late = at.as_second() - before.as_second();
    assert!(
        (-1..=60).contains(&late),
        "the clock as it was written, {late} s on: {text}"
    );
}

// The log said a cell could not be told and not whether the node
// would try again, so a reader of it could not tell a finding owed
// from one lost (council 000065, F24). It says which.
#[tokio::test(start_paused = true)]
async fn the_log_says_whether_what_the_store_refused_is_tried_again() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OWN001"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        (
            says("This node tells it again in 5 min if this node runs till then."),
            says("This node tried it twice and tries it no more.")
        ),
        (1, 0),
        "the first refusal is told again"
    );

    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        (
            says("This node tells it again in 5 min if this node runs till then."),
            says("This node tried it twice and tries it no more.")
        ),
        (1, 1),
        "and the second is not"
    );
}

// A finding told again took its hold's pace anew, though it was the
// turn of one told five minutes before, so the next finding of that
// hold was held back five minutes more (council 000065, F5). One
// told again takes none of the pace.
#[tokio::test(start_paused = true)]
async fn a_finding_told_again_holds_back_no_later_finding_of_its_hold() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OWN001"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "the owner is told again"
    );

    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    let to = told_to(&shared);
    assert!(
        to.contains(&"peer.lead02".to_owned()),
        "the next finding of the hold is told at once: {to:?}"
    );
}

// What the store refuses of a finding its pace held back, told late
// as the next finding of its hold comes and not at the node's look,
// is owed as any (council 000067, F7): no test told one late so and
// had the store refuse it. It fails where what is owed is dropped
// because another finding of the hold is held back by then.
#[tokio::test(start_paused = true)]
async fn what_the_store_refused_of_one_told_late_as_another_comes_is_told_again() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let late = || -> Vec<String> {
        (told(&shared).into_iter())
            .filter(|(to, text)| to == "peer.own001" && text.contains("2WRKR6 on skiff"))
            .map(|(_, text)| text)
            .collect()
    };
    assert!(
        told_to(&shared).contains(&"peer.lead02".to_owned()) && late().is_empty(),
        "the one held back is told as the next comes, the owner refused"
    );

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let owner = late();
    assert_eq!(owner.len(), 1, "the owner is told as the next pace ends");
    for part in [AGAIN, "This node held this back"] {
        assert!(owner[0].contains(part), "it says {part:?}: {}", owner[0]);
    }
    assert!(
        told_to(&shared).contains(&"peer.lead03".to_owned()),
        "beside the one held back since"
    );
}

// What the store refused was told again at the node's look alone,
// so a finding of its hold that came once the pace was over and
// before that look took the pace anew and left it waiting (council
// 000067, F1). It is told as that finding comes, before it.
#[tokio::test(start_paused = true)]
async fn what_the_store_refused_is_told_as_the_next_finding_of_its_hold_comes() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OWN001"]);
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    assert_eq!(told_to(&shared), ["peer.oar001"], "the starter alone");
    shared.store.refuse_messages_to(&[]);
    later(5).await;
    second.leave();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));

    let owner = || -> Vec<String> {
        (told(&shared).into_iter())
            .filter(|(to, _)| to == "peer.own001")
            .map(|(_, text)| text)
            .collect()
    };
    let said = owner();
    assert_eq!(said.len(), 2, "the owner is told both: {said:?}");
    let again = said.iter().find(|text| text.contains("3WRKR5 on skiff"));
    assert!(
        again.is_some_and(|text| text.contains(AGAIN)),
        "the one the store refused it, again: {said:?}"
    );
    let next = said.iter().find(|text| text.contains("2WRKR6 on skiff"));
    assert!(
        next.is_some_and(|text| !text.contains("This node held this back")),
        "and the one that came, which no pace held back: {said:?}"
    );

    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(owner().len(), 2, "and what was owed is told once");
}

// A hold whose sessions present one after another, each just past
// the pace of the last and before the node looks, kept what the
// store refused of each untold for as long as they did, and told it
// all together at the look that came at last (council 000067, F8,
// F11 and F16). Each is told as the next finding comes, so no more
// than one is ever owed.
#[tokio::test(start_paused = true)]
async fn a_hold_that_keeps_presenting_is_told_each_the_store_refused_in_its_turn() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let again = || -> Vec<String> {
        (told(&shared).into_iter())
            .filter(|(_, text)| text.contains(AGAIN))
            .map(|(to, _)| to)
            .collect()
    };
    shared.store.refuse_messages_to(&["@LEAD01"]);
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    assert!(again().is_empty(), "the first orchestrator is refused");

    later(5).await;
    shared.store.refuse_messages_to(&["@LEAD02"]);
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    assert_eq!(
        again(),
        ["peer.lead01"],
        "and told as the next finding comes"
    );

    later(5).await;
    shared.store.refuse_messages_to(&["@LEAD03"]);
    third.leave();
    let _fourth = presents(&shared, &holdings, ("08c9", "4WRKR8", "LEAD04"));
    assert_eq!(
        again(),
        ["peer.lead01", "peer.lead02"],
        "the second in its turn, one pace on"
    );

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        again(),
        ["peer.lead01", "peer.lead02", "peer.lead03"],
        "and the last at the node's look, each once"
    );
}

// The log said of a five-minute telling the store refused for every
// cell that it is tried again in 5 min, as of one owed. That one is
// owed to no cell: it stands on, and is tried whole only where the
// seat stands unsaid still (council 000067, F3, F9 and F12). The
// log says which.
#[tokio::test(start_paused = true)]
async fn the_log_says_a_telling_refused_for_each_cell_waits_on_the_session() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OAR001", "@OWN001"]);
    later(5).await;
    holdings.let_go_ended(&shared);

    assert_eq!(
        (
            says("This node tries each cell again in 5 min if the seat stands unsaid still."),
            says("This node tells it again in 5 min if this node runs till then."),
        ),
        (2, 0),
        "each cell's line says what its next try waits on"
    );
}

/// The sessions this thread's log says `cell` was told of as not
/// said again, in the order it says so. The store keeps no order
/// among what it is told in one millisecond, its ids ending in a
/// number drawn by chance, so the order is read from the log.
fn told_in_order(cell: &str) -> Vec<String> {
    let told = format!("told {cell} that ");
    (crate::lines::said().iter())
        .filter_map(|line| line.split_once(&told))
        .filter_map(|(_, of)| of.split(',').next())
        .map(str::to_owned)
        .collect()
}

/// What the node of `shared` told its hold's owner of seats not
/// said again, in no order.
fn owner_told(shared: &Shared<Memory>) -> Vec<String> {
    (told(shared).into_iter())
        .filter(|(to, _)| to == "peer.own001")
        .map(|(_, text)| text)
        .collect()
}

// Council 000069 (F2, F6, F8, F14 and F18): no test took a turn with
// both something owed again and a finding held back, and none held
// the order that turn promises. As the next finding of the hold
// comes once the pace is over, what the store refused is told
// first, again, then the one held back, and the one that came is
// held back in its place.
#[tokio::test(start_paused = true)]
async fn what_is_owed_is_told_before_the_one_held_back_as_the_next_finding_comes() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    shared.store.refuse_messages_to(&["@OWN001"]);
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    shared.store.refuse_messages_to(&[]);
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    assert_eq!(
        told_to(&shared),
        ["peer.oar001"],
        "the starter alone: the owner is owed it, and the next is held back"
    );

    later(5).await;
    third.leave();
    let _fourth = presents(&shared, &holdings, ("08c9", "4WRKR8", "LEAD04"));
    assert_eq!(
        told_in_order("OWN001"),
        ["05f6", "06a7"],
        "first what the store refused it, then the one held back"
    );
    let owner = owner_told(&shared);
    assert_eq!(owner.len(), 2, "the owner is told both: {owner:?}");
    let reads =
        |of: &str, what: &str| (owner.iter()).any(|text| text.contains(of) && text.contains(what));
    assert!(
        reads("3WRKR5 on skiff", AGAIN),
        "what the store refused it says it is told again: {owner:?}"
    );
    assert!(
        reads("2WRKR6 on skiff", "This node held this back"),
        "and the other that it was held back: {owner:?}"
    );
    assert!(
        !(told(&shared).iter()).any(|(_, text)| text.contains("3WRKR7 on skiff")),
        "and the one that came is held back in its place"
    );

    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_in_order("OWN001"),
        ["05f6", "06a7", "07b8"],
        "which is told as the next pace ends"
    );
    assert!(
        (owner_told(&shared).iter()).any(|text| text.contains("3WRKR7 on skiff")),
        "in a finding of its own"
    );
}

// Council 000069 (F7): a finding a pace held back that the store
// then refuses for every cell stands on no seat, its own let go
// long since. It is owed to each cell and told them again, where
// one kept whole for a seat that stands would be told to nobody.
#[tokio::test(start_paused = true)]
async fn a_finding_held_back_that_the_store_refuses_each_cell_is_owed_them_all() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, None);
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    let late = || -> Vec<(String, String)> {
        (told(&shared).into_iter())
            .filter(|(_, text)| text.contains("2WRKR6 on skiff"))
            .collect()
    };
    shared
        .store
        .refuse_messages_to(&["@LEAD02", "@OAR001", "@OWN001"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert!(late().is_empty(), "the store refuses each cell");
    assert_eq!(
        (
            says("This node tells it again in 5 min"),
            says("if the seat stands unsaid still")
        ),
        (3, 0),
        "the log says each cell is told again, and waits on no seat"
    );

    shared.store.refuse_messages_to(&[]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = late();
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.lead02", "peer.oar001", "peer.own001"],
        "each is told as the next pace ends"
    );
    for (to, text) in &said {
        for part in [AGAIN, "This node held this back"] {
            assert!(text.contains(part), "{to} reads {part:?}: {text}");
        }
    }
}

// Council 000069 (F1, F10, F13 and F16): the lines the log says of
// one finding came with every cell told first and every cell the
// store refused after, where a reader follows a finding cell by
// cell and they once came so. They come in the order of its cells.
#[tokio::test(start_paused = true)]
async fn the_log_says_of_each_cell_of_a_finding_in_their_order() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    shared.store.refuse_messages_to(&["@OAR001"]);
    later(5).await;
    holdings.let_go_ended(&shared);

    let cells = [
        "told LEAD01 that",
        "OAR001 can't be told",
        "told OWN001 that",
    ];
    let said = crate::lines::said();
    let of_it: Vec<&str> = (said.iter())
        .filter_map(|line| cells.into_iter().find(|cell| line.contains(cell)))
        .collect();
    assert_eq!(of_it, cells, "cell by cell: {said:?}");
}
