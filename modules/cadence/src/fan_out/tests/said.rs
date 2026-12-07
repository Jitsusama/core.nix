//! The signal's cases: who leads whom, and what each record gives a
//! line for, said once.

use std::fs;

use serde_json::json;

use super::*;
use crate::fan_out::copies::{self, ALL, copied, table};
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
        ["ROOMS1", "HUBAAA", "LEAD01", "ROOMS1", "LEAD01"],
        "the runner's line, each asker's (one gone, so the lead's), the owner's, the lead's"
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
        due[2].text.contains("GONE00-A failed for 000001 25 min"),
        "{}",
        due[2].text
    );
    assert!(
        due[3].text.contains(
            "seat-asks-waiting=3 oldest-minutes=25 \
             by-state=failed:1+waits-on-a-room:1+waits-on-its-quest:1 seated-last-hour=1 \
             new-this-read=HUBAAA-A+GONE00-A+HUBAAA-D"
        ),
        "{}",
        due[3].text
    );
    assert!(
        due[4].text.contains("3 seats asked for under you"),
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
        Some(38),
        "an ask with no id was kept, or one with an id dropped"
    );
    assert_eq!(
        seats::record(&path, NOW + 1200),
        Err("it is 20 min old".to_owned()),
        "a record its writer stopped writing was read"
    );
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
    let fewer = waits::questions(&unanswered("QUIET1", &["OUTSID"], 900, "when?"));
    let rested = waits::lines(&scene.look(NOW + 60), &fewer, &mut state);
    assert!(
        rested.is_empty() && state.waited_on.is_empty(),
        "{rested:?}"
    );
}

const BOOKINGS: &str = "# bookings, kept by the sheet's keeper. written=2026-12-07T05:47:29Z.\n\
id\twhat\tmachines\tasked_by\tstate\tbegan\tended\tdue\twaits_on\n\
cure-1\tdeploy of a cure\tcp-1\tSHEET1\tdone\t2026-12-07T02:16:08Z\t2026-12-07T02:29:04Z\t-\t-\n\
pages-2\tdeploy\tnode-2\tSHEET1\tdone\tx\ty\t-\t-\n\
quiet\tthe quiet\tall\tLEAD01\twindow\t-\t-\t2026-12-07T15:30Z..end\tthe lead's word ends it\n\
slot-a\tdial trial\tcp-1\tHUBAAA writer WORK01\tqueued\t-\t-\t-\tquiet ends; a reader's yes\n\
slot-b\twarm trial\tnode-2\tHUBAAA writer WORK02\tqueued\t-\t-\t-\tpages-2\n\
car-1\tfirst car\tcp-1\tGONE00\tqueued\t-\t-\t-\tslot-a\n\
car-2\tclone\tnode-1\tHUBAAA\tqueued\t-\t-\t-\tcure-1 and pages-2\n\
car-3\tdaemon\tnode-1\tGONE00 writer GONE01\tqueued\t-\t-\t-\tcure-1\n\
car-4\tx\tcp-1\tHUBAAA\tqueued\t-\t-\t-\tcure-1 landed; a reader's yes\n";

#[test]
fn a_booking_is_said_only_where_every_row_it_waits_on_is_done() {
    let scene = Scene::new();
    let rows = table(BOOKINGS, "id").expect("the sheet reads");
    assert_eq!(rows.len(), 9);
    let mut state = State::default();
    let due = (ALL[0].lines)(&scene.look(NOW), &rows, &mut state);
    assert_eq!(told(&due), ["HUBAAA", "SHEET1", "LEAD01"], "{due:?}");
    assert!(
        due[0]
            .text
            .contains("2 of your staging bookings wait on nothing the sheet shows")
            && due[0]
                .text
                .contains("slot-b (warm trial) is queued behind pages-2, done")
            && due[0]
                .text
                .contains("car-2 (clone) is queued behind cure-1, pages-2, done")
            && due[0]
                .text
                .contains("have the sheet's keeper (SHEET1) name what else"),
        "{}",
        due[0].text
    );
    // Its asker runs no session, so the sheet's keeper hears of it.
    assert!(due[1].text.contains("car-3 (daemon)"), "{}", due[1].text);
    assert!(
        due[2]
            .text
            .contains("3 staging bookings are queued behind rows that are done")
            && !due[2].text.contains("car-4")
            && !due[2].text.contains("slot-a"),
        "a row waiting on more than rows, or on one not done, was said: {}",
        due[2].text
    );
    let again = (ALL[0].lines)(&scene.look(NOW + 600), &rows, &mut state);
    assert_eq!(again, Vec::new(), "a booking already said was said again");
}

