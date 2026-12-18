//! What the node reads as it says its lists again, by what moved: a
//! session's move reads no machine, a machine's move that names it
//! reads that machine and says its line alone, and every machine is
//! read only where a move named none or none was read yet; with the
//! store's word of a machine's move kept by its name, and the
//! machine said to the tray as the store tells of it, for which the
//! store is asked of that machine alone and no session of another
//! is copied.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::time::Duration;

use super::*;
use crate::facts::{self, Readiness};
use crate::node::sensed::kept_said::{Moved, Named, Reach, owed, said_at};
use crate::record::Session;
use crate::sense::kept::{CELLS, MACHINES};
use crate::store::Change;
use crate::store::folders::rows::{COPIED, tests::store};

/// What moved over `moves` moves of the machines, those of `named`
/// each having named one.
fn owed_of(named: &[&str], moves: u64) -> Moved {
    let mut kept = Named::default();
    for name in named {
        kept.name((*name).to_owned());
    }
    owed(kept, moves)
}

/// What moved at the node of `shared` over `moves` moves of the
/// machines, by the names it keeps.
fn owed_at(shared: &Shared<Memory>, moves: u64) -> Moved {
    let mut named = shared.sensing.tray.named.lock().expect("the names kept");
    owed(std::mem::take(&mut *named), moves)
}

/// A session at `address` that runs on `machine`.
fn runs_on(machine: &str, address: &str) -> Session {
    let session = json!({
        "id": address.to_lowercase(), "address": address, "machine": machine,
        "groups": [], "state": "busy", "at": "2026-12-04T19:00:00Z",
    });
    serde_json::from_value(session).expect("a session")
}

/// How each machine of `stood` stands, by its name.
fn stand(stood: &[(&str, Readiness)]) -> Reach {
    let kept = |(name, reach): &(&str, Readiness)| ((*name).to_owned(), (*reach).into());
    stood.iter().map(kept).collect()
}

/// The names `of`.
fn names(of: &[&str]) -> BTreeSet<String> {
    of.iter().map(|name| (*name).to_owned()).collect()
}

/// The line of the machine `name` as skiff says it, standing as
/// `reach` and running `sessions` sessions.
fn machine_said(name: &str, reach: &str, sessions: u32) -> Value {
    json!({
        "unit": format!("machines/skiff/{name}"),
        "fields": {"reach": reach, "sessions": sessions},
    })
}

// A cell that goes busy or idle moves no machine, and cells do so far
// more often than machines: the node says each machine as it last
// read it, with the sessions it runs now, and reads none of them.
#[test]
fn a_sessions_move_reads_no_machine_and_says_each_as_it_last_stood() {
    let mut reach = Some(stand(&[("tern", Readiness::Stopped)]));
    let sessions = [
        runs_on("tern", "AAAAAA"),
        runs_on("tern", "BBBBBB"),
        runs_on("skiff", "CCCCCC"),
    ];
    let asked = RefCell::new(Vec::new());
    let read = |named: Option<&BTreeSet<String>>| {
        asked.borrow_mut().push(named.cloned());
        Reach::new()
    };
    let [(_, cells), (_, machines)] =
        said_at("skiff", Moved::Sessions, &mut reach, &sessions, read);
    assert_eq!(
        asked.take(),
        [],
        "wanted no machine read at a session's move"
    );
    assert_eq!(cells.len(), 3, "wanted each cell said at a session's move");
    assert_eq!(
        machines,
        [
            machine_said("skiff", "ready", 1),
            machine_said("tern", "stopped", 2),
        ],
        "wanted each machine said as it last stood, running what it runs now"
    );
}

