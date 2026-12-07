//! The signal's cases: who leads whom, and what the node's records and
//! the seats' give a line for, said once. Those of the records copied
//! from rooms are in copied.rs.

use std::fs;

use serde_json::json;

use super::*;
use crate::fan_out::led::sessions;

#[test]
fn each_session_is_led_by_the_nearest_lead_that_runs_a_session() {
    let scene = Scene::new();
    let pairs = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(name, hub)| ((*name).to_owned(), (*hub).to_owned()))
            .collect()
    };
    assert_eq!(
        scene.leads,
        pairs(&[
            ("HUBAAA", "LEAD01"),
            ("WORK01", "HUBAAA"),
            ("WORK02", "HUBAAA"),
            ("WORK03", "HUBAAA"),
            ("WORK04", "LEAD01"),
            // By its quest's path, which passes through the lead.
            ("QUEST1", "HUBAAA"),
            // Its hub runs no session, so the lead of them all hears.
            ("QUEST2", "LEAD01"),
            // Started by a session under the lead.
            ("START1", "WORK01"),
        ]),
        "the lead itself and a session of another orchestration are under no one here"
    );
}

#[test]
fn the_nodes_cells_are_read_a_line_each_and_only_sessions_kept() {
    let cells = [
        json!({"type": "session", "name": "WORK01", "standing": "moving", "machine": "room-1",
               "started_by": "HUBAAA", "quest": null,
               "networks": ["orchestration.hubaaa", "ties.x"], "leads": []})
        .to_string(),
        json!({"type": "machine", "name": "room-1"}).to_string(),
        "not json".to_owned(),
        json!({"type": "session", "standing": "quiet"}).to_string(),
    ]
    .join("\n");
    let read = sessions(&cells);
    assert_eq!(
        read.len(),
        1,
        "a cell that is no session, or has no name, was kept"
    );
    assert_eq!(read[0].started_by.as_deref(), Some("HUBAAA"));
    assert!(read[0].working(), "a moving session wasn't read as working");
    assert_eq!(read[0].networks.len(), 2);
}

fn balance() -> String {
    json!({"at": "2026-12-07T05:42:50Z", "machines": [
        {"machine": "room-000001", "ready": true, "age": 10, "over": true, "room": false,
         "load": 0.92, "memory": 0.4, "processor": 0.92, "stall": 0.57, "busy": 5, "idle": 0,
         "past": ["cpu", "stall"]},
        {"machine": "room-000002", "ready": true, "age": 3, "over": false, "room": false,
         "load": 0.7, "busy": 2, "idle": 1},
        {"machine": "main", "ready": true, "age": 3, "over": true, "room": false},
        {"machine": "room-000003", "ready": false, "age": 400_000, "over": true, "room": false},
        {"machine": "room-000004", "ready": true, "age": 700, "over": true, "room": false},
        {"machine": "room-000005", "ready": true, "age": 3, "over": false, "room": true},
    ]})
    .to_string()
}

