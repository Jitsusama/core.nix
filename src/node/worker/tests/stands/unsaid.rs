//! A seat whose program hung up and that nothing in its hold said
//! again, told once to whoever leads it: the orchestrator its last
//! presence names, else its hold's starter and owner by the book,
//! else the log alone. Told once it has stood five minutes in a hold
//! that lives, and at once where another session presents in its
//! hold or its hold parks with no word of a park.

use std::fs;
use std::time::Duration;

use serde_json::json;

use super::super::presence;
use super::kept::{parks, rests, said_as};
use super::{connects, says, stands};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// What the node of `shared` told of seats not said again: the group
/// each finding went to, and its words.
fn told(shared: &Shared<Memory>) -> Vec<(String, String)> {
    let store = &shared.store;
    let mut told: Vec<(String, String)> = (store.message_ids(0).iter())
        .filter_map(|id| store.message(id))
        .filter_map(|body| crate::mesh::message(&body))
        .filter(|told| told.text.contains("hung up at"))
        .map(|told| {
            let to: Vec<&str> = told
                .groups
                .iter()
                .map(crate::group::Group::as_str)
                .collect();
            (to.join(" "), told.text)
        })
        .collect();
    told.sort();
    told
}

/// Has session 05f6, which says `lead` orchestrates it, if any,
/// present in hold 5e551011 and hang up while that hold lives.
fn hangs_up(shared: &Shared<Memory>, holdings: &Holdings, lead: Option<&str>) {
    let seat = connects(shared, holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["title"] = json!("Mend the \"gate\"");
    if let Some(lead) = lead {
        said["orchestratedBy"] = json!(lead);
    }
    let answer = seat.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    seat.leave();
}

/// Has the book of `shared` say OAR001 started what is held here as
/// 5e551011, for the owner OWN001.
fn booked(shared: &Shared<Memory>) {
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                      "owner": "OWN001"});
    let asked: crate::node::starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = shared.starts.admit(asked).expect("it may start");
    let landed = ("skiff".to_owned(), "5e551011".to_owned());
    shared.starts.keep(admitted, Ok(landed), 0);
}

/// Lets `minutes` pass on the node's clock.
async fn later(minutes: u64) {
    tokio::time::advance(Duration::from_secs(minutes * 60)).await;
}

// 8 December 2026: a room's harness quit a hub for a newly laid
// harness, and the start its holder made again found no record of the
// session and sat at a prompt. The node kept the hub's presence
// standing, as it does through any start-again, and told no one: for
// seventeen minutes no cell knew, until a hand found it. A start made
// again says itself within moments, so one that has stood five
// minutes with its hold living is told to the orchestrator its last
// presence names, once, at the look the node already makes each
// minute, and nothing is let go, woken or started by it. The lead it
// names is told alone, whoever the book says started its hold.
#[tokio::test(start_paused = true)]
async fn a_seat_nothing_says_again_in_its_living_hold_is_told_to_its_lead_once() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("lead01"));
    holdings.let_go_ended(&shared);
    later(4).await;
    holdings.let_go_ended(&shared);
    let early = told(&shared);
    assert!(
        early.is_empty(),
        "a start made again has a minute yet: {early:?}"
    );

    later(1).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 1, "its lead is told: {said:?}");
    let (to, text) = &said[0];
    assert_eq!(to, "peer.lead01", "by the address its presence named");
    for part in [
        "3WRKR5 on skiff",
        "held 5e551011",
        "titled \"Mend the 'gate'\"",
        "for the last 5 min",
        "its session is 05f6",
        "`mycelium attach 5e551011`",
    ] {
        assert!(text.contains(part), "it says {part:?}: {text}");
    }
    assert!(stands(&shared.store, "05f6"), "and it stands as it did");
    assert_eq!(says("told LEAD01 that 05f6"), 1, "and the log says so");

    later(60).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 1, "it is told once");
}

// A presence that names no orchestrator, or names what reads as no
// address, is told to the cells the book of starts names for its
// hold: the one that started it and the owner its start named.
#[tokio::test(start_paused = true)]
async fn one_that_names_no_lead_is_told_to_its_holds_starter_and_owner() {
    for lead in [None, Some("not an address")] {
        let room = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::room(room.path(), None);
        let holdings = Holdings::default();
        booked(&shared);
        hangs_up(&shared, &holdings, lead);
        later(5).await;
        holdings.let_go_ended(&shared);
        let said = told(&shared);
        let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(to, ["peer.oar001", "peer.own001"], "led by {lead:?}");
    }
}

// One nobody leads by the node's own knowing, as a session carried
// here whose presence names no orchestrator and whose arrival the
// book of the machine it left keeps, is said in the log alone, once.
#[tokio::test(start_paused = true)]
async fn one_nobody_leads_is_said_in_the_log_alone() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    later(5).await;
    holdings.let_go_ended(&shared);
    later(1).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "no cell is told: {said:?}");
    assert_eq!(says("nobody is told that 05f6"), 1, "the log says so once");
}

// A seat is never told of itself: one whose presence names its own
// address as its orchestrator, as a hub may, leads to nobody, and the
// log says so.
#[tokio::test(start_paused = true)]
async fn a_seat_that_names_itself_its_lead_is_told_to_nobody() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("3wrkr5"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "it is not told of itself: {said:?}");
    assert_eq!(says("nobody is told that 05f6"), 1, "the log says so");
}

