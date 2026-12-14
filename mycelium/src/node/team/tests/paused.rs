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
        ..Default::default()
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

// A pause is its person's doing, or a cell's for them, and a resume
// ends it, where one stuck can't go on by itself. So a team counts the
// two apart, by either word a presence says a pause with.
#[test]
fn a_paused_session_is_counted_paused_by_either_word_of_its_presence() {
    for presence in [json!({"state": "paused"}), json!({"paused": true})] {
        let sessions = [
            of_harbour("held", State::Idle, presence.clone()),
            of_harbour("quiet", State::Idle, json!({})),
        ];
        let teams = worked_out(&sessions, &[], &[]);
        assert_eq!(
            teams["HARBOR"]["counts"],
            json!({"needs-you": 0, "stuck": 0, "paused": 1, "moving": 0, "quiet": 1}),
            "the paused one is counted paused, and none stuck: {presence}"
        );
        assert_eq!(
            teams["HARBOR"]["worst"],
            json!("paused"),
            "and paused is the worst of the two: {presence}"
        );
    }
}

#[test]
fn a_session_paused_and_parked_by_a_hold_is_counted_paused() {
    let sessions = [of_harbour("held", State::Idle, json!({"state": "paused"}))];
    let teams = worked_out(&sessions, &[], &["held"]);
    assert_eq!(
        teams["HARBOR"]["counts"].get("paused"),
        Some(&json!(1)),
        "a resume is what it waits on, so it is counted paused before stuck"
    );
}

// A team's resume reaches the sessions it counts. One that parked
// while paused is still paused once woken, so it stays a member, or
// a resume of its team would leave it behind unsaid.
#[test]
fn a_paused_session_that_parked_on_another_machine_stays_a_member_counted_paused() {
    let sessions = [
        of_harbour(
            "naps",
            State::Ended,
            json!({"state": "parked", "paused": true}),
        ),
        of_harbour("quiet", State::Idle, json!({})),
    ];
    let teams = worked_out(&sessions, &[], &[]);
    assert_eq!(
        teams["HARBOR"]["members"],
        json!(["naps", "quiet"]),
        "one that parked paused is a member still, by its presence's word"
    );
    assert_eq!(
        teams["HARBOR"]["counts"].get("paused"),
        Some(&json!(1)),
        "and is counted paused"
    );
}

// Of a session on its own machine the node knows more than a presence
// says: whether a hold still stands to wake it. One with none left has
// ended, whatever its presence still says.
#[test]
fn a_paused_session_that_parked_on_this_machine_is_a_member_while_a_hold_can_wake_it() {
    let mut naps = of_harbour(
        "naps",
        State::Ended,
        json!({"state": "parked", "paused": true}),
    );
    "kestrel".clone_into(&mut naps.machine);
    let sessions = [naps, of_harbour("quiet", State::Idle, json!({}))];
    assert_eq!(
        worked_out(&sessions, &[], &[])["HARBOR"]["members"],
        json!(["quiet"]),
        "with no hold of it parked here, it is over and no member"
    );
    assert_eq!(
        worked_out(&sessions, &[], &["naps"])["HARBOR"]["members"],
        json!(["naps", "quiet"]),
        "with its hold parked here, it is a member"
    );
}
