//! What reading the sessions costs the node. Each reader took a copy
//! of every session the node holds, under its lock, at every word a
//! session said: on 16 December 2026 a node of 260 sessions spent a
//! twentieth of its processor copying them, from the kinds a
//! session's word wakes, the cells' forages, the book of starts and
//! its own loop. Those readers are handed the sessions held, each
//! counted once more, and copy none.

use super::said_held::holds;
use super::told_lost::started;
use super::*;

/// What skiff's session `id` says: addressed `address`, the process
/// `pid`, working on the quest of the reef.
fn says(id: &str, address: &str, pid: u32) -> Value {
    json!({"session": id, "addresses": [address], "groups": [], "busy": false,
           "state": "listening", "title": "Rowing", "quest": "QEST-20261115-REEF01",
           "at": "2026-12-16T13:00:00Z", "owner": {"pid": pid}})
}

/// Skiff's node over `dir`, three sessions of its own judged once,
/// the second held as `h-2`.
fn judged(dir: &Path) -> Shared<Memory> {
    let store = Memory::default();
    holds(dir, "h-2", 7002, &["pi"]);
    store.start_here("s-1", says("s-1", "OAR001", 7001), true);
    store.start_here("s-2", says("s-2", "OAR002", 7002), true);
    store.start_here("s-3", says("s-3", "OAR003", 7003), true);
    started(dir, &store)
}

/// How many sessions this thread copied whole while `read` ran.
fn copied(read: impl FnOnce()) -> usize {
    let before = crate::state::COPIED.get();
    read();
    crate::state::COPIED.get() - before
}

// One word of a session wakes the watches of its own kind, the
// teams, the events, the cells, the networks, the networks of ties
// and the carries, and each kind was built of a copy of every
// session.
#[tokio::test]
async fn the_kinds_a_sessions_word_wakes_are_built_of_the_sessions_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = judged(dir.path());
    let kinds = [
        "session",
        team::KIND,
        EVENT,
        cell::KIND,
        network::KIND,
        woven::KIND,
        kept::KIND,
    ];
    let mut copies = Vec::new();
    for kind in kinds {
        let built = || drop(daemon::Holds::records(&skiff, kind).expect("its records"));
        copies.push((kind, copied(built)));
    }
    let none = kinds.map(|kind| (kind, 0));
    assert_eq!(copies, none, "each is built and no session copied");
    let sessions = daemon::Holds::records(&skiff, "session").expect("its records");
    assert_eq!(sessions.len(), 3, "of every session the node holds");
}

// The cells' forages are read again at each word a session says,
// under the node's lock.
#[tokio::test]
async fn the_forages_are_read_of_the_sessions_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = judged(dir.path());
    let mut cells = Vec::new();
    let read = || cells = forage_cells(&skiff.lock(), &skiff.machine, &skiff.starts);
    assert_eq!(copied(read), 0, "no session is copied for them");
    let addresses: Vec<&str> = cells.iter().map(|cell| cell.address.as_str()).collect();
    assert_eq!(addresses, ["OAR001", "OAR002", "OAR003"], "a cell each");
}

// The node's own loop asks whether this machine holds work at each
// judgement, an ask of the book of starts is answered at each start,
// and a carry is settled by where each session runs.
#[tokio::test]
async fn the_nodes_own_reads_are_of_the_sessions_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = judged(dir.path());
    let mut runs_on = HashMap::new();
    let reads: [(&str, &mut dyn FnMut()); 4] = [
        ("whether it holds work", &mut || {
            skiff.holds_work(&[]);
        }),
        ("who started a hold", &mut || {
            drop(skiff.started_by(vec!["h-2".to_owned()]));
        }),
        ("where each is seen", &mut || drop(skiff.sightings())),
        ("where each runs", &mut || runs_on = skiff.runs_on()),
    ];
    let copies: Vec<(&str, usize)> = reads
        .into_iter()
        .map(|(what, read)| (what, copied(read)))
        .collect();
    let none: Vec<_> = copies.iter().map(|(what, _)| (*what, 0)).collect();
    assert_eq!(copies, none, "each reads and no session is copied");
    let machines: Vec<&str> = runs_on.values().map(String::as_str).collect();
    assert_eq!(machines, ["skiff"; 3], "and each is seen where it runs");
}
