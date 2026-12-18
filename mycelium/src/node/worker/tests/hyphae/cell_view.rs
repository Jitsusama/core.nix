//! How cells stand, read through the worker socket by a session in a
//! hold, as any read of the realm is: a worker's node answers itself for
//! its own machine's cells, in the view's fields alone, and asks the
//! machine it hangs from, alone, for any other. Whether a cell still holds
//! a process is said only of a hold the node keeps, never of a number a
//! session says.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};

use super::super::far::{asking, dialled, handed, hanging, read_of, said};
use super::super::presence;
use super::super::reads::worker_below;
use super::answered;
use crate::node::tests::P4242;
use crate::node::{Shared, document};
use crate::stand_in::pid;
use crate::store::Store;
use crate::store::memory::Memory;

/// Skiff as a room that hangs from no machine: the asking process in
/// hold 5e551011, which its node started in the fence `said` names.
fn worker_machine(dir: &Path) -> Shared<Memory> {
    worker_below(dir, Some("\"fence\""), Some(P4242))
}

/// The ask for how each cell of `machine` stands.
fn cells_of(machine: &str) -> Value {
    json!({"Hyphae": {"quest": machine, "document": "cells"}})
}

/// The ask for how the cell known by `name` stands.
fn cell(name: &str) -> Value {
    json!({"Hyphae": {"quest": name, "document": "cell"}})
}

/// The cells `answer` says, and whether it says there were more.
fn said_of(answer: &Value) -> (&Value, &Value) {
    let view = &answer["Ok"]["Hypha"]["document"]["Cells"];
    (&view["cells"], &view["more"])
}

/// The ids of the cells `answer` says, in its order.
fn ids(answer: &Value) -> Vec<&str> {
    (said_of(answer).0.as_array().into_iter().flatten())
        .filter_map(|cell| cell["id"].as_str())
        .collect()
}

/// Has `machine`'s node hold a session `id` of its own machine at
/// `address`, saying `more` of itself.
fn living(machine: &Shared<Memory>, (id, address): (&str, &str), more: &Value) {
    let mut body = presence(id, address);
    for (key, said) in more.as_object().into_iter().flatten() {
        body[key] = said.clone();
    }
    machine.store.start_here(id, body, true);
}

/// What a presence says to be found in the hold `held`: the wake
/// file its holder gave it.
fn woken_by(held: &str) -> Value {
    json!({"wake": format!("/run/held/{held}.wake")})
}