#[test]
fn a_room_over_two_reads_running_is_said_once_to_each_who_can_act() {
    let scene = Scene::new();
    let machines = rooms::machines(&balance()).expect("the balance reads");
    let mut spells = BTreeMap::new();
    let first = rooms::lines(&scene.look(NOW), &machines, &mut spells, false);
    assert_eq!(first, Vec::new(), "one read over was said");
    let second = rooms::lines(&scene.look(NOW + 600), &machines, &mut spells, false);
    assert_eq!(
        told(&second),
        ["HUBAAA", "ROOMS1", "LEAD01", "HUBAAA", "ROOMS1"],
        "three working sessions on one room cost the lead too; one on another doesn't"
    );
    let hub = &second[0].text;
    assert!(
        hub.contains("room-000001 (…000001) has read over for 2 reads running (10 min)")
            && hub.contains("load 92% (memory 40%, processors 92%, stall 57%; past: cpu, stall)")
            && hub.contains("3 of the sessions you lead work there (WORK01, WORK02, WORK03)")
            && hub.contains("seat nothing more on …000001"),
        "{hub}"
    );
    let owner = &second[1].text;
    assert!(
        owner.contains("room=room-000001 reads=over running=2 minutes=10 load=92%")
            && owner.contains("past=cpu+stall busy=5 idle=0")
            && owner.contains("working-under-LEAD01=3 seated-under-LEAD01=4 by-lead=HUBAAA:3"),
        "{owner}"
    );
    assert!(
        second[2]
            .text
            .contains("3 working sessions under you sit there of 4 seated (by lead: HUBAAA 3)"),
        "{}",
        second[2].text
    );
    assert!(
        second[3]
            .text
            .contains("has read no room for 2 reads running")
            && second[3].text.contains("load 70% (memory ?,")
            && second[4].text.contains("reads=no-room"),
        "{} / {}",
        second[3].text,
        second[4].text
    );
    let third = rooms::lines(&scene.look(NOW + 1200), &machines, &mut spells, false);
    assert_eq!(third, Vec::new(), "a spell already said was said again");
    assert_eq!(
        spells.keys().collect::<Vec<_>>(),
        ["room-000001", "room-000002"],
        "a machine that is no room, not ready or with old facts began a spell"
    );
}

#[test]
fn a_room_with_room_again_ends_its_spell_and_a_show_speaks_at_once() {
    let scene = Scene::new();
    let over = rooms::machines(&balance()).expect("the balance reads");
    let calm = rooms::machines(
        &balance()
            .replace("\"over\":true", "\"over\":false")
            .replace("\"room\":false", "\"room\":true"),
    )
    .expect("the balance reads");
    let mut spells = BTreeMap::new();
    for now in [NOW, NOW + 600] {
        rooms::lines(&scene.look(now), &over, &mut spells, false);
    }
    let rested = rooms::lines(&scene.look(NOW + 1200), &calm, &mut spells, false);
    assert!(
        rested.is_empty() && spells.is_empty(),
        "a calm read kept a spell: {spells:?}"
    );
    rooms::lines(&scene.look(NOW + 1800), &over, &mut spells, false);
    let again = rooms::lines(&scene.look(NOW + 2400), &over, &mut spells, false);
    assert_eq!(again.len(), 5, "a new spell wasn't said: {again:?}");
    // A show keeps nothing to count a second read by, so it speaks on
    // the first, and a machine gone from the balance ends its spell.
    let mut shown = BTreeMap::new();
    let at_once = rooms::lines(&scene.look(NOW), &over, &mut shown, true);
    assert_eq!(at_once.len(), 5, "a show waited for a second read");
    rooms::lines(&scene.look(NOW), &[], &mut shown, false);
    assert!(
        shown.is_empty(),
        "a machine gone from the balance kept its spell"
    );
    assert!(
        rooms::machines("").is_err() && rooms::machines("{}").is_err(),
        "a balance that says nothing, or names no machines, was read"
    );
}

#[test]
fn facts_that_place_nothing_start_an_unsaid_spell_over_and_the_newest_balance_is_read() {
    let scene = Scene::new();
    let over = rooms::machines(&balance()).expect("the balance reads");
    // The same rooms with facts too old to place anything.
    let old = rooms::machines(&balance().replace("\"age\":10,", "\"age\":700,"))
        .expect("the balance reads");
    let mut spells = BTreeMap::new();
    rooms::lines(&scene.look(NOW), &over, &mut spells, false);
    rooms::lines(&scene.look(NOW + 600), &old, &mut spells, false);
    assert!(
        !spells.contains_key("room-000001"),
        "one read over was kept through a read that placed nothing: {spells:?}"
    );
    let first_again = rooms::lines(&scene.look(NOW + 1200), &over, &mut spells, false);
    assert!(
        !told(&first_again).contains(&"LEAD01"),
        "two reads over with one between that placed nothing were said as two running"
    );
    let said = rooms::lines(&scene.look(NOW + 1800), &over, &mut spells, false);
    assert!(told(&said).contains(&"LEAD01"), "{said:?}");
    // Once said, a read that places nothing leaves it said.
    rooms::lines(&scene.look(NOW + 2400), &old, &mut spells, false);
    let after = rooms::lines(&scene.look(NOW + 3000), &over, &mut spells, false);
    assert!(
        !told(&after).contains(&"LEAD01"),
        "a spell said was said again after a read that placed nothing"
    );
    // A balance of several lines is read by its last, the newest.
    let calm = balance().replace("\"over\":true", "\"over\":false");
    let newest = rooms::machines(&format!("{calm}\n{}\n\n", balance())).expect("it reads");
    assert_eq!(newest, over, "an older line of the balance was read");
}

