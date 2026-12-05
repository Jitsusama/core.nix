//! What cells sense, as a room asks it through the worker socket: a
//! reader says what it found and a lane reads what its own cell was
//! told, only where the node's own start line opens it, every unit so
//! told marked as the lanes' account's word.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::super::Given;
use super::super::super::tests::alone_with;
use super::{Client, own_uid, worker_within};
use crate::store::memory::Memory;

/// A change of a repository the node's table opens to every cell, and
/// one more of it that no cell senses.
const TERN: &str = "changes/git.example/jsama/tern/12";
const UNSENSED: &str = "changes/git.example/jsama/tern/99";
/// A change of another repository open to every cell.
const SKIFF: &str = "changes/git.example/jsama/skiff/3";

/// A room's node in `dir`: its table opens both repositories to every
/// cell, it holds `5e551011`, which this process runs in where
/// `program` is its `4242`, and its worker socket takes and says what
/// cells sense only where `opens`, as its start line would.
fn room(dir: &Path, program: Option<u32>, opens: bool) -> Given {
    let table = dir.join("senses.json");
    let open = [
        "changes/git.example/jsama/tern",
        "changes/git.example/jsama/skiff",
    ];
    std::fs::write(&table, json!({"open": open}).to_string()).expect("the table is written");
    for (path, mode) in [(dir, 0o700), (&table, 0o600)] {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("it is shut");
    }
    let mut given = worker_within(dir, program);
    if let Some(worker) = &mut given.worker {
        worker.says_wanted = opens;
    }
    given.senses = Some(table);
    given.receptors = Some(dir.join("receptors"));
    given.runs.declarers = vec![0, 65534, own_uid()];
    given
}

/// The presence of the cell at `address`, kept as `session`, that
/// senses each of `said`.
fn sensing(session: &str, address: &str, said: &[&str]) -> Value {
    let wanting: Vec<Value> = said
        .iter()
        .enumerate()
        .map(|(at, said)| json!({"id": format!("sense@{at}"), "kind": "sense", "since": "0", "said": said}))
        .collect();
    let mut presence = super::presence(session, address);
    presence["wanting"] = json!(wanting);
    presence
}