/// Has `machine`'s node keep a hold `id` whose holder is this process
/// and whose program is process `program`, parked where that is 0,
/// started as `command`.
fn holds(machine: &Shared<Memory>, id: &str, program: u32, command: &[&str]) {
    let keeps = crate::hold::Held {
        id: id.to_owned(),
        command: command.iter().map(|word| (*word).to_owned()).collect(),
        folder: "/".into(),
        holder: std::process::id(),
        pid: program,
        parked: program == 0,
        since: "2026-12-07T00:00:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&keeps).expect("a record");
    fs::write(machine.held.join(format!("{id}.json")), record).expect("its record");
    fs::write(machine.held.join(format!("{id}.sock")), "").expect("its socket stands");
}

/// Has the stand-in for `/proc` under `dir` say process `pid` is a
/// child of `parent` holding `kib` kibibytes resident.
fn runs(dir: &Path, pid: u32, parent: u32, kib: u64) {
    let process = dir.join("proc").join(pid.to_string());
    fs::create_dir_all(&process).expect("its folder");
    let status = format!("Name:\tpi\nPPid:\t{parent}\nVmRSS:\t  {kib} kB\n");
    fs::write(process.join("status"), status).expect("its status");
}

/// The stand-in pid the `nth` past all the kernel gives.
fn nth(nth: i32) -> u32 {
    pid(nth).cast_unsigned()
}

// KP0L6A's de799426, 7 December 2026: a room's ledger called a cell
// dormant that had run a turn minutes before, since no room reads a
// far cell's last turn, its process or its memory. The view says
// those and nothing a cell's own files hold.
#[tokio::test]
async fn a_machines_node_says_how_its_own_cells_stand_in_the_views_fields_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path());
    let long = "t".repeat(200);
    let rich = json!({
        "addresses": ["7WRKR1", "not an address, it says", "7WRKR1"],
        "title": format!("Teach\u{1b} kestrel\nto hover {long}"),
        "worksOn": "what it tells its peers",
        "cwd": "/home/kestrel/secret",
        "busy": true,
        "since": "2026-12-07T00:59:00+00:00",
        "usage": {"turns": {"last": {"at": "2026-12-07T00:58:30+00:00"}}},
    });
    living(&machine, ("03c3", "7WRKR1"), &rich);
    // An id as a harness mints one, with times that are none.
    let minted = "019a2b3c-4d5e-7f60-8a9b-0c1d2e3f4a5b";
    let untimed = json!({"since": "yesterday", "usage": {"turns": {"last": {"at": 5}}}});
    living(&machine, (minted, "7WRKR2"), &untimed);
    machine.read_sessions();
    let view = answered(&machine, cells_of("skiff")).await;
    let hypha = &view["Ok"]["Hypha"];
    assert_eq!(
        (&hypha["record"], hypha.get("from")),
        (&Value::Null, None),
        "it is of no quest, and this node's own answer: {view}"
    );
    assert_eq!(hypha["document"]["Cells"]["machine"], json!("skiff"));
    assert_eq!(
        ids(&view),
        [minted, "01a1", "01b2", "03c3"],
        "each of skiff's, and none of tern's"
    );
    let untimed = &said_of(&view).0[0];
    assert_eq!(
        (&untimed["since"], &untimed["last_turn"]),
        (&Value::Null, &Value::Null),
        "a time that is none is unsaid, never passed on as written"
    );
    let rich = &said_of(&view).0[3];
    let title = rich["title"].as_str().expect("a title");
    assert!(
        title.chars().count() == 120 && !title.contains(['\u{1b}', '\n']),
        "its title is on one line and cut as a stub's is: {title:?}"
    );
    assert_eq!(
        rich,
        &json!({
            "id": "03c3",
            "addresses": ["7WRKR1"],
            "machine": "skiff",
            "state": "busy",
            "since": "2026-12-07T00:59:00Z",
            "last_turn": "2026-12-07T00:58:30Z",
            "title": title,
            "process": null,
            "memory": null,
        }),
        "nothing of its quest, its working line or its folder, and each time as read"
    );
    assert_eq!(said_of(&view).1, &json!(false));
    // One cell is asked for by its id or an address of its, whatever
    // the address's case; a machine's name is no cell's.
    for name in ["03c3", "7WRKR1", "7wrkr1"] {
        let one = answered(&machine, cell(name)).await;
        assert_eq!(ids(&one), ["03c3"], "{name}: {one}");
    }
    assert_eq!(
        answered(&machine, cell("skiff")).await,
        json!({"Err": "skiff's node holds no session by that id or address"}),
    );
    // A name that could be none's is refused before anything is read.
    assert_eq!(
        answered(&machine, cells_of("no machine/..")).await,
        json!({"Err": "no machine is named so"}),
    );
    assert_eq!(
        answered(&machine, cell("7WRKR1 and more")).await,
        json!({"Err": "no cell goes by an id or an address so"}),
    );
    // A machine this node holds no session of has no cells here.
    let none = answered(&machine, cells_of("wren")).await;
    assert_eq!(said_of(&none), (&json!([]), &json!(false)), "{none}");
}

