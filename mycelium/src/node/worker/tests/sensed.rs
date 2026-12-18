//! What cells sense, as a worker asks it through the worker socket: a
//! reader says what it found and a lane reads what its own cell was
//! told, only where the node's own start line opens it, every unit so
//! told marked as the lanes' account's word.

use std::io::BufRead as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::super::super::Given;
use super::super::super::tests::alone_with;
use super::reads::started;
use super::{Client, own_uid, said_starting, worker_within};
use crate::node::tests::{P4242, P4343, P4444, P5151};
use crate::store::memory::Memory;

mod at_fence;
mod found;
mod node;
mod said;
mod senseable;
mod stops;

/// A change of a repository the node's table opens to every cell, and
/// one more of it that no cell senses.
const TERN: &str = "changes/git.example/jsama/tern/12";
const UNSENSED: &str = "changes/git.example/jsama/tern/99";
/// A change of another repository open to every cell.
const SKIFF: &str = "changes/git.example/jsama/skiff/3";
/// A change of a repository open only to a cell in no fence.
const OSPREY: &str = "changes/git.example/jsama/osprey/5";

/// A room's node in `dir`: its table opens two repositories to every
/// cell and a third to one in no fence, it holds `5e551011`, which this process runs in where
/// `program` is its `4242`, started at a time the node can read, and
/// its worker socket takes and says what cells sense only where
/// `opens`, as its start line would.
pub(super) fn worker_machine(dir: &Path, program: Option<u32>, opens: bool) -> Given {
    let table = dir.join("senses.json");
    let open = [
        "changes/git.example/jsama/tern",
        "changes/git.example/jsama/skiff",
    ];
    let unfenced = ["changes/git.example/jsama/osprey"];
    let opens_to = json!({"open": open, "unfenced": unfenced});
    std::fs::write(&table, opens_to.to_string()).expect("the table is written");
    for (path, mode) in [(dir, 0o700), (&table, 0o600)] {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("it is shut");
    }
    let mut given = worker_within(dir, program);
    if let Some(worker) = &mut given.worker {
        worker.senses = opens;
    }
    given.senses = Some(table);
    given.receptors = Some(dir.join("receptors"));
    given.runs.declarers = vec![0, 65534, own_uid()];
    given.logs = dir.join("logs");
    given.hosts = dir.join("hosts");
    started(dir, 500);
    given
}