#[test]
fn a_state_unread_is_set_aside_and_what_was_kept_is_read_back() {
    let moved = State {
        many_asks: true,
        ..State::default()
    };
    let folder = tempfile::tempdir().expect("a folder");
    let kept_at = folder.path().join(KEPT);
    // Whether a read of what was kept, for a run or for `--show`, gave
    // nothing said, or the state kept.
    let nothing = |show: bool| kept(&kept_at, show).is_ok_and(|state| !state.many_asks);
    assert!(
        nothing(false) && fs::read_dir(folder.path()).expect("it").next().is_none(),
        "no state yet wasn't read as nothing said, or laid a file"
    );
    fs::write(&kept_at, "{\"many_asks\": tr").expect("a torn state");
    let aside = folder.path().join("fan-out-signal.json.unread");
    assert!(
        nothing(true) && kept_at.exists() && !aside.exists(),
        "a look that keeps nothing moved a state it couldn't read"
    );
    assert!(
        nothing(false) && aside.exists() && !kept_at.exists(),
        "a state that couldn't be read wasn't set aside for a start anew"
    );
    // A state that is there and can't be read at all, as a folder in
    // its place can't, is left as it is and the run fails.
    fs::remove_file(&aside).expect("the torn one goes");
    fs::create_dir(&kept_at).expect("a folder in its place");
    assert!(
        kept(&kept_at, false).is_err() && kept_at.exists() && !aside.exists(),
        "a state the disk wouldn't give was set aside as a torn one"
    );
    fs::remove_dir(&kept_at).expect("the folder goes");
    assert!(
        keep(&kept_at, &moved).is_ok() && kept(&kept_at, false).is_ok_and(|state| state.many_asks),
        "what was kept wasn't read back"
    );
}

fn seats_record(now: i64) -> serde_json::Value {
    json!({"at": now - 5, "asks": [
        {"id": "HUBAAA-A", "by": "HUBAAA", "asked_at": now - 900, "state": "waits-on-a-room",
         "room": null, "address": null, "seated_at": null},
        {"id": "HUBAAA-B", "by": "HUBAAA", "asked_at": now - 300, "state": "starting",
         "room": "room-000001", "address": null, "seated_at": null},
        {"id": "GONE00-A", "by": "GONE00", "asked_at": now - 1500, "state": "failed",
         "room": "room-000001", "address": null, "seated_at": null},
        {"id": "HUBAAA-C", "by": "HUBAAA", "asked_at": now - 4000, "state": "seated",
         "room": "room-000002", "address": "AAAAAA", "seated_at": "2026-12-07T05:30:00Z"},
        // Its time written as the record writes one, to the second.
        {"id": "HUBAAA-D", "by": "HUBAAA", "asked_at": "2026-12-07T05:31:16Z",
         "state": "waits-on-its-quest", "room": null, "address": null, "seated_at": null},
        {"id": "HUBAAA-E", "by": "HUBAAA", "asked_at": "soon", "state": "starting"},
        {"id": "WORK04-A", "by": "WORK04", "asked_at": now - 1200, "state": "waits-on-a-room"},
        // Asked by a session of another orchestration: the queue's
        // owner's alone.
        {"id": "OUTSID-A", "by": "OUTSID", "asked_at": now - 1200, "state": "waits-on-a-room"},
    ]})
}

