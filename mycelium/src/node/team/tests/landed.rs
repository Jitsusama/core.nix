//! What a team says it landed: the newest change one of its sessions
//! merged, and never a review one approved or a post one made.

use serde_json::{Value, json};

use super::{session, worked_out};
use crate::record::{Session, State};

/// A session `id` of Harbour's that says it landed `landings`.
fn says(id: &str, landings: &Value) -> Session {
    let mut one = session(id, State::Idle, (Some("HARBOR"), None), &[]);
    one.landings = serde_json::from_value(landings.clone()).expect("landings read");
    one
}

/// A landing said at `hour` on the day, with `part` beside what every
/// landing says.
fn at(hour: u8, part: &Value) -> Value {
    let mut landing = json!({"at": format!("2026-12-14T{hour:02}:00:00Z"),
        "ref": "harbour/tide#12", "what": "Mended the ebb's hour"});
    for (key, value) in part.as_object().expect("a part is a map") {
        landing[key] = value.clone();
    }
    landing
}

/// The part of a landing that makes it an approving review.
fn approval() -> Value {
    json!({"approval": {"change": "https://forge.test/harbour/tide/pull/12"}})
}

/// The part of a landing that makes it a post in its person's name.
fn posted() -> Value {
    json!({"posted": {"kind": "remark", "change": "harbour/tide#12", "on": "list",
        "posts": 1}})
}

/// What Harbour says it landed, of `sessions`.
fn landed(sessions: &[Session]) -> Value {
    worked_out(sessions, &[], &[])["HARBOR"]["landed"].clone()
}

/// The change `one` merged at seven, as a team says it.
fn merged_at_seven() -> Value {
    json!({"what": "Mended the ebb's hour", "ref": "harbour/tide#12",
        "at": "2026-12-14T07:00:00Z", "session": "one"})
}

// A session says a review it approved as a landing so its person can
// read it and take it back; the team merged nothing by it.
#[test]
fn a_review_a_session_approved_is_not_what_its_team_landed() {
    let sessions = [
        says("one", &json!([at(7, &json!({}))])),
        says("two", &json!([at(9, &approval())])),
    ];
    assert_eq!(
        landed(&sessions),
        merged_at_seven(),
        "the change merged at seven, though a review was approved at nine"
    );
}

#[test]
fn a_post_a_session_made_is_not_what_its_team_landed() {
    let sessions = [
        says("one", &json!([at(7, &json!({}))])),
        says("two", &json!([at(9, &posted())])),
    ];
    assert_eq!(
        landed(&sessions),
        merged_at_seven(),
        "the change merged at seven, though a remark was posted at nine"
    );
}

#[test]
fn a_team_whose_sessions_only_approved_or_posted_landed_nothing() {
    let sessions = [
        says("one", &json!([at(7, &approval())])),
        says("two", &json!([at(9, &posted())])),
    ];
    assert_eq!(
        landed(&sessions),
        Value::Null,
        "neither merged a change, so the team says none landed"
    );
}
