//! The cases of a room that reads not ready with sessions under the
//! lead on it: who is held as sitting there, and who is told, then
//! and of those that don't come back once it reads ready again.

use serde_json::{Value, json};

use super::*;
use crate::fan_out::owed::to_keep;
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

/// What is said at each of `turns`, the scene and the balance at each,
/// read ten minutes apart from [`NOW`] with `sat` held between them.
fn each_said(
    sat: &mut BTreeMap<String, away::Sat>,
    turns: &[(&Scene, &Vec<Machine>)],
) -> Vec<Vec<Line>> {
    turns
        .iter()
        .zip(0..)
        .map(|((scene, facts), read)| away::lines(&scene.look(NOW + 600 * read), facts, sat, false))
        .collect()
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

// Sessions gone from a room that never read not ready are sessions
// that ended, however many went together: a lead ends its workers
// three at a time. They are held one read as having left and said to
// nobody, at the next read or at a `show`.
#[test]
fn sessions_gone_together_from_a_room_that_stayed_ready_are_said_to_nobody() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let thinned = lacking(&["WORK02", "WORK03", "WORK04", "QUEST1"]);
    let mut sat = BTreeMap::new();
    let whole = away::lines(&Scene::new().look(NOW), &ready, &mut sat, false);
    let mut shown_from = sat.clone();
    let first = away::lines(&thinned.look(NOW + 600), &ready, &mut sat, false);
    let held = serde_json::to_string(&sat).expect("what is held is JSON");
    let second = away::lines(&thinned.look(NOW + 1200), &ready, &mut sat, false);
    let shown = away::lines(&thinned.look(NOW + 600), &ready, &mut shown_from, true);
    assert!(
        whole.is_empty() && first.is_empty() && second.is_empty() && shown.is_empty(),
        "sessions that ended on a room ready throughout were said as lost: {first:?}, \
         {second:?}, {shown:?}"
    );
    let kept = serde_json::to_string(&sat).expect("what is held is JSON");
    assert!(
        held.contains(r#""left":{"WORK02":"HUBAAA","WORK03":"HUBAAA","WORK04":"LEAD01"}"#)
            && !kept.contains("WORK02"),
        "those gone weren't held one read as having left, or were held on: {held}, {kept}"
    );
}

// A room that goes on stopping reads not ready again before its next
// ready read. One lost at its first spell is said at that ready read
// all the same, and one lost at the second waits for the read after.
#[test]
fn a_room_that_stops_again_still_has_its_lost_said_at_its_next_ready_read() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let gone = balance(&[("room-000001", false), ("room-000002", true)]);
    let (whole, frozen) = (Scene::new(), without("room-000001"));
    let (one_lost, two_lost) = (lacking(&["WORK02"]), lacking(&["WORK02", "WORK03"]));
    let turns = [
        (&whole, &ready),
        (&frozen, &gone),
        (&one_lost, &ready),
        (&frozen, &gone),
        (&two_lost, &ready),
        (&two_lost, &ready),
    ];
    let said = each_said(&mut BTreeMap::new(), &turns);
    let counts: Vec<usize> = said.iter().map(Vec::len).collect();
    assert_eq!(
        counts,
        [0, 0, 0, 0, 1, 1],
        "one lost wasn't said at the room's next ready read, a spell between or not"
    );
    let lost = "reads ready again after one read not ready. 1 of the sessions you lead that \
                sat there are no longer sessions anywhere";
    assert!(
        said[4][0].to == "HUBAAA" && said[4][0].text.contains(&format!("{lost} (WORK02).")),
        "the one lost at the first spell wasn't said alone to its lead: {:?}",
        said[4]
    );
    assert!(
        said[5][0].to == "HUBAAA" && said[5][0].text.contains(&format!("{lost} (WORK03).")),
        "the one lost at the second spell wasn't said at the read after: {:?}",
        said[5]
    );
}