/// Says under `dir`, in the stand-ins a [`worker_machine`] there looks at, that
/// the pi `owner`, by its id and when it started, runs in no fence and
/// holds the log of `session` open: all a look needs to tell that
/// session unfenced.
fn runs_pi(dir: &Path, owner: (i32, u64), session: &str) {
    let (pid, ticks) = owner;
    crate::stand_in::no_process_has(pid);
    let process = dir.join("proc").join(pid.to_string());
    std::fs::create_dir_all(process.join("fd")).expect("its folder is made");
    let group = "0::/user.slice/user-1000.slice/user@1000.service/agents.slice/\
                 mycelium-pi-f3d9.scope\n";
    let zeros = "0 ".repeat(17);
    for (file, holds) in [
        ("status", "Name:\tpi\nPPid:\t1\n".to_owned()),
        ("cgroup", group.to_owned()),
        ("stat", format!("{pid} (pi) S 1 {zeros}{ticks} 0 0\n")),
        ("environ", "HOME=/home/jsama\0".to_owned()),
    ] {
        std::fs::write(process.join(file), holds).expect("it is written");
    }
    let logs = dir.join("logs").join("--home-jsama--");
    std::fs::create_dir_all(&logs).expect("pi's logs are made");
    let log = logs.join(format!("2026-11-15T12-00-00-000Z_{session}.jsonl"));
    let opens = format!("{{\"type\":\"session\",\"id\":\"{session}\"}}\n");
    std::fs::write(&log, opens).expect("its log is written");
    let log = std::fs::canonicalize(log).expect("its real path");
    std::os::unix::fs::symlink(log, process.join("fd").join("3")).expect("held open");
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
pub(super) fn covered(socket: &Path, units: usize) {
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
pub(super) fn lane(worker: &Path) -> Client {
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
    let (stop, node) = alone_with(
        &store,
        &socket,
        worker_machine(dir.path(), Some(P4242), false),
    );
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
async fn a_machines_reader_says_what_it_found_and_a_lane_reads_it_as_the_workers_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    // Another cell of the machine, which no lane here is.
    store.start_here("01a1", sensing("01a1", "4UHC5Q", &[SKIFF]), true);
    let worker = dir.path().join("worker").join("socket");
    let rests = dir.path().join("receptors").join("sensed.json");
    let (stop, node) = alone_with(
        &store,
        &socket,
        worker_machine(dir.path(), Some(P4242), true),
    );
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 2);
        let mut reader = Client::connect(&worker).patient(Duration::from_secs(20));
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
        assert!(reader.hung_up(), "and its connection ends");
        // A connection says no more than a few times what a node
        // holds, so no one of the account's keeps the node reading.
        let mut long = Client::connect(&worker).patient(Duration::from_secs(20));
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
        assert!(long.hung_up(), "and its connection ends");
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
        assert_eq!(
            records[0]["by"], "worker",
            "how the record stands is the worker account's word too: {read}"
        );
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
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
    let rested = std::fs::read_to_string(&rests).expect("the tray rests");
    assert!(
        rested.contains("\"lanes\":true"),
        "that lanes say into the tray rests with it: {rested}"
    );
}

// Which session a hold runs is that hold's own word, and so is the
// wake its presence names where a session writes its own. So a lane
// in a hold the node says no fence of reads only what any cell might:
// of a cell in no fence that names this lane's hold, the records of
// units open to every cell and none of one open to the unfenced alone.
// A cell of another hold, or of another machine, it reads nothing of,
// though an address is no secret.
#[tokio::test]
async fn a_lane_reads_only_its_holds_cell_and_what_every_cell_may() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let wake = |hold: &str| json!(crate::hold::wake(&dir.path().join("held"), hold));
    let mut unfenced = sensing("01c3", "8HOME1", &[TERN, OSPREY]);
    unfenced["owner"] = json!({"pid": P5151, "startTicks": 700});
    unfenced["wake"] = wake("5e551011");
    store.start_here("01c3", unfenced, true);
    let mut other = sensing("01a1", "4UHC5Q", &[SKIFF]);
    other["wake"] = wake("b0b0d1ce");
    store.start_here("01a1", other, true);
    let mut away = sensing("01d4", "9AWAY1", &[TERN]);
    away["wake"] = wake("5e551011");
    store.start_elsewhere("01d4", "osprey", away);
    // A cell of this hold that comes first, by the id it goes by for
    // want of an address, which no call is said with.
    let mut unshaped = sensing("01-b0", "two words", &[TERN]);
    unshaped["wake"] = wake("5e551011");
    store.start_here("01-b0", unshaped, true);
    let worker = dir.path().join("worker").join("socket");
    let given = worker_machine(dir.path(), Some(P4242), true);
    runs_pi(dir.path(), (P5151.cast_signed(), 700), "01c3");
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        // All three are in the cover, so the unfenced cell's sense of
        // what only it may be told was taken.
        covered(&socket, 3);
        let own = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "8HOME1"}}));
        let records = own["Ok"]["Sensed"].as_array().expect("its records");
        assert_eq!(records.len(), 2, "{own}");
        assert_eq!(records[0]["said"], TERN, "{own}");
        // The node says no fence of its hold, so it is told how many of
        // its cell's records it is kept from, and nothing of them.
        assert_eq!(records[1]["held_back"], 1, "{own}");
        assert!(records[1].get("seq").is_none(), "{own}");
        assert!(!own.to_string().contains("osprey"), "{own}");
        for cell in ["4UHC5Q", "9AWAY1"] {
            let anothers = Client::connect(&worker).ask(&json!({"Sensed": {"cell": cell}}));
            assert_eq!(
                anothers["Ok"]["Unheld"],
                "the hold that asks runs no cell that senses by that address: the same ask \
                 naming a cell it runs, `mycelium --realm work sensed --cell 8HOME1`, reads \
                 what that cell senses",
                "naming another's cell reads nothing, and it is told its own: {anothers}"
            );
            assert!(!anothers.to_string().contains("jsama"), "{anothers}");
        }
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// A hold whose only cell goes by its session's id, for want of an
// address, is told no call: that id is the presence's own word, and
// the letters it holds are no call's.
#[tokio::test]
async fn a_hold_whose_cells_go_by_no_address_is_told_no_call() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let mut unshaped = sensing("01-e5 `x`", "two words", &[TERN]);
    unshaped["wake"] = json!(crate::hold::wake(&dir.path().join("held"), "5e551011"));
    store.start_here("01-e5 `x`", unshaped, true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(
        &store,
        &socket,
        worker_machine(dir.path(), Some(P4242), true),
    );
    tokio::task::spawn_blocking(move || {
        covered(&socket, 1);
        let answer = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "4UHC5Q"}}));
        assert_eq!(
            answer["Ok"]["Unheld"],
            "the hold that asks runs no cell that senses by that address, and no cell it runs \
             goes by an address a call can carry, so no call here names one, nor is it the \
             person's to do by hand: tell your orchestrator, as a finding, that this hold's \
             cells go by no address",
            "{answer}"
        );
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// A tray lanes once said into stays theirs: the mark rests with what
// changes hold, so a node that starts again tells how a change stood
// as the worker account's word still, once it is said as it rested.
#[tokio::test]
async fn a_tray_lanes_said_into_marks_what_it_tells_after_its_node_starts_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_machine(dir.path(), Some(P4242), true);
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
        let said = json!({"Found": {"source": "changes", "lines": [line(TERN, "draft", "no")]}});
        let same = Client::connect(&worker).ask(&said)["Ok"]["Found"]["same"].clone();
        let read = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "7WRKR1"}}));
        let told = &read["Ok"]["Sensed"][0]["told"][0];
        assert_eq!(
            [&same, &told["unit"], &told["by"]],
            [&json!(1), &json!(TERN), &json!("worker")],
            "{read}"
        );
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// A lane waits as a cell does on the node's own socket: an ask held
// until a record of its own moves, or answered with none once its
// time passes; four a session at once; and let go as its asker hangs
// up, which is the one bound this road adds.
#[tokio::test]
async fn a_lane_waits_through_the_worker_socket_for_what_it_senses_to_move() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(
        &store,
        &socket,
        worker_machine(dir.path(), Some(P4242), true),
    );
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 1);
        let read = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "7WRKR1"}}));
        let seq = read["Ok"]["Sensed"][0]["seq"].as_u64().expect("a count");
        let wait = |within: u32| {
            json!({"SensedWithin": {"cell": "7WRKR1", "after": seq, "within": within}})
        };
        assert_eq!(
            Client::connect(&worker).ask(&wait(0)),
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
        let mut waiting: Vec<Client> = (0..4)
            .map(|_| {
                let mut one = Client::connect(&worker).patient(Duration::from_secs(20));
                one.say(&wait(60));
                one
            })
            .collect();
        // A fifth is refused once the four stand, which is how this
        // knows they do; asked before then it waits no time.
        let fifth_refused = |refused: bool| {
            let began = Instant::now();
            loop {
                let fifth = Client::connect(&worker).ask(&wait(0));
                let full = fifth["Err"]
                    .as_str()
                    .is_some_and(|why| why.contains("wait already"));
                if full == refused {
                    return;
                }
                assert!(
                    began.elapsed() < Duration::from_secs(20),
                    "a fifth wait was never answered {fifth} as one {refused} is"
                );
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        fifth_refused(true);
        // One whose asker hangs up is left, so a fifth is taken again.
        drop(waiting.pop());
        fifth_refused(false);
        let said = json!({"Found": {"source": "changes", "lines": [line(TERN, "draft", "no")]}});
        assert_eq!(
            Client::connect(&worker).ask(&said)["Ok"]["Found"]["moved"],
            1
        );
        for one in &mut waiting {
            let moved = one.next();
            let told = &moved["Ok"]["Sensed"][0]["told"][0];
            assert_eq!(
                [&told["unit"], &told["by"]],
                [&json!(TERN), &json!("worker")],
                "{moved}"
            );
        }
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
    let (stop, node) = alone_with(&store, &socket, worker_machine(dir.path(), None, true));
    tokio::task::spawn_blocking(move || {
        covered(&socket, 1);
        // A reader runs in no hold, and is taken all the same.
        let said = json!({"Found": {"source": "changes", "lines": [line(SKIFF, "draft", "no")]}});
        assert_eq!(
            Client::connect(&worker).ask(&said)["Ok"]["Found"]["moved"],
            1
        );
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

// A read is answered though its asker says no more: one that closes
// its side once it has asked, as a pipe's end does, left no wait, so
// its close is no hang-up to drop the answer for. That the answer is
// weighed before the close is the node's `biased;`, which no case
// here fails without: sixteen asks, each closed before the node took
// a turn, were all answered with it taken out, since the node sees a
// close only where its reactor turns between reading an ask and
// weighing it.
#[tokio::test]
async fn a_lane_that_asks_and_says_no_more_is_still_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(
        &store,
        &socket,
        worker_machine(dir.path(), Some(P4242), true),
    );
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 1);
        for _ in 0..4 {
            let mut asking = Client::connect(&worker).patient(Duration::from_secs(20));
            asking.say(&json!({"Sensed": {"cell": "7WRKR1"}}));
            asking
                .writing
                .shutdown(std::net::Shutdown::Write)
                .expect("its side closes");
            let mut answer = String::new();
            asking.lines.read_line(&mut answer).expect("it is read");
            assert!(
                answer.starts_with("{\"Ok\":{\"Sensed\":["),
                "it was answered {answer:?}"
            );
        }
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// The process that reads is the one that connected only where the node
// can tell when it started and it started then still: one whose start
// moved since it connected, or can't be read, is told from no other
// that took its number since, as the socket's other reads judge it.
#[tokio::test]
async fn a_process_whose_start_cant_be_read_reads_no_cells_tray() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(
        &store,
        &socket,
        worker_machine(dir.path(), Some(P4242), true),
    );
    let folder = dir.path().to_owned();
    let stat = folder
        .join("proc")
        .join(std::process::id().to_string())
        .join("stat");
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 1);
        let read = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "7WRKR1"}}));
        assert!(
            read["Ok"]["Sensed"].is_array(),
            "one whose start is read reads: {read}"
        );
        assert!(
            !read.to_string().contains("worker"),
            "unmarked, since no lane said into the tray: {read}"
        );
        // One connects, and is taken before a later asker is answered,
        // since the node takes its askers in turn; then its number is
        // another's, started later.
        let mut early = Client::connect(&worker).patient(Duration::from_secs(20));
        let _later = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "7WRKR1"}}));
        started(&folder, 600);
        let answer = early.ask(&json!({"Sensed": {"cell": "7WRKR1"}}));
        assert!(
            answer["Ok"]["Unheld"]
                .as_str()
                .is_some_and(|why| why.starts_with("the process that asked can't be told")),
            "one whose start moved was answered {answer}"
        );
        // One whose start can't be read is told so, not that its
        // number was taken, which nothing here saw.
        std::fs::remove_file(&stat).expect("its start is unsaid");
        for asked in [
            json!({"Sensed": {"cell": "7WRKR1"}}),
            json!({"SensedWithin": {"cell": "7WRKR1", "within": 30}}),
        ] {
            let answer = Client::connect(&worker).ask(&asked);
            assert!(
                answer["Ok"]["Unheld"]
                    .as_str()
                    .is_some_and(|why| why.starts_with("when the process that asked started can't")),
                "{asked} was answered {answer}"
            );
        }
    })
    .await
    .expect("the worker's side ran");
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

