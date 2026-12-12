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
use super::asked::{ago, came_back_from, lifts, skiff_orchestrated};
use super::looked::{answers, looks};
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
fn waits(address: &str, began: jiff::Timestamp) -> String {
    format!(
        "{address} was closed and run again here by 3 failed carries begun within the hour, \
         so an agent's order to carry it waits until {}: order it again then. Nothing an \
         agent asks lifts that wait: where it must move sooner, a session that meets this \
         tells its orchestrator, as a finding",
        lifts(began)
    )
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