// A session writes its own presence, so nothing shaped like a token
// rides in a name, those that run are said before those ended, and
// an answer holds 256 at most.
#[tokio::test]
async fn cells_are_said_running_first_each_name_plain_and_256_at_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path());
    let keyed = format!("kes_{}", "a1B2c3".repeat(6));
    living(&machine, (&keyed, "7WRKR1"), &json!({}));
    let titled = json!({"title": format!("the key is {keyed}")});
    living(&machine, ("03c3", "7WRKR2"), &titled);
    living(&machine, ("00a0", "7WRKR3"), &json!({"state": "parked"}));
    machine.read_sessions();
    let view = answered(&machine, cells_of("skiff")).await;
    assert_eq!(
        ids(&view),
        ["01a1", "01b2", "03c3", "00a0"],
        "one whose id is shaped like a token is no row, and the ended go last"
    );
    assert_eq!(
        said_of(&view).0[2]["title"],
        Value::Null,
        "a title shaped like one is unsaid"
    );
    for extra in 0..254 {
        let id = format!("1{extra:03}");
        living(&machine, (&id, "7WRKR4"), &json!({}));
    }
    machine.read_sessions();
    let view = answered(&machine, cells_of("skiff")).await;
    let (cells, more) = said_of(&view);
    assert_eq!(cells.as_array().map(Vec::len), Some(256));
    assert!(
        more == &json!(true) && !ids(&view).contains(&"00a0"),
        "past the most it says only that there were more, and the ended go first"
    );
}

// HBZALA's 07288f47, 7 December 2026: a session that names any
// process in its presence must not have the node read the kernel for
// it, which would tell a fenced session whether a process it can't
// see exists and how large it is. Only a hold's own program counts,
// where the kernel calls it the holder's child.
#[tokio::test]
async fn a_process_is_said_only_of_a_holds_program_the_kernel_calls_its_holders_child() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path());
    let holder = std::process::id();
    // 5e551011's program and two below it, and one of no hold.
    runs(dir.path(), P4242, holder, 2048);
    runs(dir.path(), nth(5001), P4242, 1024);
    runs(dir.path(), nth(5002), nth(5001), 512);
    runs(dir.path(), nth(6000), 1, 9999);
    // A hold whose program the kernel gives another parent, one
    // parked, one whose program is gone, and one that joins a host's.
    holds(&machine, "a0000002", nth(5200), &["pi"]);
    runs(dir.path(), nth(5200), nth(999), 4096);
    holds(&machine, "a0000003", 0, &["pi"]);
    holds(&machine, "a0000004", nth(5300), &["pi"]);
    let joins = ["mycelium", "attach", "--session", "hosted"];
    holds(&machine, "a0000006", nth(5600), &joins);

    living(&machine, ("held", "7WRKR1"), &woken_by("5e551011"));
    let says = json!({"owner": {"pid": nth(6000)}});
    living(&machine, ("says", "7WRKR2"), &says);
    living(&machine, ("anothers", "7WRKR3"), &woken_by("a0000002"));
    let parked = json!({"wake": "/run/held/a0000003.wake", "state": "parked"});
    living(&machine, ("parked", "7WRKR4"), &parked);
    living(&machine, ("gone", "7WRKR5"), &woken_by("a0000004"));
    living(&machine, ("one", "7WRKR6"), &woken_by("b0b0d1ce"));
    living(&machine, ("other", "7WRKR7"), &woken_by("b0b0d1ce"));
    let hosted = json!({"hosted": {"host": "pi-host", "conversation": "c1"}});
    living(&machine, ("hosted", "7WRKR8"), &hosted);
    living(&machine, ("unkept", "7WRKR9"), &woken_by("a0000009"));
    machine.read_sessions();

    let view = answered(&machine, cells_of("skiff")).await;
    let stands = |id: &str| {
        let cells = said_of(&view).0.as_array().expect("its cells");
        let cell = (cells.iter()).find(|cell| cell["id"] == json!(id));
        let cell = cell.unwrap_or_else(|| panic!("{id} is said: {view}"));
        (cell["process"].clone(), cell["memory"].clone())
    };
    let unsaid = (Value::Null, Value::Null);
    assert_eq!(
        stands("held"),
        (json!(true), json!((2048 + 1024 + 512) * 1024)),
        "a hold's program and all below it, added up"
    );
    assert_eq!(stands("says"), unsaid, "a number no hold keeps is no one's");
    assert_eq!(
        stands("anothers"),
        unsaid,
        "a number the kernel gives another parent is another's"
    );
    assert_eq!(stands("parked"), (json!(false), Value::Null));
    assert_eq!(stands("gone"), (json!(false), Value::Null));
    assert_eq!(
        stands("one"),
        unsaid,
        "two found in one hold are each unsaid"
    );
    assert_eq!(stands("other"), unsaid);
    assert_eq!(stands("hosted"), unsaid, "a host's process is no session's");
    assert_eq!(
        stands("unkept"),
        unsaid,
        "a hold not kept here says nothing"
    );
    // Asked for alone, one of two found in a hold is unsaid still.
    let one = answered(&machine, cell("one")).await;
    let row = &said_of(&one).0[0];
    assert_eq!((&row["process"], &row["memory"]), (&unsaid.0, &unsaid.1));

    // A session chooses how many processes it starts, so past the
    // most the kernel may list none is added up: the process is said
    // and its memory isn't, which is never a nought.
    for extra in 0..8192 {
        let process = dir
            .path()
            .join("proc")
            .join(nth(10_000 + extra).to_string());
        fs::create_dir_all(process).expect("its folder");
    }
    let view = answered(&machine, cell("held")).await;
    let row = &said_of(&view).0[0];
    assert_eq!(
        (&row["process"], &row["memory"]),
        (&json!(true), &Value::Null),
        "{view}"
    );
}