// Each machine's measure is a move of that machine alone, so many
// machines make many moves a minute: the node reads the one that
// moved, says its line and no cell's, and keeps how the rest stood.
#[test]
fn a_machines_move_that_names_it_reads_that_machine_and_says_its_line_alone() {
    let mut reach = Some(stand(&[
        ("tern", Readiness::Ready),
        ("wren", Readiness::Ready),
    ]));
    let sessions = [runs_on("tern", "AAAAAA")];
    let asked = RefCell::new(Vec::new());
    let read = |named: Option<&BTreeSet<String>>| {
        asked.borrow_mut().push(named.cloned());
        stand(&[("tern", Readiness::Stopped), ("wren", Readiness::Stopped)])
    };
    let moved = Moved::Machines(names(&["tern"]));
    assert_eq!(
        said_at("skiff", moved, &mut reach, &sessions, read),
        [
            (CELLS, Vec::new()),
            (MACHINES, vec![machine_said("tern", "stopped", 1)]),
        ],
        "wanted the line of the machine that moved and no other, of cell or machine"
    );
    assert_eq!(
        asked.take(),
        [Some(names(&["tern"]))],
        "wanted the one machine that moved read"
    );
    assert_eq!(
        reach,
        Some(stand(&[
            ("tern", Readiness::Stopped),
            ("wren", Readiness::Ready)
        ])),
        "wanted the machine that moved kept as read now and the other as it stood"
    );
}

// A machine that left the realm moves once more as its record goes:
// the node says nothing of it and keeps nothing of how it stood, so
// a session's move after says no line of it.
#[test]
fn a_machine_named_by_its_move_that_the_node_lists_no_more_is_said_of_no_longer() {
    let mut reach = Some(stand(&[
        ("tern", Readiness::Ready),
        ("wren", Readiness::Ready),
    ]));
    let unlisted = |_: Option<&BTreeSet<String>>| Reach::new();
    let moved = Moved::Machines(names(&["wren"]));
    assert_eq!(
        said_at("skiff", moved, &mut reach, &[], unlisted),
        [(CELLS, Vec::new()), (MACHINES, Vec::new())],
        "wanted nothing said of a machine the node lists no more"
    );
    let [_, (_, machines)] = said_at("skiff", Moved::Sessions, &mut reach, &[], unlisted);
    assert_eq!(
        machines,
        [
            machine_said("skiff", "ready", 0),
            machine_said("tern", "ready", 0),
        ],
        "wanted no line of the machine that left at the next session's move"
    );
}

// What no move tells of is found by reading every machine: before
// any was read, and where a move named no machine, as the minute
// does. A machine no longer among them is then kept no more.
#[test]
fn every_machine_is_read_where_none_was_read_yet_and_where_a_move_named_none() {
    let asked = RefCell::new(Vec::new());
    let sessions = [runs_on("skiff", "CCCCCC")];
    let mut reach = None;
    let first = |named: Option<&BTreeSet<String>>| {
        asked.borrow_mut().push(named.cloned());
        stand(&[("tern", Readiness::Ready), ("wren", Readiness::Ready)])
    };
    let [(_, cells), (_, machines)] =
        said_at("skiff", Moved::Sessions, &mut reach, &sessions, first);
    assert_eq!(
        (cells.len(), machines.len()),
        (1, 3),
        "wanted the cell, this machine and both others said where none was read yet"
    );
    let again = |named: Option<&BTreeSet<String>>| {
        asked.borrow_mut().push(named.cloned());
        stand(&[("tern", Readiness::Unreachable)])
    };
    let [_, (_, machines)] = said_at("skiff", Moved::Anything, &mut reach, &sessions, again);
    assert_eq!(
        machines,
        [
            machine_said("skiff", "ready", 1),
            machine_said("tern", "unreachable", 0),
        ],
        "wanted every machine said as read now where a move named none"
    );
    assert_eq!(
        asked.take(),
        [None, None],
        "wanted every machine read both times, by no name"
    );
    assert_eq!(
        reach,
        Some(stand(&[("tern", Readiness::Unreachable)])),
        "wanted only the machines read now kept"
    );
}

