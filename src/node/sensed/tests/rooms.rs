//! What a room is told of the units its own cells sense: asked only
//! by the node's own process, of units this machine opens to every
//! cell, each that moved after the room's count, cut to what one
//! answer holds.

use super::*;
use crate::wire::Request;

const SKIFF: &str = "changes/git.example/jsama/skiff";
const OSPREY: &str = "changes/git.example/jsama/osprey";

/// The table `said`, read as a node reads it from a folder of its
/// own under `dir`.
fn opening(dir: &Path, said: &Value) -> Open {
    let folder = dir.join("table");
    fs::create_dir(&folder).expect("its folder");
    let file = folder.join("senses.json");
    fs::write(&file, said.to_string()).expect("written");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    open
}

/// A node under `dir` asked by its own process, as a link it keeps
/// asks it, whose table opens tern to every cell, osprey to those
/// in an agent's fence or none, and skiff to those with no fence.
/// It keeps receptors, so it is made in a runtime.
fn asked_by_its_link(dir: &Path) -> Shared<Memory> {
    let table = json!({"open": [TERN], "fenced": [OSPREY], "unfenced": [SKIFF]});
    asked_under(dir, &table)
}

/// A node under `dir` asked by its own process, as a link it keeps
/// asks it, whose table says `table`.
fn asked_under(dir: &Path, table: &Value) -> Shared<Memory> {
    let mut shared = node(dir);
    shared.client = i32::try_from(std::process::id()).ok();
    shared.sensing.tray.opened(&opening(dir, table));
    shared
}

/// What `shared` answers the room wren, asking of `units` of
/// `source` after the count `after`.
fn asks_of(shared: &Shared<Memory>, source: &str, units: &[&str], after: u64) -> Reply {
    shared.answer(Request::RoomSenses {
        room: "wren".to_owned(),
        source: source.to_owned(),
        units: units.iter().map(|unit| (*unit).to_owned()).collect(),
        after,
        ask: 0,
        opened: 0,
    })
}

/// The lines, the count and the units shut of what `shared` answers
/// wren asking of `units` of changes after `after`.
fn told(shared: &Shared<Memory>, units: &[&str], after: u64) -> (Vec<Value>, u64, Vec<String>) {
    match asks_of(shared, "changes", units, after) {
        Ok(Response::RoomSensed { lines, count, shut }) => (lines, count, shut),
        other => panic!("a room's ask is answered what it senses: {other:?}"),
    }
}

/// Why `shared` refuses wren asking of `units` of `source`.
fn refused(shared: &Shared<Memory>, source: &str, units: &[&str]) -> String {
    asks_of(shared, source, units, 0).expect_err("it is refused")
}

/// The line a room is told of change `number` of tern holding
/// `fields`, which `ends` or goes on.
fn tells(number: u32, fields: Value, ends: bool) -> Value {
    let mut told = line(number, fields);
    told["ends"] = json!(ends);
    told
}

#[tokio::test]
async fn what_a_room_senses_is_told_only_to_the_nodes_own_process() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut shared = asked_by_its_link(dir.path());
    shared.sensing.tray.stand(&one(&[TERN]), 1_000);
    found(&shared.sensing.tray, &[line(12, json!({"draft": "no"}))], 2);
    let own = shared.client;
    for client in [None, Some(1)] {
        shared.client = client;
        let why = refused(&shared, "changes", &[TERN]);
        assert!(
            why.contains("only to a link this node keeps in its own process"),
            "a client naming a room is told nothing of what it senses, and why says which \
             link is answered, since one the other machine dialled asks from a process of \
             its own: {why}"
        );
    }
    shared.client = own;
    let (lines, ..) = told(&shared, &[TERN], 0);
    assert_eq!(
        lines,
        [tells(12, json!({"draft": "no"}), false)],
        "the node's own process, as a link it keeps there, is answered"
    );
}