// A worker hears of most of the realm's sessions only as stubs, which are
// no rows: the machine it hangs from holds each one's own word.
#[tokio::test]
async fn a_worker_machine_asks_the_machine_it_hangs_from_alone_for_any_cell_but_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&machine, &carry).await;

    let mut read = asking(&machine, cells_of("kestrel"));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Hypha": {
            "quest": "kestrel", "document": "cells", "by": "the worker's session in 5e551011",
        }}}),
        "the view's word, of the machine named"
    );
    let cells = json!({"machine": "osprey", "more": false, "cells": [{
        "id": "0k01", "addresses": ["KESTRL"], "machine": "kestrel", "state": "idle",
        "since": null, "last_turn": "2026-12-07T00:21:00Z", "title": null,
        "process": null, "memory": null,
    }]});
    let answer = json!({"Ok": {"Hypha": {"record": null, "document": {"Cells": cells}}}});
    said(&mut writing, &json!({"ask": 0, "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &answer),
        "read as osprey said it, and said to be osprey's"
    );

    // One cell this machine holds none of is asked of osprey too.
    let mut read = asking(&machine, cell("KESTRL"));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(asked["asked"]["Hypha"]["document"], json!("cell"));
    let refusal = json!({"Err": "osprey's node holds no session by that id or address"});
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": refusal}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": "the view of a cell is asked of osprey, the machine this node hangs \
                       from, which holds each session's own word: osprey's node holds no \
                       session by that id or address"}),
        "what osprey refuses is said as what came of asking it"
    );

    // Only a cell's view beside no record is taken for the word: not
    // a view beside a quest's record, a quest's open view, or a kind
    // this build doesn't read.
    let beside = json!({"record": {"id": "kestrel"}, "document": {"Cells": {"machine": "osprey"}}});
    let open = json!({"record": null, "document": {"Open": {"home": true}}});
    let later = json!({"record": null, "document": "Otherwise"});
    for other in [beside, open, later] {
        let mut read = asking(&machine, cells_of("kestrel"));
        let asked = handed(&mut lines, &mut read).await;
        let answer = json!({"Ok": {"Hypha": other}});
        said(&mut writing, &json!({"ask": asked["ask"], "reply": answer})).await;
        assert_eq!(
            read.await.expect("the reader's run"),
            json!({"Err": "the view of a machine's cells is asked of osprey, the machine this \
                           node hangs from, which holds each session's own word: osprey \
                           answered no view of a cell that this machine's link reads"}),
            "{answer}"
        );
    }

    // Its own machine's cells it answers itself, since only it can
    // say whether one still holds a process: osprey is asked nothing.
    let own = answered(&machine, cells_of("skiff")).await;
    assert_eq!(ids(&own), ["01a1", "01b2"], "{own}");
    assert_eq!(own["Ok"]["Hypha"].get("from"), None);
    let own = answered(&machine, cell("OTHER1")).await;
    assert_eq!(ids(&own), ["01b2"], "{own}");
}

