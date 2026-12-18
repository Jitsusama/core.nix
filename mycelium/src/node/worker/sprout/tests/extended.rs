//! A lane a worker's session sprouts onto a hypha, held to one
//! session a hypha: one that names a hypha a session this node
//! holds extends, its asker's own among them, is refused before its
//! asker's hold is read and anything starts, here or on a machine
//! beside, and told to sprout naming none; one that names a hypha no
//! session here extends, or none, is begun as it was.

use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::*;

/// A hypha no session skiff's node holds works.
const ANOTHER: &str = "QEST-20261116-42P0R4";

/// A sprout of a lane on tern, beside skiff, that says `more`.
fn on_tern(more: &Value) -> Value {
    let mut asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
    let said = asked.as_object_mut().expect("an ask");
    said.extend(more.as_object().expect("its other words").clone());
    asked
}

// A hypha no session this node holds extends takes a session: one
// its asker doesn't work, and one whose session here ended, which
// is a handover. A lane that names none is new work.
#[tokio::test]
async fn pin_that_a_lane_naming_a_hypha_no_session_here_extends_or_none_is_begun() {
    let ended = "QEST-20261117-EBBED1";
    for (what, more) in [
        ("a hypha no session here works", json!({"quest": ANOTHER})),
        ("a hypha whose session here ended", json!({"quest": ended})),
        ("no hypha named", json!({})),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _given, _book) = skiff_beside_machines(dir.path());
        let mut gone = presence("0e0e", "EBB001");
        gone["quest"] = json!(ended);
        gone["ended"] = json!("2026-11-24T07:30:00Z");
        skiff.store.start_here("0e0e", gone, false);
        skiff.read_sessions();
        let tern = skiff.asks.starting_as("tern", "7e7e7e7e");

        let sprouted = sprouts(&skiff, on_tern(&more)).await;

        let sprouted = sprouted.unwrap_or_else(|why| panic!("{what}: it sprouts: {why}"));
        assert_eq!(sprouted.machine, "tern", "{what}: where it was asked");
        assert_eq!(
            tern.lock().expect("what tern was asked").len(),
            1,
            "{what}: tern is asked its start"
        );
    }
}

// An asker that heard no answer asks again under the name it gave
// its lane, and by then the session that lane began is the one
// that extends the hypha. The ask again is answered that lane and
// is no second session to refuse.
#[tokio::test]
async fn pin_that_a_lane_asked_again_under_its_name_is_answered_the_lane_its_first_ask_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _) = a_machine(dir.path(), "skiff");
    let asked = || json!({"words": ["hello"], "quest": ANOTHER, "once": "01J-mine"});
    let first = sprouts(&skiff, asked()).await.expect("it sprouts here");
    // The session the lane began says the hypha it works.
    let mut lane = presence("0b0b", "LANE01");
    lane["quest"] = json!(ANOTHER);
    skiff.store.start_here("0b0b", lane, true);
    skiff.read_sessions();

    let again = sprouts(&skiff, asked()).await;

    let again = again.expect("asked again, it is answered its lane");
    assert_eq!(
        (&again.machine, &again.held),
        (&first.machine, &first.held),
        "the same lane both times"
    );
}