#[tokio::test]
async fn a_room_is_told_each_unit_that_moved_after_its_count_lowest_first() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    assert_eq!(
        told(&shared, &[TERN], 0),
        (Vec::new(), 0, Vec::new()),
        "a node holding nothing of what is asked tells nothing, at its own count"
    );
    tray.stand(&one(&[TERN]), 1_000);
    found(tray, &[line(13, json!({"draft": "no"}))], 2);
    found(tray, &[line(12, json!({"draft": "no"}))], 3);
    found(tray, &[line(14, json!({"state": "merged"}))], 4);
    let all = [
        tells(13, json!({"draft": "no"}), false),
        tells(12, json!({"draft": "no"}), false),
        tells(14, json!({"state": "merged"}), true),
    ];
    let (lines, count, shut) = told(&shared, &[TERN], 0);
    assert_eq!(
        lines, all,
        "each held unit beneath the one asked, in the order they moved: a line holds its \
         unit, its fields and whether it ended, as a receptor says one"
    );
    assert_eq!(
        (count, shut),
        (tray.seq(), Vec::new()),
        "with the node's count to ask after next, and nothing shut"
    );
    assert_eq!(
        told(&shared, &[TERN], count),
        (Vec::new(), count, Vec::new()),
        "nothing moved after that count, so nothing is told and the count stands"
    );
    found(tray, &[line(13, json!({"draft": "yes"}))], 5);
    let (lines, later, _) = told(&shared, &[TERN], count);
    assert_eq!(
        (lines, later),
        (vec![tells(13, json!({"draft": "yes"}), false)], tray.seq()),
        "only what moved since is told, whole as it now stands"
    );
    let (lines, ..) = told(&shared, &[&format!("{TERN}/12"), &format!("{TERN}/14")], 0);
    assert_eq!(
        lines,
        [all[1].clone(), all[2].clone()],
        "a room asking of single changes is told of those alone"
    );
    let (lines, ..) = told(&shared, &[TERN, &format!("{TERN}/12"), TERN], 0);
    assert_eq!(lines.len(), 3, "and of each once, however often asked");
    let (lines, count, _) = told(&shared, &[TERN], tray.seq() + 90);
    assert_eq!(
        (lines.len(), count),
        (3, tray.seq()),
        "a count past the node's own is one of a node that began again since, so all is \
         told"
    );
}

#[tokio::test]
async fn a_unit_this_machine_opens_to_no_room_is_said_shut_and_nothing_of_it_told() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    // A cell with no fence on this machine senses skiff, so its node
    // holds what skiff's changes hold.
    tray.stand(&one(&[TERN, SKIFF]), 1_000);
    let skiffs = json!({"unit": format!("{SKIFF}/3"), "fields": {"draft": "no"}});
    found(tray, &[line(12, json!({"draft": "no"})), skiffs], 2);
    let (above, unnamed) = (
        "changes/git.example/jsama",
        "changes/git.example/jsama/heron",
    );
    let one_of_skiffs = format!("{SKIFF}/3");

    let asked = [SKIFF, TERN, above, &one_of_skiffs, unnamed, SKIFF];
    let (lines, count, shut) = told(&shared, &asked, 0);

    assert_eq!(
        lines,
        [tells(12, json!({"draft": "no"}), false)],
        "a room is told only of a unit the table opens to every cell, whatever fence its \
         own cells run in"
    );
    assert_eq!(
        shut,
        [above, unnamed, SKIFF, &one_of_skiffs],
        "each other is said shut, once: a unit open to some fences only, one beneath it, \
         one the table doesn't name, and one above a row, which holds what was never opened"
    );
    assert_eq!(count, tray.seq());
}

