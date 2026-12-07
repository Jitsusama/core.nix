//! The cases of a room that reads not ready with sessions under the
//! lead on it: who is held as sitting there, and who is told, then
//! and of those that don't come back once it reads ready again.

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

/// The scene with the sessions named no cells of the node's: ended,
/// or lost with their room.
fn lacking(gone: &[&str]) -> Scene {
    let mut scene = Scene::new();
    scene
        .cells
        .retain(|cell| !gone.contains(&cell.name.as_str()));
    scene.leads = led(&scene.cells, &scene.who.lead);
    scene
}

// A room that starts again reads ready with fewer sessions on it. One
// that sat there and is a session nowhere at the room's second ready
// read after is said once to the session that led it; one that came
// back by then isn't, and the room's first ready read says nothing,
// most coming back within minutes. Those held are kept in the state's
// file between reads, and let go once said.
#[test]
fn a_session_that_doesnt_come_back_with_its_room_is_said_at_its_second_ready_read() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let gone = balance(&[("room-000001", false), ("room-000002", true)]);
    let mut sat = BTreeMap::new();
    let whole = away::lines(&Scene::new().look(NOW), &ready, &mut sat, false);
    let down = away::lines(
        &without("room-000001").look(NOW + 600),
        &gone,
        &mut sat,
        false,
    );
    let one_back = lacking(&["WORK02", "WORK03", "WORK04"]);
    let first = away::lines(&one_back.look(NOW + 1200), &ready, &mut sat, false);
    assert!(
        whole.is_empty() && down.is_empty() && first.is_empty(),
        "a room ready, not ready at one read, or ready again at its first read was said: \
         {whole:?}, {down:?}, {first:?}"
    );
    let kept = serde_json::to_string(&sat).expect("what is held is JSON");
    assert!(
        kept.contains(r#""lost":{"WORK02":"HUBAAA","WORK03":"HUBAAA","WORK04":"LEAD01"}"#),
        "those that didn't come back with the room weren't held with who led each: {kept}"
    );
    let mut sat: BTreeMap<String, away::Sat> = serde_json::from_str(&kept).expect("it reads back");
    let two_back = lacking(&["WORK02", "WORK03"]);
    let second = away::lines(&two_back.look(NOW + 1800), &ready, &mut sat, false);
    assert_eq!(
        told(&second),
        ["HUBAAA"],
        "one that came back was counted, or two lost cost the lead of them all a line"
    );
    let hub = &second[0].text;
    assert!(
        hub.contains(
            "room-000001 (…000001) reads ready again after one read not ready. 2 of the \
             sessions you lead that sat there are no longer sessions anywhere (WORK02, \
             WORK03). The node doesn't tell one that ended from one lost when its room \
             stopped."
        ) && hub.ends_with("start again whichever you still need. Said once."),
        "{hub}"
    );
    let third = away::lines(&two_back.look(NOW + 2400), &ready, &mut sat, false);
    let kept = serde_json::to_string(&sat).expect("what is held is JSON");
    assert!(
        third.is_empty() && !kept.contains("WORK02"),
        "those lost were said again, or held on once said: {third:?}, {kept}"
    );
}

