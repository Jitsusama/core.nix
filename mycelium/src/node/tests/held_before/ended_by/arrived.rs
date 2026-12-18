//! A starter's end of a lane a carry brought here, asked by the
//! machine its starter stands on.
//!
//! A lane moves as its machine is emptied: its session is carried to
//! another machine and stands there in a hold the starter's machine
//! relayed no start of, so the end its starter asks found nothing
//! that machine's book kept and ended nothing. These hold the node a
//! lane lands on to ending it for the cell its own book keeps as the
//! starter the lane left with, asked over the link from the machine
//! it hears that cell stand on, and to the one refusal for any other
//! machine, cell or hold. Skiff is where the lane landed, tern where
//! it came from, and its starter stands on osprey.

use super::super::super::*;
use super::{asked_as_a_links_end, booked, end_asked, ended, gone};

/// The cell that sprouted the lane.
const STARTER: &str = "OAR001";

/// What skiff refuses the end of `held` asked from `from`, where it
/// takes that end for no starter.
fn no_start_of(held: &str, from: &str) -> Value {
    json!(format!(
        "skiff ends {held} for its starter only where it took it as a start relayed from \
         {from} or as an arrival that starter began, and its book says neither landed as it"
    ))
}

/// Keeps in skiff's book the arrival of a carried session, landed
/// here as the hold `held` and relayed from tern over a link its key
/// proved, its line saying `more`.
fn arrival_booked(skiff: &Shared<Memory>, held: &str, more: &Value) {
    let mut arrival = json!({"arrives": true, "relayed_from": "tern", "relay_proven": true});
    for (key, value) in more.as_object().into_iter().flatten() {
        arrival[key] = value.clone();
    }
    booked(skiff, held, &arrival);
}

/// Books the arrival [`arrival_booked`] keeps and holds its hold for
/// real, answering what lets that hold go.
fn arrived(skiff: &Shared<Memory>, dir: &Path, held: &str, more: &Value) -> LetGo {
    arrival_booked(skiff, held, more);
    let (holder, program) = holds_for_real(&dir.join("held"), held);
    LetGo(vec![holder, program])
}

/// Has skiff hear the session of the cell `address` on `machine`, as
/// the link from that machine tells one: present, or `parked`.
fn heard_on(skiff: &Shared<Memory>, address: &str, machine: &str, parked: bool) {
    let session = format!("s-{}", address.to_ascii_lowercase());
    let mut cell = json!({"session": session, "addresses": [address], "groups": [],
                          "at": jiff::Timestamp::now().to_string()});
    if parked {
        cell["state"] = json!("parked");
    }
    skiff.store.start_elsewhere(&session, machine, cell);
    skiff.read_sessions();
}

// A cell on one machine sprouted a lane on a second, and that lane's
// session was carried to a third: the end its starter asked went to
// the second machine, where nothing was held, and the third took a
// starter's end only of a start relayed from the asking machine,
// which a carry's arrival from another is not. So the lane ran on
// with nobody but the person able to end it. The landing node ends
// it now for the cell its own book keeps as the starter the lane
// left with, asked from the machine it hears that cell stand on, and
// answers any other machine and any other cell as it always did.
#[tokio::test]
async fn a_lane_a_carry_brought_is_ended_for_the_starter_it_left_with_from_where_that_cell_stands()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_as_a_links_end(dir.path());
    let lane = arrived(
        &skiff,
        dir.path(),
        "b1",
        &json!({"left_started_by": STARTER}),
    );
    heard_on(&skiff, STARTER, "osprey", false);
    heard_on(&skiff, "HERON1", "osprey", false);

    let kestrels = end_asked(&skiff, "b1", "kestrel", STARTER).await;
    assert_eq!(
        kestrels["Err"],
        no_start_of("b1", "kestrel"),
        "kestrel is no machine skiff hears the starter stand on"
    );
    let herons = end_asked(&skiff, "b1", "osprey", "HERON1").await;
    assert_eq!(
        herons["Err"],
        no_start_of("b1", "osprey"),
        "a cell that stands on osprey and that the arrival's line doesn't name"
    );
    let unbooked = end_asked(&skiff, "b2", "osprey", STARTER).await;
    assert_eq!(
        unbooked["Err"],
        no_start_of("b2", "osprey"),
        "a hold skiff's book keeps no arrival as"
    );
    assert!(!gone(&lane), "and the lane is held through each");

    let ospreys = end_asked(&skiff, "b1", "osprey", STARTER).await;
    assert!(
        ended(&ospreys, "b1"),
        "the starter's end, asked from where it stands, is answered of the hold: {ospreys}"
    );
    assert!(gone(&lane), "and the lane's hold is ended");
}

// What the landing node believes is its own book and its own hearing.
// An arrival whose line names no starter, as of a session the person
// started, is no cell's to end; one whose starter is heard parked, or
// on no machine, has nobody standing where the ask came from; and a
// hold two sessions claim is no one session's. Each is answered the
// one refusal and ends nothing, and the same end is taken once the
// starter stands on the asking machine.
#[tokio::test]
async fn an_arrival_is_ended_for_no_starter_its_line_or_the_sessions_heard_dont_bear_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_as_a_links_end(dir.path());
    let unstarted = json!({"left_with_no_starter": "s-lane"});
    let persons = arrived(&skiff, dir.path(), "p1", &unstarted);
    let lane = arrived(
        &skiff,
        dir.path(),
        "b1",
        &json!({"left_started_by": STARTER}),
    );
    let refused = no_start_of("b1", "osprey");

    let unheard = end_asked(&skiff, "b1", "osprey", STARTER).await;
    assert_eq!(unheard["Err"], refused, "its starter is heard nowhere");
    heard_on(&skiff, STARTER, "osprey", true);
    let parked = end_asked(&skiff, "b1", "osprey", STARTER).await;
    assert_eq!(parked["Err"], refused, "its starter is parked on osprey");
    heard_on(&skiff, STARTER, "kestrel", false);
    let elsewhere = end_asked(&skiff, "b1", "osprey", STARTER).await;
    assert_eq!(elsewhere["Err"], refused, "its starter stands on kestrel");

    heard_on(&skiff, STARTER, "osprey", false);
    let of_the_persons = end_asked(&skiff, "p1", "osprey", STARTER).await;
    assert_eq!(
        of_the_persons["Err"],
        no_start_of("p1", "osprey"),
        "an arrival whose session left with no starter"
    );
    for twin in ["s-twin-1", "s-twin-2"] {
        let mut claims = json!({"session": twin, "addresses": [twin.to_ascii_uppercase()],
                                "groups": [], "at": jiff::Timestamp::now().to_string()});
        claims["wake"] = json!(dir.path().join("held").join("b1.wake"));
        skiff.store.start_here(twin, claims, true);
    }
    skiff.read_sessions();
    let shared = end_asked(&skiff, "b1", "osprey", STARTER).await;
    assert_eq!(shared["Err"], refused, "a hold two sessions claim");
    assert!(!gone(&lane) && !gone(&persons), "and both holds stand");

    let alone = json!({"session": "s-twin-2", "addresses": ["S-TWIN-2"], "groups": [],
                       "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here("s-twin-2", alone, true);
    skiff.read_sessions();
    let ospreys = end_asked(&skiff, "b1", "osprey", STARTER).await;
    assert!(
        ended(&ospreys, "b1"),
        "one session claims it and its starter stands on osprey: {ospreys}"
    );
    assert!(gone(&lane), "so the lane's hold is ended");
    assert!(!gone(&persons), "and the person's arrival stands");
}