#[tokio::test]
async fn an_ask_this_node_cant_answer_is_refused_saying_why_and_no_unit_back() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut unread = node(dir.path());
    unread.client = i32::try_from(std::process::id()).ok();
    let why = refused(&unread, "changes", &[TERN]);
    assert!(
        why.contains("has yet to read its table of senses"),
        "before its table is read a node can't say what it opens, so a room asks again: \
         {why}"
    );
    let shared = asked_by_its_link(dir.path());
    let why = refused(&shared, "mail", &["mail/inbox"]);
    assert!(
        why.contains("changes alone"),
        "a source this node keeps nothing of: {why}"
    );
    let none = [
        ("changes/-tern", &["tern"][..]),
        ("changes/a//bee", &["a/", "bee"]),
        ("mail/inbox", &["mail", "inbox"]),
        ("", &[]),
    ];
    for (none, parts) in none {
        let why = refused(&shared, "changes", &[TERN, none]);
        assert!(
            why.contains("is no unit of changes") && !parts.iter().any(|part| why.contains(part)),
            "{none:?} is no unit of the source asked of, which is said and nothing of the \
             unit, not a part of it or the source it opens with: {why}"
        );
    }
    let many: Vec<String> = (0..1025).map(|number| format!("{TERN}/{number}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let why = refused(&shared, "changes", &many);
    assert!(
        why.contains("at most 1024 units"),
        "more units than one ask names: {why}"
    );
    let (_, _, shut) = told(&shared, &many[..1024], 0);
    assert_eq!(shut.len(), 0, "and as many as one names are taken");
}

#[tokio::test]
async fn an_answer_is_cut_to_what_one_holds_and_says_the_count_to_ask_on_from() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    tray.stand(&one(&[TERN]), 1_000);
    let numbers: Vec<u32> = (1..=1030).collect();
    let says = |fields: &Value| {
        for part in numbers.chunks(1000) {
            let lines: Vec<Value> = part
                .iter()
                .map(|number| line(*number, fields.clone()))
                .collect();
            assert_eq!(found(tray, &lines, 2).moved, part.len());
        }
    };
    says(&json!({"draft": "no"}));

    let (lines, count, _) = told(&shared, &[TERN], 0);

    assert_eq!(lines.len(), 1024, "at most 1,024 lines an answer");
    assert_eq!(
        (&lines[1023], count),
        (&tells(1024, json!({"draft": "no"}), false), 1025),
        "the lowest that moved, and the count its last line moved at, the record's one \
         and a thousand and twenty-four more"
    );
    let (rest, last, _) = told(&shared, &[TERN], count);
    assert_eq!(
        (rest.len(), last),
        (6, tray.seq()),
        "asked on from there, the rest is told, with the node's count"
    );
    // Each change now names twenty failed checks of a hundred letters,
    // so a thousand lines run past what one answer may be written in.
    let names: Vec<String> = (0..20).map(|check| format!("{check:0>100}")).collect();
    says(&json!({"checks": "failing", "failed": names}));
    let (mut after, mut seen, mut answers) = (last, BTreeSet::new(), 0);
    loop {
        let answer = asks_of(&shared, "changes", &[TERN], after);
        let written = serde_json::to_string(&answer).expect("an answer is written");
        assert!(
            written.len() < 1024 * 1024,
            "an answer and its line's end fit in 1 MiB, not {} bytes",
            written.len() + 1
        );
        let Ok(Response::RoomSensed { lines, count, .. }) = answer else {
            panic!("an answer: {answer:?}");
        };
        if lines.is_empty() {
            assert_eq!(count, tray.seq(), "the last says the node's count");
            break;
        }
        assert!(lines.len() < 1024, "cut by its length before its lines");
        for line in &lines {
            assert!(
                seen.insert(line["unit"].to_string()),
                "no unit is told twice: {}",
                line["unit"]
            );
        }
        (after, answers) = (count, answers + 1);
    }
    assert_eq!(
        (seen.len(), answers > 1),
        (1030, true),
        "and asked on from each count in turn, every unit is told"
    );
}

#[tokio::test]
async fn a_node_whose_tray_lanes_say_into_tells_no_room() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    shared.sensing.tray.stand(&one(&[TERN]), 1_000);
    let lines = vec![line(12, json!({"draft": "no"}))];
    let taken = shared.lanes_found("changes".to_owned(), lines).await;
    assert!(
        matches!(taken, Ok(Response::Found { moved: 1, .. })),
        "the lanes' find is taken: {taken:?}"
    );

    let why = refused(&shared, "changes", &[TERN]);

    assert!(
        why.contains("what its lanes say"),
        "a line told a room carries no mark of whose word it is, so a tray that holds \
         the lanes' word, never the source's own, tells a room none of it: {why}"
    );
}

