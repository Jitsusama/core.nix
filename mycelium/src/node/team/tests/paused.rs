//! How a team counts a session its person, or a cell for them, paused:
//! one still up, and one that parked since.

use serde_json::{Value, json};

use super::{session, worked_out};
use crate::record::{Session, State, Want};

/// A session `id` of Harbour's standing as `state`, its presence
/// saying `presence`.
fn of_harbour(id: &str, state: State, presence: Value) -> Session {
    let mut one = session(id, state, (Some("HARBOR"), None), &[]);
    one.presence = presence.into();
    one
}

// One that parked gave its memory back and waits to be woken, which
// no team counts.
#[test]
fn a_session_that_parked_and_is_not_paused_is_in_no_team() {
    let sessions = [
        of_harbour("naps", State::Ended, json!({"state": "parked"})),
        of_harbour("quiet", State::Idle, json!({})),
    ];
    let teams = worked_out(&sessions, &[], &[]);
    assert_eq!(
        teams["HARBOR"]["members"],
        json!(["quiet"]),
        "only the one that runs is a member"
    );
}

#[test]
fn a_paused_session_that_asks_its_person_is_counted_needing_them() {
    let mut asks = of_harbour("asks", State::Idle, json!({"state": "paused"}));
    asks.wants = Some(Want {
        kind: "question".to_owned(),
        since: "2026-11-12T21:50:00Z".to_owned(),
        said: "Which tide?".to_owned(),
        asked: None,
    });
    let teams = worked_out(&[asks], &[], &[]);
    assert_eq!(
        teams["HARBOR"]["counts"]["needs-you"],
        json!(1),
        "what its person is asked is counted before its pause"
    );
}

// A presence stays a day once its session ended, and says it ended.
// Whatever it says of a pause besides, that session is over.
#[test]
fn a_paused_session_that_ended_is_in_no_team() {
    let over = json!({"state": "ended", "paused": true, "ended": "2026-11-12T21:50:00Z"});
    let sessions = [
        of_harbour("over", State::Ended, over),
        of_harbour("quiet", State::Idle, json!({})),
    ];
    let teams = worked_out(&sessions, &[], &[]);
    assert_eq!(
        teams["HARBOR"]["members"],
        json!(["quiet"]),
        "one that ended is no member, paused or not"
    );
}

#[test]
fn a_teams_worst_is_one_parked_by_a_hold_though_another_is_paused() {
    let sessions = [
        of_harbour("held", State::Idle, json!({"state": "paused"})),
        of_harbour("stuck", State::Busy, json!({})),
    ];
    let teams = worked_out(&sessions, &[], &["stuck"]);
    assert_eq!(
        teams["HARBOR"]["worst"],
        json!("stuck"),
        "one that can't go on by itself is worse than one its person paused"
    );
}