#[test]
fn a_seat_not_seated_ten_minutes_on_is_said_once_and_once_more_if_it_fails() {
    let scene = Scene::new();
    let mut state = State::default();
    let asks = seats::asks(&seats_record(NOW));
    let due = seats::lines(&scene.look(NOW), &asks, &mut state);
    assert_eq!(
        told(&due),
        ["ROOMS1", "HUBAAA", "WORK04", "ROOMS1", "LEAD01"],
        "the runner's line, each asker's under the lead, the owner's, the lead's"
    );
    assert!(
        due[0]
            .text
            .contains("runner-behind=1 oldest-seconds=700 state=waits-on-its-quest asks=HUBAAA-D"),
        "{}",
        due[0].text
    );
    assert!(
        due[1].text.contains("2 of the seats you asked for")
            && due[1].text.contains("HUBAAA-A waits-on-a-room 15 min")
            && due[1].text.contains("HUBAAA-D waits-on-its-quest 11 min")
            && due[1].text.contains("is the rooms' owner's"),
        "{}",
        due[1].text
    );
    assert!(
        due[2].text.contains("1 of the seats you asked for")
            && due[2].text.contains("WORK04-A waits-on-a-room 20 min"),
        "{}",
        due[2].text
    );
    // The owner's line counts every ask, whoever asked.
    assert!(
        due[3].text.contains(
            "seat-asks-waiting=5 oldest-minutes=25 \
             by-state=failed:1+waits-on-a-room:3+waits-on-its-quest:1 seated-last-hour=1 \
             new-this-read=HUBAAA-A+GONE00-A+HUBAAA-D+WORK04-A+OUTSID-A"
        ),
        "{}",
        due[3].text
    );
    // The lead's counts those asked under it: not one whose asker runs
    // no more, nor one asked from outside.
    assert!(
        due[4].text.contains("3 seats asked for under you")
            && !due[4].text.contains("GONE00-A")
            && !due[4].text.contains("OUTSID-A"),
        "{}",
        due[4].text
    );
    let again = seats::lines(&scene.look(NOW + 60), &asks, &mut state);
    assert_eq!(again, Vec::new(), "what was said was said again");
    // Passing from one waiting state to the next says nothing; failing
    // does, once.
    let mut moved = seats_record(NOW);
    moved["asks"][0]["state"] = json!("starting");
    moved["asks"][4]["state"] = json!("failed");
    let moved = seats::asks(&moved);
    let failed = seats::lines(&scene.look(NOW + 120), &moved, &mut state);
    assert_eq!(told(&failed), ["HUBAAA", "ROOMS1"], "{failed:?}");
    assert!(
        failed[0].text.contains("1 of the seats") && failed[0].text.contains("HUBAAA-D failed"),
        "{}",
        failed[0].text
    );
}

#[test]
fn a_queue_at_the_nodes_pace_is_said_as_the_pace_and_a_stale_record_is_unread() {
    let scene = Scene::new();
    let mut record = seats_record(NOW);
    let seated: Vec<_> = (0..32)
        .map(|n| {
            json!({"id": format!("X-{n}"), "by": "HUBAAA", "asked_at": NOW - 2000,
                   "state": "seated", "seated_at": NOW - 1000})
        })
        .collect();
    record["asks"]
        .as_array_mut()
        .expect("the record's asks")
        .extend(seated);
    let due = seats::lines(
        &scene.look(NOW),
        &seats::asks(&record),
        &mut State::default(),
    );
    let hub = line_to(&due, "HUBAAA");
    assert!(
        hub.contains("33 seated in the last hour")
            && hub.contains("the pace of starts bounds these and no room does")
            && !hub.contains("the rooms' owner's"),
        "{hub}"
    );
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("seats-status.json");
    assert_eq!(
        seats::record(&path, NOW),
        Ok(None),
        "no record yet was an error"
    );
    record["asks"]
        .as_array_mut()
        .expect("the record's asks")
        .push(json!({"by": "HUBAAA", "state": "starting"}));
    fs::write(&path, record.to_string()).expect("the record written");
    let read = seats::record(&path, NOW).expect("a fresh record reads");
    assert_eq!(
        read.map(|asks| asks.len()),
        Some(40),
        "an ask with no id was kept, or one with an id dropped"
    );
    assert_eq!(
        seats::record(&path, NOW + 1200),
        Err("it is 20 min old".to_owned()),
        "a record its writer stopped writing was read"
    );
}

