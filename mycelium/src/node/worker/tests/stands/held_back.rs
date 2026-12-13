//! What a hold's pace held back of a seat nothing said again: the
//! last finding held back of a hold is told as that hold's pace
//! ends, at the node's look or as the next finding of the hold
//! comes, the older first, saying from when it was held back and how
//! many before it were told to nobody.

use std::fs;
use std::time::Duration;

use super::kept::rests;
use super::unsaid::{hangs_up, later, presents, told, told_to};
use super::{says, stands};
use crate::node::worker::Holdings;

// What the pace held back was in the log alone, and the one held
// back can be the last word on its hold, as its park is (council
// 000050). The last finding held back of a hold is told as that
// hold's pace ends, at the look the node makes each minute, and says
// that it was held back. The pace is counted from the finding told,
// not from the one held back.
#[tokio::test(start_paused = true)]
async fn what_a_pace_held_back_is_told_as_the_pace_ends() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    later(1).await;
    second.leave();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    later(3).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared), ["peer.lead01"], "held back in the pace");

    later(1).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02"],
        "and told five minutes from the one told"
    );
    let text = &told(&shared)[1].1;
    for part in [
        "2WRKR6 on skiff",
        "another session, 07b8, has presented in its hold",
        "\nThis node held this back from 20",
        "Z: of one hold it tells one finding in 5 min.",
    ] {
        assert!(text.contains(part), "it says {part:?}: {text}");
    }
    assert!(
        !text.contains("more of that hold"),
        "none was held back before it: {text}"
    );

    later(60).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared).len(), 2, "and it is told once");
}

// Of the findings a pace holds back of one hold the last is kept,
// since it says what the hold has come to, and it says how many
// before it were told to nobody. The log says the first held back
// and counts the rest of a minute, as it does the closes a held
// program makes as often as it connects (council 000050).
#[tokio::test(start_paused = true)]
async fn of_findings_held_back_the_last_is_told_and_the_rest_counted() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    third.leave();
    let _fourth = presents(&shared, &holdings, ("08c9", "4WRKR8", "LEAD04"));
    assert_eq!(told_to(&shared), ["peer.lead01"], "two are held back");
    assert_eq!(
        (
            says("nobody is told so soon that 06a7"),
            says("nobody is told so soon that 07b8")
        ),
        (1, 0),
        "and the log says the first, at the pace it says a close"
    );
    tokio::time::sleep(Duration::from_secs(61)).await;
    assert_eq!(
        says(
            "1 more of the findings of seats not said again were held back by their holds' \
             pace in the minute now over, the last of 07b8"
        ),
        1,
        "and counts the rest once the minute is over"
    );

    later(4).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead03"],
        "the last held back is told, and not the one before it"
    );
    let text = &told(&shared)[1].1;
    assert!(
        text.contains(
            "Held back before it and told to nobody: 1 more of that hold, which this \
             node counts in its log."
        ),
        "it counts what nobody was told: {text}"
    );
}

// Where the next finding of a hold comes once its pace is over and
// before the node looks, the one held back is told then, being the
// older, and the new one waits its turn.
#[tokio::test(start_paused = true)]
async fn a_finding_held_back_is_told_before_the_next_that_comes() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    third.leave();
    later(5).await;
    let _fourth = presents(&shared, &holdings, ("08c9", "4WRKR8", "LEAD04"));
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02"],
        "the older, held back, is told first"
    );
    let text = &told(&shared)[1].1;
    assert!(
        text.contains("This node held this back"),
        "and says it was held back: {text}"
    );
    holdings.let_go_ended(&shared);
    later(4).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared).len(), 2, "the newer waits the pace out");
    later(1).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02", "peer.lead03"],
        "and is told as it ends"
    );
}

// The finding this was written for: a hold that parks for quitting
// too often inside the pace of a finding told of it. Its park is
// held back and told as the pace ends, though the seat it is of was
// let go as the park was seen.
#[tokio::test(start_paused = true)]
async fn a_park_a_pace_held_back_is_told_as_the_pace_ends() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    assert!(!stands(&shared.store, "06a7"), "it is let go as it parks");
    assert_eq!(told_to(&shared), ["peer.lead01"], "its park is held back");

    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02"],
        "and told as the pace ends, its hold parked yet"
    );
    let text = &told(&shared)[1].1;
    for part in ["its hold has parked", "This node held this back"] {
        assert!(text.contains(part), "it says {part:?}: {text}");
    }
}