// A room the balance leaves out for a read is held as it was, and
// counts as one that read not ready: one that sat there and is a
// session nowhere once the room is back is held as lost, and said at
// the next ready read. Left out three reads running, what was held of
// the room is let go.
#[test]
fn a_room_the_balance_leaves_out_is_held_two_reads_and_let_go_at_the_third() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let left_out = balance(&[("room-000002", true)]);
    let (frozen, back) = (without("room-000001"), lacking(&["WORK02"]));
    let mut sat = BTreeMap::new();
    let whole = away::lines(&Scene::new().look(NOW), &ready, &mut sat, false);
    let out = away::lines(&frozen.look(NOW + 600), &left_out, &mut sat, false);
    let first = away::lines(&back.look(NOW + 1200), &ready, &mut sat, false);
    assert!(
        whole.is_empty() && out.is_empty() && first.is_empty(),
        "a room left out a read, or back at its first read, was said: {whole:?}, {out:?}, \
         {first:?}"
    );
    let second = away::lines(&back.look(NOW + 1800), &ready, &mut sat, false);
    assert_eq!(
        told(&second),
        ["HUBAAA"],
        "one gone with a room the balance left out wasn't said to its lead"
    );
    assert!(
        second[0].text.contains(
            "room-000001 (…000001) is in the node's balance again after being left out of \
             it. 1 of the sessions you lead that sat there are no longer sessions anywhere \
             (WORK02)."
        ),
        "{}",
        second[0].text
    );
    let held: Vec<(usize, bool)> = (0..3)
        .map(|read| {
            let later = frozen.look(NOW + 2400 + 600 * read);
            let said = away::lines(&later, &left_out, &mut sat, false);
            (said.len(), sat.contains_key("room-000001"))
        })
        .collect();
    assert_eq!(
        held,
        [(0, true), (0, true), (0, false)],
        "a room left out was said, or wasn't held two reads and let go at the third"
    );
}

// A room said as ready again is said so to those its spell was said
// to that are sessions still, each of those named to it then: a lead
// that ended since is told nothing, and what it led is said to the
// lead of them all under its name, not as another's.
#[test]
fn a_room_ready_again_is_said_only_to_those_its_spell_was_said_to_that_still_run() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let gone = balance(&[("room-000001", false), ("room-000002", true)]);
    let frozen = without("room-000001");
    let mut sat = BTreeMap::new();
    let whole = away::lines(&Scene::new().look(NOW), &ready, &mut sat, false);
    let first = away::lines(&frozen.look(NOW + 600), &gone, &mut sat, false);
    let spell = away::lines(&frozen.look(NOW + 1200), &gone, &mut sat, false);
    assert!(
        whole.is_empty() && first.is_empty() && told(&spell) == ["HUBAAA", "ROOMS1", "LEAD01"],
        "the spell wasn't said at its second read to who leads those that sat there: \
         {spell:?}"
    );
    let kept = serde_json::to_string(&sat).expect("what is held is JSON");
    assert!(
        kept.contains(r#""told":{"HUBAAA":["WORK01","WORK02","WORK03"],"LEAD01":["WORK04"]}"#),
        "who the spell was said to wasn't kept with those named to each: {kept}"
    );
    let hub_ended = lacking(&["HUBAAA"]);
    let back = away::lines(&hub_ended.look(NOW + 1800), &ready, &mut sat, false);
    assert_eq!(
        told(&back),
        ["LEAD01"],
        "a lead that ended was told, or the room wasn't said as ready again"
    );
    assert!(
        back[0].text.contains(
            "4 sessions under you sat there (by lead: HUBAAA 3, LEAD01 1; led by you: WORK04);"
        ),
        "what the ended lead led was said as another's, or left out of the count: {}",
        back[0].text
    );
}

// The lead of them all, told of a spell by its own line alone where
// it leads none that sat there, was told to seat nothing more there
// too: it hears the room is ready again though the one lead told
// beside it ended since.
#[test]
fn the_lead_told_of_a_spell_hears_it_ready_again_though_the_one_lead_ended() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let gone = balance(&[("room-000001", false), ("room-000002", true)]);
    let (led_by_one, frozen) = (lacking(&["WORK04"]), without("room-000001"));
    let turns = [(&led_by_one, &ready), (&frozen, &gone), (&frozen, &gone)];
    let mut sat = BTreeMap::new();
    let spell = each_said(&mut sat, &turns);
    assert!(
        spell[0].is_empty() && spell[1].is_empty(),
        "a room ready, or not ready at one read, was said: {spell:?}"
    );
    assert_eq!(
        told(&spell[2]),
        ["HUBAAA", "ROOMS1", "LEAD01"],
        "three led by one session didn't cost the lead of them all a line"
    );
    let hub_ended = lacking(&["HUBAAA", "WORK04"]);
    let back = away::lines(&hub_ended.look(NOW + 1800), &ready, &mut sat, false);
    assert_eq!(
        told(&back),
        ["LEAD01"],
        "the lead told of the spell didn't hear the room ready again once the one lead ended"
    );
    assert!(
        back[0].text.contains(
            "reads ready again after 2 reads not ready, so work may be seated there again. 3 \
             sessions under you sat there (by lead: HUBAAA 3);"
        ),
        "{}",
        back[0].text
    );
}