// A time the seats' record gives at or before the epoch's start is no
// time: a record so timed names no time it was written, and an ask so
// timed has no age, so neither is past counting nor read as fresh. A
// record timed well ahead is no fresher: it would read so for as long
// as its writer had stopped.
#[test]
fn a_seats_time_too_far_off_to_count_from_is_no_time() {
    let scene = Scene::new();
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("seats-status.json");
    let mut record = seats_record(NOW);
    record["at"] = json!(i64::MIN);
    fs::write(&path, record.to_string()).expect("the record written");
    assert_eq!(
        seats::record(&path, NOW),
        Err("it names no time it was written".to_owned()),
        "a record timed past counting from was read, or said to be an age no record is"
    );
    record["at"] = json!(NOW + 1200);
    fs::write(&path, record.to_string()).expect("the record written");
    assert_eq!(
        seats::record(&path, NOW),
        Err("it says it was written 20 min from now".to_owned()),
        "a record timed well ahead was read as fresh"
    );
    record["at"] = json!(NOW + 600);
    fs::write(&path, record.to_string()).expect("the record written");
    assert!(
        seats::record(&path, NOW).is_ok_and(|asks| asks.is_some()),
        "a record timed ten minutes ahead, at the bound, was refused"
    );
    let far = json!({"asks": [
        {"id": "HUBAAA-F", "by": "HUBAAA", "asked_at": i64::MIN, "state": "starting"},
    ]});
    let due = seats::lines(&scene.look(NOW), &seats::asks(&far), &mut State::default());
    assert_eq!(
        due,
        Vec::new(),
        "an ask timed past counting from was said as waiting"
    );
}

// Each record beyond the node is counted apart: two unread three reads
// running are each asked of the keeper, in the words of its own read.
// One that reads, or is no longer there, is counted no more.
#[test]
fn each_record_unread_is_counted_apart_and_one_gone_is_counted_no_more() {
    let scene = Scene::new();
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("seats-status.json");
    fs::write(&path, "{\"asks\": []}").expect("a record that names no time");
    let unit = Asked {
        seats: Some(path.clone()),
        ..Asked::default()
    };
    let mut state = State::default();
    // What a read that finds both unread has due.
    let blind_read = |state: &mut State| {
        let slow = Err("the node was slow");
        further(&unit, &scene.look(NOW), state, slow).0
    };
    let before = [blind_read(&mut state), blind_read(&mut state)];
    assert!(
        before.iter().all(Vec::is_empty),
        "the keeper was asked before the third read running: {before:?}"
    );
    let third = blind_read(&mut state);
    let to_keeper: Vec<&str> = third
        .iter()
        .filter(|line| line.to == KEEPER && line.asks)
        .map(|line| line.text.as_str())
        .collect();
    let [of_seats, of_waits] = to_keeper.as_slice() else {
        panic!("the keeper wasn't asked of each record apart: {third:?}");
    };
    assert!(
        of_seats.contains("its read of the seats' record has failed 3 reads running")
            && of_seats.ends_with("That read's last words: it names no time it was written"),
        "the keeper wasn't asked of the seats' record in its own read's words: {of_seats}"
    );
    assert!(
        of_waits.contains("its read of the unanswered has failed 3 reads running")
            && of_waits.ends_with("That read's last words: the node was slow"),
        "the keeper wasn't asked of the unanswered in its own read's words: {of_waits}"
    );
    fs::remove_file(&path).expect("the record goes");
    let (_, read_as) = further(&unit, &scene.look(NOW), &mut state, Ok(""));
    assert!(
        state.blind.is_empty() && read_as.iter().any(|read| read == "no seats' record"),
        "a record gone, or one that read, was still counted unread: {:?}, {read_as:?}",
        state.blind
    );
}

