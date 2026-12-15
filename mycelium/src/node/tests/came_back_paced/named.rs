//! The wait's refusal names the machine its session ran again on.
//!
//! Whoever is refused a carry of a session at its count may read
//! the refusal on another machine than the one that counted, so it
//! says that machine by its name. Each case asks osprey's node of
//! HARBOR's session, three failed carries of which brought it back
//! within the hour, and holds the refusal whole: three ask the count
//! of a carry, and one asks the look ahead of an order.

use super::super::weighed::refused;
use super::asked::{ago, came_back_from, lifts, skiff_orchestrated};
use super::looked::looks;
use super::*;
use crate::acts::TELLS;
use crate::node::carried::paced::Asks;

/// Osprey's node, on which three failed carries brought HARBOR's
/// session back within the hour, and when the first of them began.
/// Its sessions stand in its store as skiff's, so where it is handed
/// no address of one it says that session by its id.
async fn osprey_at_its_count(dir: &Path) -> (Shared<Memory>, jiff::Timestamp) {
    let (mut osprey, _) = skiff_orchestrated(dir).await;
    osprey.machine = "osprey".to_owned();
    let first = ago(jiff::Timestamp::now(), 50);
    let since = [10, 20].map(|minutes| first + jiff::SignedDuration::from_mins(minutes));
    came_back_from(&osprey, "s-harbour", &[first, since[0], since[1]]);
    (osprey, first)
}

/// What osprey's node refuses a carry of HARBOR's session with,
/// asked as `asks`, and the minute its wait ends at as a refusal
/// says one.
async fn refused_on_osprey(asks: Asks) -> (String, String) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, first) = osprey_at_its_count(dir.path()).await;
    let refused = osprey
        .came_back_its_most(asks, ("s-harbour", "HARBOR"))
        .expect_err("wanted a carry of a session at its count refused");
    (refused, lifts(first))
}

#[tokio::test]
async fn a_sessions_own_carry_is_refused_by_the_name_of_the_machine_it_ran_again_on() {
    let (refused, lifts) = refused_on_osprey(Asks::Own).await;
    assert_eq!(
        refused,
        format!(
            "HARBOR was closed and run again on osprey by 3 failed carries begun within the \
             hour, so an agent's carry of it waits until {lifts}: ask it again then. Nothing \
             you ask lifts that wait: where it must move sooner, tell your orchestrator, as \
             a finding"
        ),
        "wanted its own carry refused by osprey's name, and told what it asks lifts nothing"
    );
}

#[tokio::test]
async fn an_agents_order_is_refused_by_the_name_of_the_machine_its_session_ran_again_on() {
    let (refused, lifts) = refused_on_osprey(Asks::Order).await;
    assert_eq!(
        refused,
        format!(
            "HARBOR was closed and run again on osprey by 3 failed carries begun within the \
             hour, so an agent's order to carry it waits until {lifts}: order it again then. \
             Nothing an agent asks lifts that wait: where it must move sooner, {TELLS}"
        ),
        "wanted an agent's order refused by osprey's name"
    );
}

#[tokio::test]
async fn a_programs_carry_is_refused_by_the_name_of_the_machine_its_session_ran_again_on() {
    let (refused, lifts) = refused_on_osprey(Asks::Program).await;
    assert_eq!(
        refused,
        format!(
            "HARBOR was closed and run again on osprey by 3 failed carries begun within the \
             hour, so a program's carry of its seat waits until {lifts}: ask it again then. \
             Nothing a program asks lifts that wait: where the seat must move sooner, {TELLS}"
        ),
        "wanted a program's carry refused by osprey's name"
    );
}

#[tokio::test]
async fn an_agents_look_ahead_of_an_order_is_refused_by_the_name_of_the_machine_counted_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, first) = osprey_at_its_count(dir.path()).await;
    let said = answered(&osprey, Ok(looks(QUEST, &["s-harbour"], true))).await;
    assert_eq!(
        refused(&said),
        format!(
            "s-harbour was closed and run again on osprey by 3 failed carries begun within \
             the hour, so an agent's order to carry it waits until {}: order it again then. \
             Nothing an agent asks lifts that wait: where it must move sooner, {TELLS}",
            lifts(first)
        ),
        "wanted an agent's look refused by osprey's name: {said:?}"
    );
}