#[tokio::test]
async fn a_unit_open_to_fenced_cells_alone_is_shut_to_a_room() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    // A cell in an agent's fence on this machine senses osprey.
    tray.stand(&one(&[TERN, OSPREY]), 1_000);
    let ospreys = json!({"unit": format!("{OSPREY}/4"), "fields": {"draft": "no"}});
    found(tray, &[line(12, json!({"draft": "no"})), ospreys], 2);

    let (lines, _, shut) = told(&shared, &[OSPREY, TERN], 0);

    assert_eq!(
        (lines, shut),
        (
            vec![tells(12, json!({"draft": "no"}), false)],
            vec![OSPREY.to_owned()]
        ),
        "a room's cells may run more strictly fenced than an agent's, so what is open to \
         fenced cells but not to every cell is shut to it"
    );
}

#[tokio::test]
async fn an_answer_is_cut_to_what_one_holds_with_the_units_it_says_shut() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    tray.stand(&one(&[TERN]), 1_000);
    // Six hundred changes that each name twenty failed checks of a
    // hundred letters run past what one answer may be written in.
    let names: Vec<String> = (0..20).map(|check| format!("{check:0>100}")).collect();
    let lines: Vec<Value> = (1..=600)
        .map(|number| line(number, json!({"checks": "failing", "failed": names})))
        .collect();
    assert_eq!(found(tray, &lines, 2).moved, 600);
    let shut: Vec<String> = (1..=1000).map(|each| format!("{SKIFF}/{each}")).collect();
    let mut asked = vec![TERN];
    asked.extend(shut.iter().map(String::as_str));

    let answer = asks_of(&shared, "changes", &asked, 0);

    let written = serde_json::to_string(&answer).expect("it is written").len() + 1;
    let Ok(Response::RoomSensed { lines, count, shut }) = answer else {
        panic!("an answer: {answer:?}");
    };
    let next = lines[0].to_string().len() + 64;
    assert_eq!(shut.len(), 1000, "each unit shut is named");
    assert!(
        written <= 1024 * 1024 && written + next > 1024 * 1024,
        "with them and its line's end the answer fits in 1 MiB and holds every line that \
         does, not {written} bytes"
    );
    let told_so_far = u64::try_from(lines.len()).expect("a count");
    assert_eq!(count, told_so_far + 1, "its count is its last line's");
    assert_eq!(
        told(&shared, &[TERN], count).0.len(),
        600 - lines.len(),
        "so asked on from there the rest is told"
    );
}

#[tokio::test]
async fn a_room_is_told_of_a_source_the_table_says_as_of_changes() {
    let (room, thread) = (
        "threads/harbour/rooms/C0123ABCD",
        "threads/harbour/rooms/C0123ABCD/1796497200.000200",
    );
    let dir = tempfile::tempdir().expect("a folder");
    let table = json!({"open": ["threads/harbour"], "sources": {"threads": {
        "units": [[["harbour"], ["rooms"], "id"], [["harbour"], ["rooms"], "id", "stamp"]],
        "fields": {"latest": "stamp", "replies": "count"},
    }}});
    let shared = asked_under(dir.path(), &table);
    let tray = &shared.sensing.tray;
    tray.stand(&one(&[room]), 1_000);
    let said = json!({"unit": thread, "fields": {"latest": "1796497260.000300", "replies": 2}});
    let taken = tray.found("threads", &[said], 2_000);
    assert_eq!(taken.map(|found| found.moved), Ok(1), "its line is held");

    let answer = asks_of(&shared, "threads", &[room], 0);

    let fields = json!({"latest": "1796497260.000300", "replies": "2"});
    let line = [json!({"unit": thread, "fields": fields, "ends": false})];
    assert!(
        matches!(&answer, Ok(Response::RoomSensed { lines, .. }) if lines[..] == line),
        "a unit of a source the table says is told as the file at rest says it: {answer:?}"
    );
    let why = refused(&shared, "threads", &[room, TERN]);
    assert!(
        why.contains("is no unit of threads"),
        "and a unit of another source asked beside it refuses the ask: {why}"
    );
}