// What a pace holds back outlives its hold: a hold that ends with a
// finding owed tells nothing by its end, and the one owed is told as
// the pace ends all the same, since it may be the last word of that
// hold.
#[tokio::test(start_paused = true)]
async fn a_finding_owed_as_its_hold_ends_is_told_all_the_same() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    third.leave();
    fs::remove_file(shared.held.join("5e551011.json")).expect("its hold's record goes");
    holdings.let_go_ended(&shared);
    assert!(!stands(&shared.store, "07b8"), "its hold ended, so it goes");
    assert_eq!(told_to(&shared), ["peer.lead01"], "its end tells nothing");

    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02"],
        "and the one owed is told as the pace ends"
    );
}

// One told at the look counts toward its hold's pace as one told at
// once does: the next finding of that hold is held back five minutes
// from it.
#[tokio::test(start_paused = true)]
async fn a_finding_told_at_the_look_counts_toward_its_holds_pace() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared).len(), 2, "the one held back is told");

    third.leave();
    let _fourth = presents(&shared, &holdings, ("08c9", "4WRKR8", "LEAD04"));
    later(4).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared).len(), 2, "the next is held back by it");
    later(1).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02", "peer.lead03"],
        "for five minutes from the look that told it"
    );
}

// A seat nothing says again is told at five minutes, and waits its
// hold's pace out where a finding of that hold was told since it
// hung up: it is told once that pace is over, saying how long its
// hold has then lived so.
#[tokio::test(start_paused = true)]
async fn a_five_minute_telling_waits_its_holds_pace_out() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    later(1).await;
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    later(1).await;
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    third.leave();
    later(4).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02"],
        "the one held back is told, six minutes in"
    );

    for minutes in [1, 3] {
        later(minutes).await;
        holdings.let_go_ended(&shared);
        let said = told_to(&shared);
        assert_eq!(said.len(), 2, "the last, five minutes unsaid, waits");
    }
    later(1).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02", "peer.lead03"],
        "and is told as that pace ends"
    );
    let text = &told(&shared)[2].1;
    assert!(
        text.contains("for the last 9 min"),
        "it says how long its hold has lived so: {text}"
    );
}

// The notice of a finding held back said the ones before it were in
// the log alone, and the log names the first held back of a minute
// and counts the rest, so one displaced between could be named
// nowhere (council 000052). The notice says what is so: they were
// told to nobody, and the log counts them.
#[tokio::test(start_paused = true)]
async fn each_finding_held_back_before_the_last_is_counted_as_told_to_nobody() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    third.leave();
    let fourth = presents(&shared, &holdings, ("08c9", "4WRKR8", "LEAD04"));
    fourth.leave();
    let _fifth = presents(&shared, &holdings, ("09da", "5WRKR9", "LEAD05"));
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead04"],
        "the last of three held back is told"
    );
    let text = &told(&shared)[1].1;
    assert!(
        text.contains(
            "Held back before it and told to nobody: 2 more of that hold, which this \
             node counts in its log."
        ),
        "it counts each held back before it: {text}"
    );
    assert!(
        !text.contains("log alone"),
        "and sends nobody to a log that names them not: {text}"
    );
}

// A finding held back is told as it was written, up to five minutes
// before, and its words said nothing of when that was (council
// 000052). It says from when the node held it back, by the clock as
// it stood then, and not by the node's own count of time, which
// stands still while a machine sleeps: the clock less an age by
// that count said a later time there, and here, where the count
// moves and the clock does not, an earlier one (council 000055).
#[tokio::test(start_paused = true)]
async fn a_finding_held_back_says_the_clock_as_it_was_held() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let before = jiff::Timestamp::now();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 2, "the one held back is told: {said:?}");
    let text = &said[1].1;
    let from = text.split_once("This node held this back from ");
    let at = from.and_then(|(_, rest)| rest.get(..20));
    let at = at.and_then(|at| at.parse::<jiff::Timestamp>().ok());
    let Some(at) = at else {
        panic!("it says from when, to the second: {text}");
    };
    let late = at.as_second() - before.as_second();
    assert!(
        (-1..=60).contains(&late),
        "the clock as it was held back, {late} s on: {text}"
    );
}