// A spell's kept `since` is whatever the state's file holds. One yet
// to come, as a clock set back leaves one, or too far off to count
// from says no minutes: none it could say would be true.
#[test]
fn a_spell_kept_since_no_time_that_counts_says_no_minutes() {
    let scene = Scene::new();
    let machines = rooms::machines(&balance()).expect("the balance reads");
    for since in [NOW + 9000, i64::MIN, 0] {
        let as_kept = json!({"reads": 1, "since": since, "said": false});
        let spell: rooms::Spell = serde_json::from_value(as_kept).expect("a spell as kept");
        let mut spells = BTreeMap::from([("room-000001".to_owned(), spell)]);
        let due = rooms::lines(&scene.look(NOW), &machines, &mut spells, false);
        let hub = line_to(&due, "HUBAAA");
        assert!(
            hub.contains("has read over for 2 reads running (0 min)"),
            "a spell kept since {since} said minutes that couldn't be true: {hub}"
        );
    }
}

fn unanswered(from: &str, put_to: &[&str], age: i64, text: &str) -> String {
    let groups: Vec<String> = put_to.iter().map(|to| format!("@{to}")).collect();
    json!({"kind": "unanswered", "intent": "question", "from": from, "groups": groups,
           "heard": (NOW - age) * 1000, "id": format!("{from}-{age}-{}", put_to.len()),
           "text": text})
    .to_string()
}

#[test]
fn an_answer_waited_on_from_outside_is_said_once_and_no_other_kind_is() {
    let scene = Scene::new();
    let lines = [
        unanswered(
            "WORK04",
            &["OUTSID"],
            1300,
            "may I have\n a room with 16 cores?",
        ),
        unanswered("WORK04", &["OUTSID"], 700, "and its disk?"),
        // Its asker is working meanwhile.
        unanswered("WORK01", &["OUTSID"], 1300, "a room?"),
        // It says what silence means, so it waits on nothing.
        unanswered(
            "WORK04",
            &["OUTSID"],
            1301,
            "End line. No answer\nmeans no.",
        ),
        unanswered("WORK04", &["OUTSID"], 1302, "Silence means go on."),
        // A call to many.
        unanswered(
            "WORK04",
            &["OUTSID", "OTHER1", "OTHER2"],
            1303,
            "all of you?",
        ),
        // Inside the lead's own.
        unanswered("WORK04", &["HUBAAA"], 1304, "hub?"),
        // Young.
        unanswered("START1", &["OUTSID"], 100, "soon?"),
        // Not theirs.
        unanswered("OUTSID", &["LEAD01"], 1305, "lead?"),
        json!({"kind": "unanswered", "intent": "fyi", "from": "WORK04", "groups": ["@OUTSID"],
               "heard": 0, "id": "f", "text": "no question"})
        .to_string(),
    ]
    .join("\n");
    let questions = waits::questions(&lines);
    assert_eq!(questions.len(), 9, "a line that is no question was kept");
    let mut state = State::default();
    let due = waits::lines(&scene.look(NOW), &questions, &mut state);
    assert_eq!(told(&due), ["LEAD01"], "{due:?}");
    assert!(
        due[0]
            .text
            .contains("1 of the sessions you lead wait on an answer")
            && due[0].text.contains(
                "WORK04 has waited 21 min on OUTSID (2 questions, the oldest \"may I have a \
                 room with 16 cores?…\")"
            ),
        "{}",
        due[0].text
    );
    // Five minutes on the young one is still young, and the two said
    // are not said again.
    let again = waits::lines(&scene.look(NOW + 300), &questions, &mut state);
    assert_eq!(again, Vec::new(), "a question already said was said again");
    // Ten minutes on the young one has waited its ten, so its own lead
    // hears of it, and of it alone.
    let aged = waits::lines(&scene.look(NOW + 600), &questions, &mut state);
    assert_eq!(told(&aged), ["WORK01"], "{aged:?}");
    assert!(
        aged[0]
            .text
            .contains("START1 has waited 11 min on OUTSID (\"soon?…\")")
            && !aged[0].text.contains("WORK04"),
        "{}",
        aged[0].text
    );
    let answered = waits::lines(&scene.look(NOW + 700), &[], &mut state);
    assert!(
        answered.is_empty() && state.questions.is_empty(),
        "an answered one was kept"
    );
}