// A room the balance left out, then read ready from facts too old,
// still counts as having been out: one gone with it is held as lost
// at the room's next ready read from facts new enough, and said at
// the one after.
#[test]
fn a_ready_read_from_facts_too_old_keeps_a_room_left_out_as_having_been_out() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let left_out = balance(&[("room-000002", true)]);
    let old = json!({"machines": [
        {"machine": "room-000001", "ready": true, "age": 601},
        {"machine": "room-000002", "ready": true, "age": 5},
    ]});
    let stale = rooms::machines(&old.to_string()).expect("the balance reads");
    let (whole, frozen, back) = (Scene::new(), without("room-000001"), lacking(&["WORK02"]));
    let turns = [
        (&whole, &ready),
        (&frozen, &left_out),
        (&frozen, &stale),
        (&back, &ready),
        (&back, &ready),
    ];
    let said = each_said(&mut BTreeMap::new(), &turns);
    let counts: Vec<usize> = said.iter().map(Vec::len).collect();
    assert_eq!(
        counts,
        [0, 0, 0, 0, 1],
        "one gone with a room left out wasn't said after a read from facts too old: {said:?}"
    );
    assert!(
        said[4][0].to == "HUBAAA"
            && said[4][0].text.contains(
                "is in the node's balance again after being left out of it. 1 of the sessions \
                 you lead that sat there are no longer sessions anywhere (WORK02)."
            ),
        "{:?}",
        said[4]
    );
}

// A balance that names no room at all, while rooms are held, failed
// to read them: nothing is counted as out, so sessions a lead ended
// meanwhile are held as having left, and said to nobody.
#[test]
fn a_balance_that_names_no_room_counts_no_room_as_having_been_out() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let no_room = balance(&[]);
    let (whole, ended) = (Scene::new(), lacking(&["WORK02", "WORK03"]));
    let turns = [
        (&whole, &ready),
        (&ended, &no_room),
        (&ended, &ready),
        (&ended, &ready),
    ];
    let said = each_said(&mut BTreeMap::new(), &turns);
    assert!(
        said.iter().all(Vec::is_empty),
        "sessions ended over a balance that named no room were said as lost: {said:?}"
    );
}

// A balance that names no room while rooms are held would hold them
// as they were for ever, and the signal would say nothing of any room
// with no one told. Each such read is counted as the rooms' balance
// unread, and the keeper is asked at the third running, as of any
// record. A balance that names rooms again ends the count and what
// the keeper was asked, so a later spell is asked of anew.
#[test]
fn a_balance_naming_no_room_is_asked_of_the_keeper_at_its_third_read_running() {
    let ready = balance(&[("room-000001", true)]);
    let no_room = balance(&[]);
    let (scene, unit) = (Scene::new(), Asked::default());
    let mut state = State::default();
    // What a read of `facts` asks the keeper, made as a run makes it.
    let keeper_asked = |state: &mut State, facts: &[Machine]| -> Vec<String> {
        let look = scene.look(NOW);
        let of_rooms = away::due(&look, facts, state, false);
        assert_eq!(of_rooms, Vec::new(), "a room that stayed ready was said");
        let due = further(&unit, &look, state, Ok("")).0;
        due.into_iter()
            .filter(|line| line.to == KEEPER && line.asks)
            .map(|line| line.text)
            .collect()
    };
    let before = [
        keeper_asked(&mut state, &ready),
        keeper_asked(&mut state, &no_room),
        keeper_asked(&mut state, &no_room),
    ];
    assert!(
        before.iter().all(Vec::is_empty),
        "the keeper was asked before the third read running that named no room: {before:?}"
    );
    let third = keeper_asked(&mut state, &no_room);
    assert!(
        matches!(third.as_slice(), [one]
            if one.contains("its read of the rooms' balance has failed 3 reads running")
                && one.contains("\"it named no room, with 1 room held from the reads before; ")),
        "the keeper wasn't asked once, at the third read running whose balance named no \
         room, with what is held: {third:?}"
    );
    assert_eq!(
        state.blind.get(away::BALANCE),
        Some(&3),
        "the reads that named no room weren't counted as the balance unread"
    );
    let named_again = keeper_asked(&mut state, &ready);
    assert_eq!(
        (named_again.len(), state.blind.len(), state.asked.len()),
        (0, 0, 0),
        "a balance that named its rooms again was asked of, or left the count standing"
    );
    let anew = [
        keeper_asked(&mut state, &no_room),
        keeper_asked(&mut state, &no_room),
        keeper_asked(&mut state, &no_room),
    ];
    assert_eq!(
        anew.map(|asked| asked.len()),
        [0, 0, 1],
        "a later spell of balances naming no room wasn't asked of anew at its own third"
    );
}