// The one saying the lists is woken by a count of the machines'
// moves and no name: the names kept stand for what moved only where
// every move counted named one.
#[test]
fn moves_of_the_machines_are_owed_by_name_only_where_each_named_one() {
    assert_eq!(
        owed_of(&["tern", "wren", "tern"], 3),
        Moved::Machines(names(&["tern", "wren"])),
        "wanted the machines three moves named, each once"
    );
    assert_eq!(
        owed_of(&["tern"], 2),
        Moved::Anything,
        "wanted anything owed where one move of two named no machine"
    );
    assert_eq!(
        owed_of(&[], 1),
        Moved::Anything,
        "wanted anything owed where the one move named no machine"
    );
}

// The store tells the node which machine's record moved; the node
// keeps that name for its next saying, and a move told with no name
// has every machine read.
#[tokio::test]
async fn a_machines_move_the_store_tells_of_is_kept_by_its_name() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let before = *shared.said.machines.borrow();
    shared.changed(Change::Machine("tern".to_owned()));
    shared.changed(Change::Machine("wren".to_owned()));
    let moves = *shared.said.machines.borrow() - before;
    assert_eq!(
        owed_at(&shared, moves),
        Moved::Machines(names(&["tern", "wren"])),
        "wanted the two machines the store named owed, and no other"
    );
    shared.changed(Change::Machine("tern".to_owned()));
    shared.said.machines_moved();
    assert_eq!(
        owed_at(&shared, 2),
        Moved::Anything,
        "wanted anything owed once a move of the machines named none"
    );
}

/// Each unit AAAAAA was told of at the node of `shared`.
fn told_of<S: Store>(shared: &Shared<S>) -> Vec<Value> {
    let records = read(&shared.sensing.tray, 0);
    let told = |record: &Value| record["told"].as_array().cloned().unwrap_or_default();
    let units = records.iter().flat_map(told);
    units.map(|told| told["unit"].clone()).collect()
}

/// Waits until AAAAAA was told of `unit` at the node of `shared`,
/// looking again as the tray tells of each move.
async fn told_in_time<S: Store>(shared: &Shared<S>, unit: &str) {
    let mut moves = shared.sensing.tray.moves();
    let looking = async {
        while !told_of(shared).contains(&json!(unit)) {
            moves.changed().await.expect("the tray tells of its moves");
        }
    };
    let waited = tokio::time::timeout(Duration::from_secs(30), looking).await;
    assert!(
        waited.is_ok(),
        "wanted {unit} told in time, of {:?}",
        told_of(shared)
    );
}

// A cell that senses the machines is told of one as the store says
// it moved, with no minute passing: the node says it to the tray
// from the loop that runs for as long as the node does.
#[tokio::test]
async fn a_machine_the_store_says_moved_is_said_to_the_tray_with_no_minute_passing() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let mark = jiff::Timestamp::now().as_millisecond();
    shared.sensing.tray.stand(&one(&["machines/skiff"]), mark);
    let saying = tokio::spawn(shared.clone().say_unread());
    told_in_time(&shared, "machines/skiff/skiff").await;
    let tern = facts::measure("tern", &facts::Sources::nowhere());
    shared.store.put_machine(&tern).expect("tern's record");
    shared.changed(Change::Machine("tern".to_owned()));
    told_in_time(&shared, "machines/skiff/tern").await;
    saying.abort();
}

/// Keeps in the store of `shared` what the machine `name` says of
/// itself.
fn says<S: Store>(shared: &Shared<S>, name: &str) {
    let said = facts::measure(name, &facts::Sources::nowhere());
    shared.store.put_machine(&said).expect("its record");
}

/// Has AAAAAA sense the machines of the node of `shared`, which says
/// its lists from now until what this answers is ended, and waits
/// until it was told of the machine `first`: every machine was read
/// then, none having been read before.
async fn sensed<S: Store>(shared: &Shared<S>, first: &str) -> tokio::task::JoinHandle<()> {
    let mark = jiff::Timestamp::now().as_millisecond();
    shared.sensing.tray.stand(&one(&["machines/skiff"]), mark);
    let saying = tokio::spawn(shared.clone().say_unread());
    told_in_time(shared, &format!("machines/skiff/{first}")).await;
    saying
}