/// Waits until the node on `socket` holds `units` changes in its
/// cover, as its own socket says it.
fn covered(socket: &Path, units: usize) {
    let began = Instant::now();
    loop {
        let held = crate::sense::wanted(socket, "changes", Duration::from_secs(4));
        if held.is_ok_and(|held| held.len() == units) {
            return;
        }
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "the node never held the cover"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// What a reader says a change holds: a line of `unit` whose `field`
/// holds `value`.
fn line(unit: &str, field: &str, value: &str) -> Value {
    json!({"unit": unit, "fields": {field: value}})
}

/// The lane `01b2`, present through `worker` as the cell `7WRKR1`
/// that senses [`TERN`]; held open for as long as it is kept.
fn lane(worker: &Path) -> Client {
    let mut present = Client::connect(worker);
    let said = json!({"Presence": {"presence": sensing("01b2", "7WRKR1", &[TERN])}});
    assert_eq!(present.ask(&said), json!({"Ok": "Present"}));
    present
}

// HBZALA's gate for the room road (a0bb7772): one word on the node's
// start line opens the worker socket to what cells sense, and a home
// node, started without it, refuses all three asks whatever is said.
#[tokio::test]
async fn a_node_not_started_to_takes_and_says_nothing_of_what_cells_sense() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, room(dir.path(), Some(4242), false));
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 1);
        for asked in [
            json!({"Found": {"source": "changes", "lines": [line(TERN, "draft", "no")]}}),
            json!({"Sensed": {"cell": "7WRKR1"}}),
            json!({"SensedWithin": {"cell": "7WRKR1", "within": 1}}),
            json!({"Sensed": {"cell": "7WRKR1", "senses": true}}),
        ] {
            let answer = Client::connect(&worker).ask(&asked);
            let refused = answer["Err"].as_str().unwrap_or_default();
            assert!(
                refused.contains("wasn't started to take or say what its cells sense"),
                "{asked} was answered {answer}"
            );
            assert!(!answer.to_string().contains("jsama"), "{answer}");
        }
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// The road itself: what a reader that runs as the lanes' account found
// is taken as any saying is, of the one source and the cover alone,
// and the lane whose hold runs the cell reads it, each unit told
// marked as the worker account's word, which any lane's may be.
#[tokio::test]
async fn a_rooms_reader_says_what_it_found_and_a_lane_reads_it_as_the_workers_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    // Another cell of the machine, which no lane here is.
    store.start_here("01a1", sensing("01a1", "4UHC5Q", &[SKIFF]), true);
    let worker = dir.path().join("worker").join("socket");
    let rests = dir.path().join("receptors").join("sensed.json");
    let (stop, node) = alone_with(&store, &socket, room(dir.path(), Some(4242), true));
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 2);
        let mut reader = Client::connect(&worker);
        let lines = [
            line(TERN, "draft", "no"),
            line(SKIFF, "draft", "yes"),
            line(UNSENSED, "draft", "no"),
            line(TERN, "nonsense", "x"),
        ];
        let found = reader.ask(&json!({"Found": {"source": "changes", "lines": lines}}));
        let counted = &found["Ok"]["Found"];
        assert_eq!(
            [&counted["moved"], &counted["unwanted"], &counted["refused"]],
            [&json!(2), &json!(1), &json!(1)],
            "the cover's units are kept, one outside it isn't, a field that is none of \
             the source's is refused: {found}"
        );
        let again = json!({"Found": {"source": "changes", "lines": [line(TERN, "draft", "no")]}});
        assert_eq!(
            reader.ask(&again)["Ok"]["Found"]["same"],
            1,
            "a saying after the first, on the one connection"
        );
        let after = reader.ask(&json!({"Wanted": {}}));
        assert!(
            after["Err"]
                .as_str()
                .is_some_and(|why| why.contains("only what was found")),
            "{after}"
        );
        // A connection says no more than a few times what a node
        // holds, so no one of the account's keeps the node reading.
        let mut long = Client::connect(&worker);
        for _ in 0..8 {
            assert_eq!(long.ask(&again)["Ok"]["Found"]["same"], 1);
        }
        let ninth = long.ask(&again);
        assert!(
            ninth["Err"]
                .as_str()
                .is_some_and(|why| why.contains("8 sayings")),
            "{ninth}"
        );
        let other = json!({"Found": {"source": "issues", "lines": []}});
        let other = Client::connect(&worker).ask(&other);
        assert!(
            other["Err"]
                .as_str()
                .is_some_and(|why| why.contains("changes alone")),
            "{other}"
        );

        let read = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "7WRKR1"}}));
        let records = read["Ok"]["Sensed"].as_array().expect("its records");
        assert_eq!(records.len(), 1, "its own sense's record alone: {read}");
        let told = records[0]["told"].as_array().expect("what it was told");
        assert_eq!(told.len(), 1, "{read}");
        assert_eq!(
            [
                &told[0]["unit"],
                &told[0]["fields"]["draft"],
                &told[0]["by"]
            ],
            [&json!(TERN), &json!("no"), &json!("worker")],
            "what the reader said, marked as the worker account's word"
        );
        let seq = records[0]["seq"].as_u64().expect("a count");
        let since = json!({"Sensed": {"cell": "7WRKR1", "after": seq}});
        assert_eq!(
            Client::connect(&worker).ask(&since),
            json!({"Ok": {"Sensed": []}}),
            "and nothing that hasn't moved since the count it read"
        );
        let anothers = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "4UHC5Q"}}));
        assert!(
            anothers["Ok"]["Unheld"]
                .as_str()
                .is_some_and(|why| why.contains("runs no cell that senses by that address")),
            "an address is no secret, so naming another cell's reads nothing: {anothers}"
        );
        assert!(!anothers.to_string().contains("skiff"), "{anothers}");
        let rested = std::fs::read_to_string(&rests).expect("the tray rests");
        assert!(
            rested.contains("\"lanes\":true"),
            "that lanes say into the tray rests with it: {rested}"
        );
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// A tray lanes once said into stays theirs: the mark rests with what
// changes hold, so a node that starts again tells how a change stood
// as the worker account's word still, though nothing was said since.
#[tokio::test]
async fn a_tray_lanes_said_into_marks_what_it_tells_after_its_node_starts_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = room(dir.path(), Some(4242), true);
    let receptors = dir.path().join("receptors");
    std::fs::create_dir(&receptors).expect("the receptors' folder is made");
    let now = jiff::Timestamp::now().as_millisecond();
    let unit = json!({"unit": TERN, "fields": {"draft": "no"}, "ends": false, "said": now});
    let rested = json!({"seq": 7, "units": [unit], "lanes": true});
    std::fs::write(receptors.join("sensed.json"), rested.to_string()).expect("it rests");
    for path in [&receptors, &receptors.join("sensed.json")] {
        let mode = if path.is_dir() { 0o700 } else { 0o600 };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("it is shut");
    }
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 1);
        let read = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "7WRKR1"}}));
        let told = &read["Ok"]["Sensed"][0]["told"][0];
        assert_eq!(
            [&told["unit"], &told["by"]],
            [&json!(TERN), &json!("worker")],
            "{read}"
        );
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// A lane waits as a cell does on the node's own socket: one ask held
// until a record of its own moves, or answered with none once its
// time passes.
#[tokio::test]
async fn a_lane_waits_through_the_worker_socket_for_what_it_senses_to_move() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, room(dir.path(), Some(4242), true));
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 1);
        let read = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "7WRKR1"}}));
        let seq = read["Ok"]["Sensed"][0]["seq"].as_u64().expect("a count");
        let quiet = json!({"SensedWithin": {"cell": "7WRKR1", "after": seq, "within": 1}});
        assert_eq!(
            Client::connect(&worker).ask(&quiet),
            json!({"Ok": {"Sensed": []}}),
            "a wait that nothing moved in"
        );
        let unbounded = json!({"SensedWithin": {"cell": "7WRKR1", "after": seq}});
        let unbounded = Client::connect(&worker).ask(&unbounded);
        assert!(
            unbounded["Err"]
                .as_str()
                .is_some_and(|why| why.contains("how long")),
            "{unbounded}"
        );
        let mut waiting = Client::connect(&worker).patient(Duration::from_secs(20));
        waiting.say(&json!({"SensedWithin": {"cell": "7WRKR1", "after": seq, "within": 60}}));
        // Said once the wait stands, or it is answered at once all the same.
        std::thread::sleep(Duration::from_millis(200));
        let said = json!({"Found": {"source": "changes", "lines": [line(TERN, "draft", "no")]}});
        assert_eq!(
            Client::connect(&worker).ask(&said)["Ok"]["Found"]["moved"],
            1
        );
        let moved = waiting.next();
        let told = &moved["Ok"]["Sensed"][0]["told"][0];
        assert_eq!(
            [&told["unit"], &told["by"]],
            [&json!(TERN), &json!("worker")],
            "{moved}"
        );
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// Who reads is the kernel's word and the node's own record of its
// holds, never the ask's. The hold that counts is the one kept here
// whose program the asking process runs below, whatever fence it was
// started in, since a read steers nothing: so a process of the lanes'
// account that runs in no hold here, as the reader itself does, reads
// no cell's tray.
#[tokio::test]
async fn a_process_in_no_hold_reads_no_cells_tray_through_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    store.start_here("01a1", sensing("01a1", "4UHC5Q", &[SKIFF]), true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, room(dir.path(), None, true));
    tokio::task::spawn_blocking(move || {
        covered(&socket, 1);
        for asked in [
            json!({"Sensed": {"cell": "4UHC5Q"}}),
            json!({"SensedWithin": {"cell": "4UHC5Q", "within": 30}}),
        ] {
            let answer = Client::connect(&worker).ask(&asked);
            assert!(
                answer["Ok"]["Unheld"]
                    .as_str()
                    .is_some_and(|why| why.contains("runs in no hold")),
                "{asked} was answered {answer}"
            );
            assert!(!answer.to_string().contains("skiff"), "{answer}");
        }
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}