// A view is read as every read of the realm is: a strict hold reads
// none, nor does a process in no hold.
#[tokio::test]
async fn a_strict_hold_and_a_process_in_no_hold_read_no_cells_and_a_fenced_one_does() {
    let strict = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(strict.path(), Some("\"strict\""), Some(P4242));
    let refused = answered(&machine, cells_of("skiff")).await;
    assert!(
        (refused["Err"].as_str()).is_some_and(|why| why.contains("runs in the strict fence")),
        "a strict hold reads no cells: {refused}"
    );
    let none = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(none.path(), Some("\"fence\""), None);
    assert_eq!(
        answered(&machine, cells_of("skiff")).await,
        json!({"Err": "this process runs in no hold here"}),
    );
    let fenced = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(fenced.path(), Some("\"fence\""), Some(P4242));
    let view = answered(&machine, cells_of("skiff")).await;
    assert_eq!(ids(&view), ["01a1", "01b2"], "{view}");
}

// Council 000048, 7 December 2026: a session that said a hold joined
// it to a window, with no host named, was found in that hold alone
// and told its program's memory; and one that ended, its presence
// still naming the hold, blanked the session that runs there now.
#[tokio::test]
async fn a_hold_says_only_the_one_session_that_runs_in_it_and_none_a_host_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path());
    let holder = std::process::id();
    // A hold that joins a host's conversation to a window, which a
    // session says is its own, naming no host.
    let joins = ["mycelium", "attach", "--session", "c7"];
    holds(&machine, "a0000007", nth(5700), &joins);
    runs(dir.path(), nth(5700), holder, 100);
    let sly = json!({"hosted": {"conversation": "c7"}});
    living(&machine, ("sly", "7WRKR1"), &sly);
    // A hold whose first session ended and whose next runs.
    holds(&machine, "a0000008", nth(5800), &["pi"]);
    runs(dir.path(), nth(5800), holder, 300);
    let ended = json!({"wake": "/run/held/a0000008.wake", "state": "parked"});
    living(&machine, ("before", "7WRKR2"), &ended);
    living(&machine, ("now", "7WRKR3"), &woken_by("a0000008"));
    // A session of another machine that says a hold kept here.
    let mut far = presence("far", "7WRKR4");
    far["heldAs"] = json!("5e551011");
    (machine.store.put_presence("far", "tern", &far)).expect("a session it hears of");
    runs(dir.path(), P4242, holder, 2048);
    living(&machine, ("held", "7WRKR5"), &woken_by("5e551011"));
    machine.read_sessions();

    let stands = |view: &Value, id: &str| {
        let cells = said_of(view).0.as_array().expect("its cells");
        let cell = (cells.iter()).find(|cell| cell["id"] == json!(id));
        let cell = cell.unwrap_or_else(|| panic!("{id} is said: {view}"));
        (cell["process"].clone(), cell["memory"].clone())
    };
    let unsaid = (Value::Null, Value::Null);
    let view = answered(&machine, cells_of("skiff")).await;
    assert_eq!(
        stands(&view, "sly"),
        unsaid,
        "one that says it is hosted is told nothing of the hold it joins"
    );
    assert_eq!(
        stands(&view, "now"),
        (json!(true), json!(300 * 1024)),
        "the one that runs in a hold is said, whatever ended there before"
    );
    assert_eq!(stands(&view, "before"), unsaid);
    // The asking process stands below 5e551011's program here, and
    // the two other programs below it as their holder.
    assert_eq!(
        stands(&view, "held"),
        (json!(true), json!((2048 + 100 + 300) * 1024)),
        "a far session that says this hold counts for nothing in it"
    );
    let tern = answered(&machine, cells_of("tern")).await;
    assert_eq!(
        stands(&tern, "far"),
        unsaid,
        "and nothing is said of a process on another machine"
    );
}