/// Tells the node of `shared` that the store's record of tern, which
/// it holds from now, moved, and waits until AAAAAA was told of tern.
async fn tern_moves<S: Store>(shared: &Shared<S>) {
    says(shared, "tern");
    shared.changed(Change::Machine("tern".to_owned()));
    told_in_time(shared, "machines/skiff/tern").await;
}

// A node of forty machines is told of one's record many times a
// minute, and at each it had its store copy out the row of every
// machine that stays, to keep the one the move named: about a
// twelfth of what a cloud node with no session at work spent, by
// one profile of it.
#[tokio::test]
async fn a_machines_move_that_names_it_has_the_store_copy_out_that_machines_row_alone() {
    let (dir, store, _claims) = store();
    let shared = node_over(dir.path(), store);
    says(&shared, "kestrel");
    says(&shared, "wren");
    let saying = sensed(&shared, "wren").await;
    let copied = COPIED.get();
    tern_moves(&shared).await;
    assert_eq!(
        COPIED.get() - copied,
        1,
        "wanted tern's row alone copied out at tern's move, not kestrel's and wren's beside it"
    );
    saying.abort();
}

// A machine's line counts the sessions that run on it, and for that
// count every session the node holds was copied whole at each move of
// a machine, those of every other machine among them.
#[tokio::test]
async fn a_machines_move_that_names_it_copies_no_session_of_another_machine() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let held = vec![runs_on("kestrel", "BBBBBB"), runs_on("skiff", "CCCCCC")];
    drop(shared.lock().state.set_moved(|_| true, held));
    says(&shared, "kestrel");
    let saying = sensed(&shared, "kestrel").await;
    let copied = crate::state::COPIED.get();
    tern_moves(&shared).await;
    assert_eq!(
        crate::state::COPIED.get() - copied,
        0,
        "wanted no session copied at tern's move, which runs none: not kestrel's, nor skiff's"
    );
    saying.abort();
}

/// What AAAAAA was last told of the machine `name` at the node of
/// `shared`: its fields.
fn last_told<S: Store>(shared: &Shared<S>, name: &str) -> Option<Value> {
    let unit = json!(format!("machines/skiff/{name}"));
    let records = read(&shared.sensing.tray, 0);
    let told = |record: &Value| record["told"].as_array().cloned().unwrap_or_default();
    let of_it = records.iter().flat_map(told);
    let mut of_it = of_it.filter(|told| told["unit"] == unit);
    of_it.next_back().map(|told| told["fields"].clone())
}

// A machine read by its name is listed as one read among every
// other is: stopped where the node's own way in said so since the
// node began, whatever link reached it, and counting the sessions
// that run on it.
#[tokio::test]
async fn a_machine_named_by_its_move_is_said_as_the_node_lists_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let held = vec![runs_on("tern", "DDDDDD"), runs_on("kestrel", "BBBBBB")];
    drop(shared.lock().state.set_moved(|_| true, held));
    says(&shared, "kestrel");
    let saying = sensed(&shared, "kestrel").await;
    let now = jiff::Timestamp::now().as_second();
    let mut tern = facts::measure("tern", &facts::Sources::nowhere());
    tern.state = Readiness::Stopped;
    tern.stopped = Some(facts::Stopped {
        since: now,
        said: now,
        by: "its provider".to_owned(),
    });
    shared.store.put_machine(&tern).expect("its record");
    shared.changed(Change::Machine("tern".to_owned()));
    told_in_time(&shared, "machines/skiff/tern").await;
    assert_eq!(
        last_told(&shared, "tern"),
        Some(json!({"reach": "stopped", "sessions": "1"})),
        "wanted tern said stopped, as its way in said since the node began, running one"
    );
    saying.abort();
}
