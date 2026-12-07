//! What a node told of idle lanes, kept past its own life: a node
//! started again over the same folder tells no cell of a stretch it
//! told before, and still tells a stretch that began since.

use super::*;

/// How many findings of idle lanes `store` holds.
fn told_idle(store: &Memory) -> usize {
    store
        .message_ids(0)
        .iter()
        .filter_map(|id| store.message(id))
        .filter_map(|body| mesh::message(&body))
        .filter(|told| told.text.contains("sat idle"))
        .count()
}

/// Stands LANE01 on tern in `store`, held there as `5e551011` and
/// idle since its last turn ended `minutes` ago.
fn lane_idle(store: &Memory, minutes: i64) {
    let now = jiff::Timestamp::now();
    let ended = now - jiff::SignedDuration::from_mins(minutes);
    let mut lane = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                          "state": "idle", "at": now.to_string(),
                          "usage": {"turns": {"last": {"at": ended.to_string()}}}});
    lane[mesh::HELD_AS] = json!("5e551011");
    store.start_elsewhere("0e51", "tern", lane);
}

/// Skiff's node over `dir`, as one started there judges its sessions
/// and tells of the idle among them in its first minute.
fn started(dir: &Path, store: &Memory) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.read_sessions();
    skiff.tell_idle();
    skiff
}

// Each take of a node is a start of it, and on 7 December 2026 each
// start of one told five cells again of lanes they had been told of
// already, which started a turn in each though nothing had changed:
// what it told was kept for its own life alone.
#[tokio::test]
async fn a_node_started_again_tells_no_cell_of_an_idle_stretch_it_told_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().as_millisecond();
    // Skiff's book says OAR001, a cell running here, started the lane.
    let start = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                       "machine": "tern", "held": "5e551011"});
    fs::write(dir.path().join("starts.jsonl"), format!("{start}\n")).expect("a book");
    let store = Memory::default();
    let oar = json!({"session": "s-oar", "addresses": ["OAR001"], "groups": [],
                     "busy": false, "state": "listening",
                     "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-oar", oar, true);
    lane_idle(&store, 45);

    let first = started(dir.path(), &store);
    assert_eq!(told_idle(&store), 1, "its starter is told of it");
    first.tell_idle();
    assert_eq!(told_idle(&store), 1, "once, however many minutes pass");
    drop(first);

    let again = started(dir.path(), &store);
    assert_eq!(
        told_idle(&store),
        1,
        "the node started again tells it of no stretch it was told of before"
    );

    // It runs a turn and sits idle afresh: another stretch.
    lane_idle(&store, 31);
    again.read_sessions();
    again.tell_idle();
    assert_eq!(told_idle(&store), 2, "which it is told of as ever");
}
