//! The look ahead of an order, of a session the node already told a
//! carry.
//!
//! A command that is refused an order looks again at the sessions it
//! told before it, and that look is asked the count as the first
//! was. A return noted between the two, of a carry begun before the
//! command told anything, brought a session it had told to its
//! count, so the look refused it as though it were yet to be
//! ordered. These hold which sessions the look passes over, by the
//! node's own record of whom it told and when, and that an order is
//! passed over for nothing.
//!
//! One case has the node told an order, as a command does. The rest
//! lay the record as the node keeps it, with no order made, since
//! what they hold is which tellings and which returns are read
//! together, to the instant.

use super::super::weighed::refused;
use super::asked::{ORDERERS, ago, came_back_from, lifts, orders, skiff_orchestrated};
use super::looked::{answers, looks, taken};
use super::*;

/// Has `skiff` keep that it told the session `id` a carry of `quest`
/// to `to`, ordered by the cell `by`, at `began`, as it keeps each
/// order it tells.
async fn told(
    skiff: &Shared<Memory>,
    id: &str,
    (quest, by, to): (&str, &str, &str),
    began: jiff::Timestamp,
) {
    let sessions = skiff.lock().state.sessions();
    let session = (sessions.into_iter())
        .find(|one| easing::id(one) == id)
        .expect("the session stands here");
    skiff.carrying.lock().await.push(ToldCarry {
        session,
        quest: quest.to_owned(),
        by: by.to_owned(),
        to: to.to_owned(),
        began,
        carried_on: false,
    });
}

/// The carry OSPREY orders of HARBOR's quest to tern.
const CARRY: (&str, &str, &str) = (QUEST, "OSPREY", "tern");

/// What an agent's look of the session going by `address` is refused
/// with where the earliest of the three failed carries counted began
/// at `began`.
pub(super) fn waits(address: &str, began: jiff::Timestamp) -> String {
    format!(
        "{address} was closed and run again here by 3 failed carries begun within the hour, \
         so an agent's order to carry it waits until {}: order it again then. Nothing an \
         agent asks lifts that wait: where it must move sooner, a session that meets this \
         tells its orchestrator, as a finding",
        lifts(began)
    )
}

// A row on the look ahead of an order (12 December 2026): a session
// its own holder takes back from a third failed carry stands here
// before its node notes that return, so an order of it then reads
// two and tells it, and the look a command asks of those it told,
// once a later order is refused, read three and refused it. The
// node now passes over, in the look, a session it told since the
// carries it noted of it began. A new order of that session is
// asked the count as before, and waits.
#[tokio::test]
async fn a_look_passes_over_a_session_told_since_its_noted_carries_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    let first = ago(now, 50);
    came_back_from(&skiff, "s-harbour", &[first, ago(now, 40)]);
    let ordered = orders(&skiff, "HARBOR", "tern").await;
    assert!(
        matches!(ordered, Answer::Ok(Response::Steered { .. })),
        "below its count it is told: {ordered:?}"
    );
    let let_past = taken(&skiff, looks(QUEST, &["s-harbour"], true)).await;
    came_back_from(&skiff, "s-harbour", &[ago(now, 30)]);
    assert_eq!(
        answers(&skiff, looks(QUEST, &["s-harbour"], true)).await,
        let_past,
        "the look of it is answered as before its third return was noted"
    );
    let again = orders(&skiff, "HARBOR", "tern").await;
    assert_eq!(
        refused(&again),
        waits("HARBOR", first),
        "and a new order of it waits: {again:?}"
    );
}

// The carry a session was told may itself fail and bring it back,
// and the command may be run again while the node still keeps that
// telling. Its return is then of the carry told, noted from that
// carry's own beginning or after it, so the look asks the count:
// of one whose return is noted from a later time, and of one noted
// from the very instant it was told, as a carry the node carried on
// is.
#[tokio::test]
async fn a_look_asks_the_count_of_a_session_whose_told_carry_came_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    let (first, was_told) = (ago(now, 50), ago(now, 20));
    told(&skiff, "s-harbour", CARRY, was_told).await;
    told(&skiff, "s-jetty", CARRY, was_told).await;
    came_back_from(&skiff, "s-harbour", &[first, ago(now, 40), ago(now, 10)]);
    came_back_from(&skiff, "s-jetty", &[first, ago(now, 40), was_told]);
    for (id, address) in [("s-harbour", "HARBOR"), ("s-jetty", "JETTYS")] {
        let said = answered(&skiff, Ok(looks(QUEST, &[id], true))).await;
        assert_eq!(
            refused(&said),
            waits(address, first),
            "the look of {id} waits: {said:?}"
        );
    }
}

// A carry of several is carried on as one, and where it fails each
// of its sessions is noted from the earliest telling of it. So one
// told second has a telling of its own later than the return noted
// of that very carry, and is asked the count all the same: the
// carry began when its first session was told.
#[tokio::test]
async fn a_look_asks_the_count_of_a_session_told_second_in_a_carry_that_came_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    let (first, began) = (ago(now, 50), ago(now, 21));
    told(&skiff, "s-jetty", CARRY, began).await;
    told(&skiff, "s-harbour", CARRY, ago(now, 20)).await;
    came_back_from(&skiff, "s-harbour", &[first, ago(now, 40), began]);
    let said = answered(&skiff, Ok(looks(QUEST, &["s-harbour"], true))).await;
    assert_eq!(
        refused(&said),
        waits("HARBOR", first),
        "the look of it waits: {said:?}"
    );
}

// Which tellings are one carry: those of one quest, ordered by one
// cell, to one machine. An older telling of another session that
// differs in any of the three is another carry, and leaves the
// session passed over; and a session told nothing is passed over
// for no telling of another.
#[tokio::test]
async fn a_look_reads_a_carrys_beginning_from_the_tellings_of_that_carry_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let let_past = taken(&skiff, looks(QUEST, &["s-harbour"], true)).await;
    let now = jiff::Timestamp::now();
    let first = ago(now, 50);
    came_back_from(&skiff, "s-harbour", &[first, ago(now, 40), ago(now, 30)]);
    // Each noted of it before HARBOR was told, so that telling
    // would pass it over were it read as its own.
    came_back_from(&skiff, "s-wren", &[first, ago(now, 45), ago(now, 40)]);
    told(&skiff, "s-harbour", CARRY, ago(now, 20)).await;
    let said = answered(&skiff, Ok(looks(QUEST, &["s-wren"], true))).await;
    assert_eq!(
        refused(&said),
        waits("WRENNS", first),
        "one told nothing waits, whoever else was told: {said:?}"
    );
    for other in [
        (ORDERERS, "OSPREY", "tern"),
        (QUEST, "KESTRL", "tern"),
        (QUEST, "OSPREY", "heron"),
    ] {
        told(&skiff, "s-jetty", other, ago(now, 35)).await;
        assert_eq!(
            answers(&skiff, looks(QUEST, &["s-harbour"], true)).await,
            let_past,
            "an older telling of {other:?} is another carry"
        );
    }
}

// The node's record of whom it told is read under the lock an order
// holds while it is judged and told. A look takes it only where a
// session is at its count, so a look of sessions below theirs is
// answered while an order holds it.
#[tokio::test]
async fn a_look_of_sessions_below_their_count_waits_on_no_order() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    came_back_from(&skiff, "s-harbour", &[ago(now, 50), ago(now, 40)]);
    let _ordering = skiff.carrying.lock().await;
    tokio::time::timeout(
        PATIENCE,
        answers(&skiff, looks(QUEST, &["s-harbour"], true)),
    )
    .await
    .expect("it is answered while the lock is held");
}