/// Has the node in `dir` hold `id` too, whose program is `pid`, and
/// its stand-in for `/proc` say this process runs below that program.
/// The node's memory of what it said this minute is the process's, not
/// a test's, so a test that counts a line said by a hold names one no
/// other test's node holds.
pub(super) fn held_alone_as(dir: &Path, id: &str, pid: u32) {
    let keeps = crate::hold::Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: dir.to_owned(),
        holder: std::process::id(),
        pid: crate::stand_in::stands_in(pid),
        parked: false,
        since: "2026-11-28T06:00:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let held = dir.join("held");
    let record = serde_json::to_vec(&keeps).expect("a record");
    std::fs::write(held.join(format!("{id}.json")), record).expect("the record is written");
    std::fs::write(held.join(format!("{id}.sock")), "").expect("its socket stands");
    let own = dir.join("proc").join(std::process::id().to_string());
    std::fs::write(own.join("status"), format!("Name:\tpi\nPPid:\t{pid}\n"))
        .expect("its status is written");
}

// A read a hold is refused is said on the node's log, by the hold the
// kernel names and never by a word of the ask: the address and the
// count asked are the asker's own text, so no line holds either. What
// the line does say is the node's own: whether a cell that senses
// here goes by the address, which tells a lane asking after another's
// cell from one asking before its own stands. Each is said once a
// minute, however often it is asked.
#[tokio::test]
async fn a_hold_refused_a_cells_tray_is_said_once_by_its_hold_and_not_its_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let mut anothers = sensing("01a1", "4UHC5Q", &[SKIFF]);
    anothers["wake"] = json!(crate::hold::wake(&dir.path().join("held"), "b0b0d1ce"));
    store.start_here("01a1", anothers, true);
    let worker = dir.path().join("worker").join("socket");
    let given = worker_machine(dir.path(), None, true);
    held_alone_as(dir.path(), "4ef05ed1", P4444);
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        covered(&socket, 1);
        for asked in [
            json!({"Sensed": {"cell": "N0SUCH1", "after": 918_273_645}}),
            json!({"SensedWithin": {"cell": "N0SUCH1", "after": 918_273_645, "within": 30}}),
            json!({"Sensed": {"cell": "4UHC5Q", "after": 918_273_645}}),
            json!({"Sensed": {"cell": "4UHC5Q"}}),
        ] {
            let answer = Client::connect(&worker).ask(&asked);
            assert_eq!(
                answer["Ok"]["Unheld"],
                "the hold that asks runs no cell that senses by that address, and it runs none \
                 that senses here, so no read through it works, nor is it the person's to do by \
                 hand: tell your orchestrator, as a finding, that this hold runs no cell that \
                 senses",
                "{asked} was answered {answer}"
            );
        }
    })
    .await
    .expect("the worker's side ran");
    let refused = said_starting("4ef05ed1, held here, was refused what a cell");
    assert_eq!(
        refused,
        [
            "4ef05ed1, held here, was refused what a cell senses by an address no cell here \
             senses by",
            "4ef05ed1, held here, was refused what a cell here senses that it isn't known to run",
        ],
        "each said once, in the order asked"
    );
    let said = crate::lines::said();
    assert!(
        !(said.iter()).any(|line| line.contains("N0SUCH1") || line.contains("918273645")),
        "no line holds what the ask said: {said:?}"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// A process the node can name no one hold for is refused too, and that
// is said as the worker account's, with why. No hold tells this line
// from another test's, so it is counted here only because no other
// test's process runs in two holds.
#[tokio::test]
async fn a_process_in_two_holds_refused_a_cells_tray_is_said_as_the_worker_accounts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(
        &store,
        &socket,
        worker_machine(dir.path(), Some(P4242), true),
    );
    // The program of 5e551011 runs below that of b0b0d1ce, so this
    // process runs in both.
    let program = dir.path().join("proc").join(P4242.to_string());
    std::fs::create_dir_all(&program).expect("its folder is made");
    std::fs::write(
        program.join("status"),
        format!("Name:\tpi\nPPid:\t{P4343}\n"),
    )
    .expect("it is written");
    tokio::task::spawn_blocking(move || {
        let answer = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "N0SUCH2"}}));
        assert!(
            answer["Ok"]["Unheld"]
                .as_str()
                .is_some_and(|why| why.contains("runs in more than one hold here")),
            "it was answered {answer}"
        );
    })
    .await
    .expect("the worker's side ran");
    assert_eq!(
        said_starting("a process of the worker's account was refused what a cell senses"),
        [
            "a process of the worker's account was refused what a cell senses: this process runs \
          in more than one hold here"
        ],
    );
    let said = crate::lines::said();
    assert!(
        !said.iter().any(|line| line.contains("N0SUCH2")),
        "no line holds what the ask said: {said:?}"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}
