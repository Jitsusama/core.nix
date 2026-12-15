//! The wait's refusal names the machine its session ran again on.
//!
//! Whoever is refused a carry of a session at its count may read
//! the refusal on another machine than the one that counted, so it
//! says that machine by its name. Each case asks osprey's node of
//! HARBOR's session, three failed carries of which brought it back
//! within the hour, and holds the refusal whole.

use super::asked::{ago, came_back_from, lifts, skiff_orchestrated};
use crate::acts::TELLS;
use crate::node::carried::paced::Asks;

/// What osprey's node refuses a carry of HARBOR's session with,
/// asked as `asks`, and the minute its wait ends at as a refusal
/// says one.
async fn refused_on_osprey(asks: Asks) -> (String, String) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut osprey, _) = skiff_orchestrated(dir.path()).await;
    osprey.machine = "osprey".to_owned();
    let first = ago(jiff::Timestamp::now(), 50);
    let since = [10, 20].map(|minutes| first + jiff::SignedDuration::from_mins(minutes));
    came_back_from(&osprey, "s-harbour", &[first, since[0], since[1]]);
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
