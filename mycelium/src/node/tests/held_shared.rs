//! What reading the sessions costs the node. The kinds a session's
//! word wakes, the cells' forages, the book of starts and the
//! node's own loop each read every session the node holds, at every
//! word a session says and under its lock, so none may copy them:
//! each is handed the sessions held, counted once more. And the
//! carries' records, built at every such word, see where a session
//! runs only for the sessions and the quests their carries name.

use super::carry_failed::carried_on_listed;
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

/// How many sightings this thread laid down for judging carries
/// while `read` ran.
fn laid(read: impl FnOnce()) -> usize {
    let before = seen_on::LAID.get();
    read();
    seen_on::LAID.get() - before
}

// A node of 349 sessions that shows one carry, read on 16 December
// 2026: each second it builds the carries' records it lays down
// where every session it holds runs, and reads every session let go
// in the week, to judge that one carry. A node that shows no carry
// does as much to judge none.
#[tokio::test]
async fn the_carries_records_see_no_session_where_no_carry_is_shown() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = judged(dir.path());
    let mut records = BTreeMap::new();
    let seen = laid(|| records = skiff.carry_records());
    assert_eq!(
        (records.len(), seen),
        (0, 0),
        "it shows no carry, so where its three sessions run is laid down for none"
    );
}

#[test]
fn the_carries_records_see_only_the_sessions_and_quests_their_carries_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, _began) = carried_on_listed(dir.path(), "OSPREY");
    let held = || skiff.lock().state.sessions().len();
    let mut alone = BTreeMap::new();
    let (before, held_before) = (laid(|| alone = skiff.carry_records()), held());
    // Three sessions of the reef's quest, which the carry doesn't name.
    for (at, address) in ["OAR001", "OAR002", "OAR003"].into_iter().enumerate() {
        let id = format!("s-{}", at + 1);
        let pid = 7001 + u32::try_from(at).expect("a small count");
        skiff.store.start_here(&id, says(&id, address, pid), true);
    }
    skiff.read_sessions();
    let mut beside = BTreeMap::new();
    let after = laid(|| beside = skiff.carry_records());
    assert_eq!(held(), held_before + 3, "the node holds the three");
    assert_eq!(
        after, before,
        "where they run is laid down for no carry, as none names them or their quest"
    );
    assert_eq!(alone.len(), 1, "the one carry is shown");
    assert_eq!(beside, alone, "and stands as it stood before they came");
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
    let read = || cells = forage_cells(&skiff.lock(), &skiff.machine, &skiff.starts).to_vec();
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