fn heads_table() -> String {
    let at = |ago: i64| {
        jiff::Timestamp::from_second(NOW - ago)
            .expect("a time")
            .to_string()
    };
    let row =
        |sha: &str, change: &str, reader: &str, state: &str, ago: i64, on: &str, hub: &str| {
            let sha = sha.repeat(40);
            format!(
                "{sha}\t{change}\tareas/x\t{reader}\t{state}\t{}\t{on}\t{hub}",
                at(ago)
            )
        };
    [
        "sha\tchange\tzone\treader\tstate\tsince\twaits_on\thub".to_owned(),
        row("a", "101", "READR1", "handed", 1500, "", "HUBAAA"),
        row("b", "102", "READR1", "handed", 2500, "-", "GONE00"),
        row("c", "103", "READR1", "waits", 1300, "a fetch", ""),
        row(
            "d",
            "104",
            "READR2",
            "waits",
            9000,
            "a writer's next hex",
            "HUBAAA",
        ),
        row("e", "105", "READR2", "reading", 9000, "", "HUBAAA"),
        row("f", "106", "READR2", "handed", 600, "", "HUBAAA"),
        // Its time said to the minute, as a table kept by hand has it.
        "g\t107\tareas/y\tREADR2\thanded\t2026-12-07T05:00Z\t\tHUBAAA".to_owned(),
    ]
    .join("\n")
}

#[test]
fn a_head_handed_and_not_begun_twenty_minutes_on_is_said_by_hub_and_by_reader() {
    let scene = Scene::new();
    let rows = table(&heads_table(), "sha").expect("the table reads");
    let mut state = State::default();
    let due = (ALL[1].lines)(&scene.look(NOW), &rows, &mut state);
    assert_eq!(told(&due), ["HUBAAA", "LEAD01"], "{due:?}");
    assert!(
        due[0]
            .text
            .contains("2 of your heads wait on a read twenty minutes on")
            && due[0]
                .text
                .contains("101 (aaaaaaaa) handed with READR1 25 min")
            && due[0].text.contains("107 (g) handed with READR2 42 min")
            && due[0]
                .text
                .contains("ask the readers' hub for a free reader"),
        "{}",
        due[0].text
    );
    assert!(
        due[1].text.contains("3 heads wait on READR1 for a read")
            && due[1]
                .text
                .contains("103 (cccccccc) waits with READR1 21 min, waits on a fetch")
            && !due[1].text.contains("104")
            && !due[1].text.contains("105")
            && !due[1].text.contains("106"),
        "one waiting on its writer, being read or young was counted: {}",
        due[1].text
    );
    let again = (ALL[1].lines)(&scene.look(NOW + 300), &rows, &mut state);
    assert_eq!(again, Vec::new(), "a head already said was said again");
}

fn pairs(pairs: &[(&str, &str, &str, &str)]) -> Vec<copies::Row> {
    let rows: Vec<String> = pairs
        .iter()
        .map(|(a, b, a_state, b_state)| format!("{a}\t{b}\t3\t{a_state}\taaa\t{b_state}\tbbb"))
        .collect();
    let text = format!(
        "# pairs, with their limits\na\tb\tshared_paths\ta_state\ta_head\tb_state\tb_head\n{}\n",
        rows.join("\n")
    );
    table(&text, "a").expect("the pairs read")
}