// The same council: a status the node couldn't read was said as a
// cell that holds no process, the wrong way round for a ledger that
// ends what holds none.
#[tokio::test]
async fn what_a_node_cant_read_of_a_cells_process_is_unsaid_never_said_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path());
    let holder = std::process::id();
    holds(&machine, "a0000005", nth(5500), &["pi"]);
    let unread = dir.path().join("proc").join(nth(5500).to_string());
    fs::create_dir_all(unread.join("status")).expect("a status that is no file");
    living(&machine, ("unread", "7WRKR1"), &woken_by("a0000005"));
    runs(dir.path(), P4242, holder, 2048);
    living(&machine, ("held", "7WRKR2"), &woken_by("5e551011"));
    machine.read_sessions();
    let view = answered(&machine, cells_of("skiff")).await;
    let stands = |id: &str| {
        let cells = said_of(&view).0.as_array().expect("its cells");
        let cell = (cells.iter()).find(|cell| cell["id"] == json!(id));
        let cell = cell.unwrap_or_else(|| panic!("{id} is said: {view}"));
        (cell["process"].clone(), cell["memory"].clone())
    };
    assert_eq!(
        stands("unread"),
        (Value::Null, Value::Null),
        "a program whose status can't be read isn't said to be gone"
    );
    assert_eq!(
        stands("held"),
        (json!(true), Value::Null),
        "and what runs below another isn't added up from a list read short"
    );
}

// The same council, and HBZALA's bc69c79d: each ask started a look
// of its own at the holds and the kernel's list, as many at once as
// were asked.
#[tokio::test]
async fn a_look_at_cells_takes_a_turn_and_is_told_to_ask_again_where_none_comes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = worker_machine(dir.path());
    let none = document::Documents::of(None, Arc::clone(&machine.hyphae));
    machine.documents = Arc::new(none.with_no_turn_within(Duration::from_millis(50)));
    assert_eq!(
        answered(&machine, cells_of("skiff")).await,
        json!({"Err": "this node is reading as many documents as it reads at once; ask again"}),
    );
}

// The same council: a carried session leaves a presence that ended
// on the room it left, which then answered for it itself and never
// asked the machine that knows where it runs; and the log named
// what a view was asked of, which is the asker's to choose.
#[tokio::test]
async fn a_machine_asks_above_for_a_cell_that_ended_here_and_its_log_names_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    living(&machine, ("carried", "CARRD1"), &json!({"state": "parked"}));
    machine.read_sessions();
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&machine, &carry).await;

    let mut read = asking(&machine, cell("CARRD1"));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        (
            &asked["asked"]["Hypha"]["quest"],
            &asked["asked"]["Hypha"]["document"]
        ),
        (&json!("CARRD1"), &json!("cell")),
        "one that ended here is asked of the machine above: {asked}"
    );
    let refusal = json!({"Err": "osprey's node holds no session by that id or address"});
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": refusal}),
    )
    .await;
    let _ = read.await.expect("the reader's run");

    // A name that is none is refused here, and the link handed
    // nothing of it.
    assert_eq!(
        answered(&machine, cell("CARRD1 and a secret")).await,
        json!({"Err": "no cell goes by an id or an address so"}),
    );
    let own = answered(&machine, cells_of("skiff")).await;
    assert_eq!(ids(&own), ["01a1", "01b2", "carried"], "{own}");

    let told: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("the view of "))
        .collect();
    let reader = "the worker's session in 5e551011";
    assert_eq!(
        told,
        [
            format!("{reader} asked osprey for the view of a cell and was refused"),
            format!("{reader} was refused the view of a cell, which skiff answers itself"),
            format!("{reader} read the view of a machine's cells, which skiff answers itself"),
        ],
        "which view, of which machine and how it went, and never of what"
    );
}