#[test]
fn three_sessions_waiting_on_the_same_one_cost_the_lead_once() {
    let mut scene = Scene::new();
    for name in ["QUIET1", "QUIET2", "QUIET3"] {
        scene.cells.push(session(
            name,
            "quiet",
            "room-000002",
            &["orchestration.hubaaa"],
        ));
    }
    scene.leads = led(&scene.cells, &scene.who.lead);
    let lines = ["QUIET1", "QUIET2", "QUIET3"]
        .map(|from| unanswered(from, &["OUTSID"], 900, "when?"))
        .join("\n");
    let questions = waits::questions(&lines);
    let mut state = State::default();
    let due = waits::lines(&scene.look(NOW), &questions, &mut state);
    assert_eq!(told(&due), ["HUBAAA", "LEAD01"], "{due:?}");
    assert!(
        due[1].text.contains(
            "3 sessions under you wait on an answer from OUTSID, which is outside your \
             orchestration (QUIET1, QUIET2, QUIET3; the longest 15 min)"
        ),
        "{}",
        due[1].text
    );
    // One of the three works for a read and then stops: its question
    // is the one already said, and the three still have theirs open.
    let stand = |scene: &mut Scene, standing: &str| {
        for cell in scene.cells.iter_mut().filter(|cell| cell.name == "QUIET1") {
            standing.clone_into(&mut cell.standing);
        }
    };
    stand(&mut scene, "moving");
    let working = waits::lines(&scene.look(NOW + 600), &questions, &mut state);
    stand(&mut scene, "quiet");
    let quiet = waits::lines(&scene.look(NOW + 1200), &questions, &mut state);
    assert!(
        working.is_empty() && quiet.is_empty(),
        "what was said was said again once an asker had worked a read: {working:?} {quiet:?}"
    );
    let fewer = waits::questions(&unanswered("QUIET1", &["OUTSID"], 900, "when?"));
    let rested = waits::lines(&scene.look(NOW + 1260), &fewer, &mut state);
    assert!(
        rested.is_empty() && state.waited_on.is_empty(),
        "{rested:?}"
    );
}

#[test]
fn its_flags_are_read_and_a_lead_with_no_rooms_owner_is_refused() {
    let words = |words: &[&str]| {
        words
            .iter()
            .map(|word| (*word).to_owned())
            .collect::<Vec<_>>()
    };
    let asked = asking(
        words(&[
            // Padded, as a unit's line can be: each kept trimmed.
            "--lead",
            " L",
            "--rooms-owner",
            "R ",
            "--realm",
            " work",
            "--no-room",
            "main ",
            "--no-room",
            "laptop",
            "--seats",
            "/kept/seats.json",
            "--copies",
            "/kept/copies",
            "--merges",
            "/kept/merge-asks.tsv",
            "--runs",
            "/kept/ask-runs.state.tsv",
            "--keeper",
            " bookings = B ",
            "--keeper",
            "runs=ROAD",
            "--show",
        ])
        .into_iter(),
    )
    .expect("the unit's words read");
    assert!(
        asked.show
            && asked.who.lead == "L"
            && asked.who.rooms_owner == "R"
            && asked.who.no_room == ["main", "laptop"]
            && asked.realm.as_deref() == Some("work")
            && asked.merges.as_deref() == Some(std::path::Path::new("/kept/merge-asks.tsv"))
            && asked.runs.as_deref() == Some(std::path::Path::new("/kept/ask-runs.state.tsv"))
            && asked.who.keeper("bookings", "the sheet's keeper") == "the sheet's keeper (B)"
            && asked.who.keeper("heads", "the readers' hub") == "the readers' hub",
        "{asked:?}"
    );
    assert_eq!(
        asked.who.keepers,
        BTreeMap::from([
            ("bookings".to_owned(), "B".to_owned()),
            ("runs".to_owned(), "ROAD".to_owned())
        ]),
        "a keeper's record or address was kept padded, or a plain one misread"
    );
    for wrong in [
        &["--lead", "L"][..],
        &["--rooms-owner", "R"],
        &["--lead", "L", "--rooms-owner"],
        &["--lead", "L", "--rooms-owner", "R", "--keeper", "bookings"],
        &[
            "--lead",
            "L",
            "--rooms-owner",
            "R",
            "--keeper",
            "bookings= ",
        ],
        &["--lead", "L", "--rooms-owner", "R", "--keeper", "=B"],
        &["--lead", "L", "--rooms-owner", "R", "--sideways", "x"],
        // Only spaces is no session, as none given is.
        &["--lead", "  ", "--rooms-owner", "R"],
        &["--lead", "L", "--rooms-owner", " "],
        // Nor is it a realm or a machine: a realm of nothing would go
        // to the node as one, and a machine of nothing match none.
        &["--lead", "L", "--rooms-owner", "R", "--realm", " "],
        &["--lead", "L", "--rooms-owner", "R", "--no-room", ""],
    ] {
        assert!(
            asking(words(wrong).into_iter()).is_err(),
            "{wrong:?} was taken"
        );
    }
}