#[test]
fn three_ready_changes_joined_by_shared_files_are_said_and_again_only_when_one_joins() {
    let scene = Scene::new();
    let mut state = State::default();
    let first = pairs(&[
        ("11", "12", "ready", "ready"),
        ("12", "13", "ready", "ready"),
        ("21", "22", "ready", "ready"),
        ("11", "31", "ready", "draft"),
        ("11", "32", "not-read", "ready"),
    ]);
    let due = (ALL[2].lines)(&scene.look(NOW), &first, &mut state);
    assert_eq!(
        told(&due),
        ["LEAD01"],
        "a pair alone, or one not ready, was said: {due:?}"
    );
    assert!(
        due[0]
            .text
            .contains("3 changes ready to land share files with one another")
            && due[0]
                .text
                .contains("11 with 12 (3 paths); 12 with 13 (3 paths)")
            && due[0].text.contains("said by the keeper of those lists"),
        "{}",
        due[0].text
    );
    // One lands out of it: the two left are a pair, said to no one.
    let landed = pairs(&[
        ("11", "12", "ready", "ready"),
        ("21", "22", "ready", "ready"),
    ]);
    assert_eq!(
        (ALL[2].lines)(&scene.look(NOW + 600), &landed, &mut state),
        Vec::new()
    );
    // One joins: the set is said again.
    let joined = pairs(&[
        ("11", "12", "ready", "ready"),
        ("12", "13", "ready", "ready"),
        ("13", "14", "ready", "ready"),
    ]);
    (ALL[2].lines)(&scene.look(NOW + 1200), &first, &mut state);
    let grown = (ALL[2].lines)(&scene.look(NOW + 1800), &joined, &mut state);
    assert!(
        grown.len() == 1 && grown[0].text.contains("4 changes ready to land"),
        "{grown:?}"
    );
    assert_eq!(
        (ALL[2].lines)(&scene.look(NOW + 2400), &joined, &mut state),
        Vec::new()
    );
}

#[test]
fn a_copy_is_judged_by_its_stamp_and_one_with_no_header_row_is_refused() {
    let folder = tempfile::tempdir().expect("a folder");
    let at = |name: &str| folder.path().join(name);
    assert_eq!(
        copied(folder.path(), "sheet.tsv", "id", NOW),
        Ok(None),
        "no copy yet"
    );
    fs::write(at("sheet.tsv"), BOOKINGS).expect("the copy");
    fs::write(at("sheet.tsv.read"), "2026-12-07T05:40:00Z 6007783d\n").expect("the stamp");
    let rows = copied(folder.path(), "sheet.tsv", "id", NOW).expect("a fresh copy reads");
    assert_eq!(rows.map(|rows| rows.len()), Some(9));
    assert_eq!(
        copied(folder.path(), "sheet.tsv", "id", NOW + 900),
        Err("it was last copied 17 min ago".to_owned()),
        "a copy three rounds old was read"
    );
    // The copier's own error line, laid as the record on 7 December.
    fs::write(
        at("sheet.tsv"),
        "cat: /x/heads.tsv: No such file or directory\n",
    )
    .expect("it");
    assert_eq!(
        copied(folder.path(), "sheet.tsv", "id", NOW),
        Err(
            "it opens with no header row but: cat: /x/heads.tsv: No such file or directory"
                .to_owned()
        )
    );
    fs::write(at("sheet.tsv.read"), "soon\n").expect("the stamp");
    assert_eq!(
        copied(folder.path(), "sheet.tsv", "id", NOW),
        Err("the stamp beside it names no time".to_owned())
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
            "--lead",
            "L",
            "--rooms-owner",
            "R",
            "--realm",
            "work",
            "--no-room",
            "main",
            "--no-room",
            "laptop",
            "--seats",
            "/kept/seats.json",
            "--copies",
            "/kept/copies",
            "--keeper",
            "bookings=B",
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
            && asked.who.keeper("bookings", "the sheet's keeper") == "the sheet's keeper (B)"
            && asked.who.keeper("heads", "the readers' hub") == "the readers' hub",
        "{asked:?}"
    );
    for wrong in [
        &["--lead", "L"][..],
        &["--rooms-owner", "R"],
        &["--lead", "L", "--rooms-owner"],
        &["--lead", "L", "--rooms-owner", "R", "--keeper", "bookings"],
        &["--lead", "L", "--rooms-owner", "R", "--sideways", "x"],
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
    assert!(
        state.many_asks && state.asks.contains_key("HUBAAA-A") && state.heads.is_empty(),
        "what the first cut kept wasn't read whole: {state:?}"
    );
    let written = serde_json::to_string(&state).expect("the state writes");
    let again: State = serde_json::from_str(&written).expect("its own writing reads");
    assert_eq!(again.asks, state.asks);
}