// A room that started again inside one gap between reads never reads
// not ready. Three or more that sat there, and half of them or more,
// gone between two reads are held as lost all the same, and said at
// the next read where they are still sessions nowhere, to the lead of
// them all too at three. One gone from a room is one that ended, and
// a `show` speaks at the first read.
#[test]
fn sessions_gone_together_from_a_room_never_read_not_ready_are_said_as_lost() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let thinned = lacking(&["WORK02", "WORK03", "WORK04", "QUEST1"]);
    let mut sat = BTreeMap::new();
    let whole = away::lines(&Scene::new().look(NOW), &ready, &mut sat, false);
    let mut shown_from = sat.clone();
    let first = away::lines(&thinned.look(NOW + 600), &ready, &mut sat, false);
    assert!(
        whole.is_empty() && first.is_empty(),
        "a room ready was said, or those gone were said at the first read: {whole:?}, \
         {first:?}"
    );
    let second = away::lines(&thinned.look(NOW + 1200), &ready, &mut sat, false);
    assert_eq!(
        told(&second),
        ["HUBAAA", "LEAD01"],
        "three gone together weren't said to who led two and to the lead of them all, \
         once each"
    );
    let hub = &second[0].text;
    assert!(
        hub.contains(
            "room-000001 (…000001) reads ready, and sessions that sat on it went together \
             between two reads. 2 of the sessions you lead that sat there are no longer \
             sessions anywhere (WORK02, WORK03)."
        ),
        "{hub}"
    );
    let lead = &second[1].text;
    assert!(
        lead.contains(
            "3 sessions under you that sat there are no longer sessions anywhere (by lead: \
             HUBAAA 2, LEAD01 1; led by you: WORK04). The node doesn't tell one that ended"
        ),
        "{lead}"
    );
    assert!(
        second.iter().all(|line| !line.text.contains("room-000002")),
        "one session gone from a room was said as lost with it: {second:?}"
    );
    let shown = away::lines(&thinned.look(NOW + 600), &ready, &mut shown_from, true);
    assert_eq!(
        told(&shown),
        ["HUBAAA", "LEAD01"],
        "a show didn't speak of those gone at the first read"
    );
}

// A room read ready from facts too old may be back or frozen: what is
// held of it stands. A spell goes on counting at the next read not
// ready, and one said isn't said again after such a read.
#[test]
fn a_ready_read_from_facts_too_old_neither_ends_a_spell_nor_counts_in_it() {
    let whole = Scene::new();
    let frozen = without("room-000001");
    let ready = balance(&[("room-000001", true)]);
    let gone = balance(&[("room-000001", false)]);
    let old = json!({"machines": [{"machine": "room-000001", "ready": true, "age": 601}]});
    let stale = rooms::machines(&old.to_string()).expect("the balance reads");
    let turns = [
        (&whole, &ready),
        (&frozen, &gone),
        (&frozen, &stale),
        (&frozen, &gone),
        (&frozen, &stale),
        (&frozen, &gone),
    ];
    let mut sat = BTreeMap::new();
    let said: Vec<usize> = turns
        .iter()
        .zip(0..)
        .map(|((scene, facts), read)| {
            away::lines(&scene.look(NOW + 600 * read), facts, &mut sat, false).len()
        })
        .collect();
    assert_eq!(
        said,
        [0, 0, 0, 3, 0, 0],
        "a ready read from facts too old ended a spell, counted in it, or let one said be \
         said again"
    );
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
             LEAD01 1; led by you: WORK04)"
        ),
        "the lead of them all wasn't told which it leads itself: {lead}"
    );
    let third = away::lines(&frozen.look(NOW + 1800), &gone, &mut sat, false);
    assert_eq!(third, Vec::new(), "a spell already said was said again");
    let back = away::lines(&whole.look(NOW + 2400), &ready, &mut sat, false);
    let anew: Vec<usize> = [3000, 3600]
        .map(|later| away::lines(&frozen.look(NOW + later), &gone, &mut sat, false).len())
        .to_vec();
    assert_eq!(
        told(&back),
        ["HUBAAA", "LEAD01"],
        "a room whose spell was said wasn't said as ready again to the leads told of it"
    );
    assert!(
        back[0].text.contains(
            "room-000001 (…000001) reads ready again after 3 reads not ready, so work may \
             be seated there again. 3 of the sessions you lead sat there (WORK01, WORK02, \
             WORK03); any still a session nowhere at the next read is named to you then."
        ),
        "{}",
        back[0].text
    );
    assert_eq!(
        anew,
        [0, 3],
        "a room's next spell wasn't said anew at its second read"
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
         "stopped": "TERMINATED \"by\" `its` \u{201c}owner\u{201d}\n"},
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
        lead.contains("last read ready 10 min ago; its way in says it is stopped (\"TERMINATED 'by' 'its' 'owner'\").")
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