// The program a hold starts again says itself within the wait: it
// takes the presence over, and nothing is told of it however long it
// then runs. Should it hang up again, the wait is counted from that
// close.
#[tokio::test(start_paused = true)]
async fn a_seat_said_again_within_the_wait_is_told_to_nobody() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    later(4).await;
    let again = connects(&shared, &holdings, Some(500));
    let answer = again.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is said again: {answer:?}");
    later(30).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(
        said.is_empty(),
        "one said again is told of to nobody: {said:?}"
    );

    let mut leading = presence("05f6", "3WRKR5");
    leading["orchestratedBy"] = json!("LEAD01");
    let answer = again.be(leading);
    assert!(answer.is_ok(), "it says its lead again: {answer:?}");
    again.leave();
    later(4).await;
    holdings.let_go_ended(&shared);
    assert!(
        told(&shared).is_empty(),
        "its second close has a minute yet"
    );
    later(1).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 1, "and is told five minutes on");
}

// A start that finds no record of its session comes up as another:
// the node lets go the one that stood, since its hold's program is
// that other now, which until now only the log said. Its lead is told
// at once, by what the presence said before it went.
#[tokio::test(start_paused = true)]
async fn a_seat_whose_hold_comes_up_as_another_session_is_told_at_once() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let other = connects(&shared, &holdings, Some(500));
    let answer = other.be(presence("06a7", "2WRKR6"));
    assert!(answer.is_ok(), "another presents in its hold: {answer:?}");
    let said = told(&shared);
    assert_eq!(said.len(), 1, "its lead is told with no wait: {said:?}");
    let (to, text) = &said[0];
    assert_eq!(to, "peer.lead01");
    assert!(
        text.contains("its hold now runs another session, 06a7"),
        "it names the session that came up: {text}"
    );
    assert!(
        !stands(&shared.store, "05f6"),
        "and it is let go, as before"
    );

    // The same session presenting is the start made again: no word.
    other.leave();
    let same = connects(&shared, &holdings, Some(500));
    let answer = same.be(presence("06a7", "2WRKR6"));
    assert!(answer.is_ok(), "it is said again: {answer:?}");
    assert_eq!(told(&shared).len(), 1, "of which nothing is told");
}

// A holder parks a program that quit unasked too often, and the node
// lets go a seat whose hold parked though its last word was not that
// it parked, which until now only the log said. Its lead is told at
// once. One whose last word was that it parked is kept parked, there
// to be woken, and nothing is told of it; nor of one whose hold has
// ended, which the record of lanes lost tells where it was no end
// asked.
#[tokio::test(start_paused = true)]
async fn a_seat_whose_hold_parks_with_no_word_of_a_park_is_told_at_once() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    hangs_up(&shared, &holdings, Some("LEAD01"));
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 1, "its lead is told with no wait: {said:?}");
    assert!(
        said[0].1.contains("its hold has parked"),
        "it says the hold parked: {}",
        said[0].1
    );
    assert!(
        !stands(&shared.store, "05f6"),
        "and it is let go, as before"
    );

    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let parking = connects(&shared, &holdings, Some(500));
    said_as(&parking, "parked").expect("it is present, parked");
    parking.leave();
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    later(10).await;
    holdings.let_go_ended(&shared);
    assert!(stands(&shared.store, "05f6"), "one that parked is kept");
    assert!(told(&shared).is_empty(), "and nothing is told of it");

    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    fs::remove_file(shared.held.join("5e551011.json")).expect("its hold's record goes");
    holdings.let_go_ended(&shared);
    assert!(!stands(&shared.store, "05f6"), "one whose hold ended goes");
    assert!(told(&shared).is_empty(), "and nothing is told of it here");
}

// A seat that said it parked is kept while its hold is parked, and a
// parked hold starts nothing, so nothing is waited on. Woken hours
// on, the program its hold starts has the same five minutes to say
// itself, counted from the look that first finds the hold woken: a
// wait counted from the close told every woken seat's lead at once.
// One whose waking never says it is told then.
#[tokio::test(start_paused = true)]
async fn a_parked_seat_woken_is_given_the_wait_anew_from_its_waking() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let parking = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["state"] = json!("parked");
    said["orchestratedBy"] = json!("LEAD01");
    let answer = parking.be(said);
    assert!(answer.is_ok(), "it is present, parked: {answer:?}");
    parking.leave();
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    later(240).await;
    holdings.let_go_ended(&shared);

    rests(&hold, false);
    holdings.let_go_ended(&shared);
    later(4).await;
    holdings.let_go_ended(&shared);
    let early = told(&shared);
    assert!(early.is_empty(), "woken, it has a minute yet: {early:?}");
    later(1).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 1, "one whose waking never says it: {said:?}");
    assert!(
        said[0].1.contains("for the last 5 min"),
        "it counts from the waking: {}",
        said[0].1
    );
}

// A node started again takes up a presence kept for a parked hold by
// its mark, and never saw its connection close. Woken there, the seat
// is waited on by nothing and told of to nobody: the node can't say
// when it hung up, and tells of no close it never saw.
#[tokio::test(start_paused = true)]
async fn a_node_started_again_tells_of_no_close_it_never_saw() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    booked(&shared);
    parks(&shared, &holdings, &hold);
    holdings.let_go_ended(&shared);
    shared.store.start_node_again();
    let after = Holdings::default();
    after.let_go_ended(&shared);
    assert!(stands(&shared.store, "05f6"), "it is taken up, parked");

    rests(&hold, false);
    after.let_go_ended(&shared);
    later(10).await;
    after.let_go_ended(&shared);
    assert!(stands(&shared.store, "05f6"), "woken, it stands");
    let said = told(&shared);
    assert!(said.is_empty(), "and nothing is told of it: {said:?}");
}