#[test]
fn a_time_is_read_as_seconds_or_as_written_and_the_first_cuts_state_is_kept() {
    assert_eq!(seconds(&json!(NOW)), Some(NOW));
    assert_eq!(seconds(&json!(1_796_622_176.6)), Some(NOW + 1));
    assert_eq!(seconds(&json!("2026-12-07T05:42:56Z")), Some(NOW));
    assert_eq!(seconds(&json!("2026-12-07T05:42Z")), Some(NOW - 56));
    assert_eq!(seconds(&json!("soon")), None);
    assert_eq!(seconds(&json!(null)), None);
    assert_eq!(tail("v2s-provider-1796415711"), "415711");
    assert_eq!(tail("main"), "main");
    // What the first cut kept, its stamps fractions of a second: read
    // whole, so nothing it said is said again, and kept as it was.
    let kept = r#"{"failed": 0, "machines": {"room-000001": {"reads": 3, "since": 1796622176.25,
        "said": true}}, "asks": {"HUBAAA-A": 1796622176.5}, "many_asks": true,
        "runner_behind": true, "questions": {}, "waited_on": {}, "shares": {"11": 1.5}}"#;
    let mut state: State = serde_json::from_str(kept).expect("the first cut's state reads");
    let scene = Scene::new();
    let machines = rooms::machines(&balance()).expect("the balance reads");
    let due = rooms::lines(
        &scene.look(NOW + 600),
        &machines,
        &mut state.machines,
        false,
    );
    assert_eq!(
        told(&due),
        Vec::<&str>::new(),
        "a spell the first cut said was said again"
    );
    // One read over that the first cut had counted and not yet said is
    // said at this one's first read, so its count was carried.
    let counted = r#"{"machines": {"room-000001": {"reads": 1, "since": 1796622176.25,
        "said": false}}}"#;
    let mut counted: State = serde_json::from_str(counted).expect("it reads");
    let second = rooms::lines(
        &scene.look(NOW + 600),
        &machines,
        &mut counted.machines,
        false,
    );
    assert_eq!(
        told(&second),
        ["HUBAAA", "ROOMS1", "LEAD01"],
        "a read the first cut counted wasn't carried"
    );
    assert!(
        state.many_asks && state.asks.contains_key("HUBAAA-A") && state.heads.is_empty(),
        "what the first cut kept wasn't read whole: {state:?}"
    );
    let written = serde_json::to_string(&state).expect("the state writes");
    let again: State = serde_json::from_str(&written).expect("its own writing reads");
    assert_eq!(again.asks, state.asks);
}
