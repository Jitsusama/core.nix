//! The cases of a room that reads not ready with sessions under the
//! lead on it: who is held as sitting there, and who is told.

use serde_json::{Value, json};

use super::*;
use crate::fan_out::rooms::{Machine, away};

/// The balance as the node says it: each room named, ready or not,
/// and the machine that is no room.
fn balance(rooms: &[(&str, bool)]) -> Vec<Machine> {
    let mut machines: Vec<Value> = rooms
        .iter()
        .map(|(name, ready)| json!({"machine": name, "ready": ready, "age": 5}))
        .collect();
    machines.push(json!({"machine": "main", "ready": false, "age": 5}));
    rooms::machines(&json!({"machines": machines}).to_string()).expect("the balance reads")
}

/// The scene as the node says it once `room` is out of reach: its
/// sessions are no cells, and who leads whom is read from the rest.
fn without(room: &str) -> Scene {
    let mut scene = Scene::new();
    scene
        .cells
        .retain(|cell| cell.machine.as_deref() != Some(room));
    scene.leads = led(&scene.cells, &scene.who.lead);
    scene
}

// A room not ready at one read says nothing; at the second running it
// is said once to each session leading one that sat there when it last
// read ready, to the rooms' owner, and to the lead where three or more
// sat there. The count is kept in the state's file between reads. A
// room ready again and then not ready is a spell anew.
#[test]
fn a_room_not_ready_two_reads_running_is_said_once_to_who_leads_those_that_sat_there() {
    let whole = Scene::new();
    let frozen = without("room-000001");
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let gone = balance(&[("room-000001", false), ("room-000002", true)]);
    let mut sat = BTreeMap::new();
    let before = away::lines(&whole.look(NOW), &ready, &mut sat, false);
    let first = away::lines(&frozen.look(NOW + 600), &gone, &mut sat, false);
    assert!(
        before.is_empty() && first.is_empty(),
        "a room ready, or not ready at one read, was said: {before:?}, {first:?}"
    );
    let kept = serde_json::to_string(&sat).expect("what is held is JSON");
    let mut sat: BTreeMap<String, away::Sat> = serde_json::from_str(&kept).expect("it reads back");
    let second = away::lines(&frozen.look(NOW + 1200), &gone, &mut sat, false);
    assert_eq!(
        told(&second),
        ["HUBAAA", "ROOMS1", "LEAD01"],
        "four that sat on one room cost the lead too, who isn't told twice as one's lead"
    );
    let hub = &second[0].text;
    assert!(
        hub.contains(
            "room-000001 (…000001) has read not ready for 2 reads running, and last read \
             ready 20 min ago. The node tells a room frozen, stopped or cut off alike"
        ) && hub.contains(
            "3 of the sessions you lead sat there when it last read ready (WORK01, WORK02, \
             WORK03). A session that ended since isn't told from one cut off."
        ) && hub.contains("seat nothing more on …000001"),
        "{hub}"
    );
    let owner = &second[1].text;
    assert!(
        owner.contains(
            "room=room-000001 reads=not-ready running=2 minutes=20 stopped=no \
             sat-under-LEAD01=4 by-lead=HUBAAA:3+LEAD01:1."
        ),
        "{owner}"
    );
    let lead = &second[2].text;
    assert!(
        lead.contains(
            "4 sessions under you sat there when it last read ready (by lead: HUBAAA 3, \
             LEAD01 1)"
        ),
        "{lead}"
    );
    let third = away::lines(&frozen.look(NOW + 1800), &gone, &mut sat, false);
    assert_eq!(third, Vec::new(), "a spell already said was said again");
    let back = away::lines(&whole.look(NOW + 2400), &ready, &mut sat, false);
    let anew: Vec<usize> = [3000, 3600]
        .map(|later| away::lines(&frozen.look(NOW + later), &gone, &mut sat, false).len())
        .to_vec();
    assert!(
        back.is_empty() && anew == [0, 3],
        "a room ready again was said, or its next spell wasn't said anew at its second \
         read: {back:?}, {anew:?}"
    );
}

// Who is held as sitting on a room: a session under the lead that
// wasn't parked there. One the node now says as a cell elsewhere was
// moved off and isn't counted, and one whose lead is no cell now is
// the lead of them all's. A room never read ready says nothing, a
// `show` speaks at the first read, and what a room's way in said of
// its being stopped is quoted as another's.
#[test]
fn only_a_session_that_sat_there_unparked_and_isnt_elsewhere_now_is_counted() {
    let mut whole = Scene::new();
    for cell in &mut whole.cells {
        if cell.name == "START1" {
            cell.standing = "dormant".to_owned();
        }
    }
    let mut frozen = without("room-000002");
    frozen.cells.retain(|cell| cell.name != "HUBAAA");
    frozen.cells.push(session(
        "QUEST2",
        "quiet",
        "room-000005",
        &["quest.lead01.hubzzz.quest2"],
    ));
    frozen.leads = led(&frozen.cells, &frozen.who.lead);
    let ready = balance(&[("room-000002", true)]);
    let stopped = json!({"machines": [
        {"machine": "room-000002", "ready": false, "age": 900,
         "stopped": "TERMINATED \"by\" its owner\n"},
        {"machine": "room-000007", "ready": false, "age": 900},
    ]});
    let gone = rooms::machines(&stopped.to_string()).expect("the balance reads");
    let mut sat = BTreeMap::new();
    let before = away::lines(&whole.look(NOW), &ready, &mut sat, false);
    assert_eq!(before, Vec::new(), "a room ready was said");
    let shown = away::lines(&frozen.look(NOW + 600), &gone, &mut sat, true);
    assert_eq!(
        told(&shown),
        ["LEAD01", "ROOMS1"],
        "a show didn't speak at the first read, or a room never read ready was said, or \
         one session cost the lead a line of its own beside its hub's"
    );
    let lead = &shown[0].text;
    assert!(
        lead.contains("last read ready 10 min ago; its way in says it is stopped (\"TERMINATED 'by' its owner\").")
            && lead.contains("1 of the sessions you lead sat there when it last read ready (QUEST1)."),
        "a parked session or one moved off was counted, or the one left wasn't its lead's \
         where its own lead is no cell: {lead}"
    );
    assert!(
        shown[1]
            .text
            .contains("stopped=yes sat-under-LEAD01=1 by-lead=LEAD01:1."),
        "{}",
        shown[1].text
    );
}