// A day of balances naming no room asks the keeper a last time, and
// the read after that question has gone lets go what was held of
// every room, rooms deleted together being rooms no more. While the
// last question goes unsent it is asked at each read and all stays
// held; once what was held is let go, a balance still naming no room
// is counted no more. Each read here is made as a run makes it, and
// what it keeps is what the next begins from.
#[test]
fn a_day_of_balances_naming_no_room_asks_a_last_time_and_then_lets_go() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let no_room = balance(&[]);
    let (scene, unit) = (Scene::new(), Asked::default());
    // A read of `facts` from the state `before` it, its questions to
    // the keeper going or not beside a line that went: what it asked,
    // and the state it keeps.
    let read = |before: State, facts: &[Machine], goes: bool| -> (Vec<String>, State) {
        let look = scene.look(NOW);
        let mut moved = before.clone();
        let mut due = away::due(&look, facts, &mut moved, false);
        due.extend(further(&unit, &look, &mut moved, Ok("")).0);
        let unsent: Vec<Line> = due.iter().filter(|_| !goes).cloned().collect();
        let kept = to_keep(before, moved, due.len() + 1, (Vec::new(), unsent), NOW);
        (due.into_iter().map(|line| line.text).collect(), kept)
    };
    let mut state = read(State::default(), &ready, true).1;
    let mut asked_at = Vec::new();
    for running in 1..144_u32 {
        let (asked, kept) = read(state, &no_room, true);
        asked_at.extend((!asked.is_empty()).then_some(running));
        state = kept;
    }
    assert_eq!(
        (asked_at.as_slice(), state.away.len()),
        ([3, 6, 12, 24, 48, 96].as_slice(), 2),
        "under a day of reads naming no room, the keeper wasn't asked at each doubling, or \
         what was held was let go"
    );
    let (unsent, state) = read(state, &no_room, false);
    let (last, state) = read(state, &no_room, true);
    let held_yet = state.away.len();
    assert!(
        matches!((unsent.as_slice(), last.as_slice()), ([first], [again])
            if first.contains("has failed 144 reads running")
                && again.contains("has failed 145 reads running")
                && again.contains("so what is held of 2 rooms is let go at the next read"))
            && held_yet == 2,
        "a day of reads naming no room didn't ask the keeper a last time, and again at the \
         next read where that went unsent, with all still held: {unsent:?}, {last:?}, \
         {held_yet}"
    );
    let (at_letting_go, state) = read(state, &no_room, true);
    let let_go = (
        at_letting_go.len(),
        state.away.len(),
        state.blind.get(away::BALANCE).copied(),
    );
    let (after, state) = read(state, &no_room, true);
    assert_eq!(
        let_go,
        (0, 0, Some(146)),
        "the read after the last question went asked again, or let nothing go, or wasn't \
         counted as the balance unread"
    );
    assert_eq!(
        (after.len(), state.blind.len(), state.asked.len()),
        (0, 0, 0),
        "a balance naming no room was counted on with nothing held"
    );
}

// One gone a ready read before its room stopped went with the room,
// the node dropping a room's sessions before the room: it is held as
// lost at the room's next ready read and said at the one after. A
// `show`, keeping nothing, says those lost at the read they're missed.
#[test]
fn one_gone_a_read_before_its_room_stopped_is_lost_with_it_and_a_show_says_it_at_once() {
    let ready = balance(&[("room-000001", true), ("room-000002", true)]);
    let gone = balance(&[("room-000001", false), ("room-000002", true)]);
    let (whole, frozen, back) = (Scene::new(), without("room-000001"), lacking(&["WORK02"]));
    let turns = [
        (&whole, &ready),
        (&back, &ready),
        (&frozen, &gone),
        (&back, &ready),
        (&back, &ready),
    ];
    let said = each_said(&mut BTreeMap::new(), &turns);
    let counts: Vec<usize> = said.iter().map(Vec::len).collect();
    assert_eq!(
        counts,
        [0, 0, 0, 0, 1],
        "one that left a read before its room stopped wasn't held as lost with it: {said:?}"
    );
    let lost = "reads ready again after one read not ready. 1 of the sessions you lead that \
                sat there are no longer sessions anywhere (WORK02).";
    assert!(
        said[4][0].to == "HUBAAA" && said[4][0].text.contains(lost),
        "{:?}",
        said[4]
    );
    let mut sat = BTreeMap::new();
    let before = away::lines(&whole.look(NOW), &ready, &mut sat, false);
    let down = away::lines(&frozen.look(NOW + 600), &gone, &mut sat, false);
    let shown = away::lines(&back.look(NOW + 1200), &ready, &mut sat, true);
    assert!(
        before.is_empty() && down.is_empty() && told(&shown) == ["HUBAAA"],
        "a show didn't say one lost at the read it was missed: {shown:?}"
    );
    assert!(shown[0].text.contains(lost), "{}", shown[0].text);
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
    let said: Vec<usize> = each_said(&mut BTreeMap::new(), &turns)
        .iter()
        .map(Vec::len)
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
