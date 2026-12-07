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

/// Skiff's book in `dir` saying OAR001 started the lane, and a store
/// where OAR001 runs here and the lane has sat idle 45 minutes.
fn a_lane_to_tell_of(dir: &Path) -> Memory {
    let at = jiff::Timestamp::now().as_millisecond();
    let start = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                       "machine": "tern", "held": "5e551011"});
    fs::write(dir.join("starts.jsonl"), format!("{start}\n")).expect("a book");
    let store = Memory::default();
    let oar = json!({"session": "s-oar", "addresses": ["OAR001"], "groups": [],
                     "busy": false, "state": "listening",
                     "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-oar", oar, true);
    lane_idle(&store, 45);
    store
}

// The round on what a node told being kept (7 December 2026): each
// realm's node keeps its state in the machine's one folder, and each
// wrote the one file whole from what it alone had told, so each undid
// what the other kept.
#[tokio::test]
async fn each_realms_node_keeps_what_it_told_in_a_file_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = a_lane_to_tell_of(dir.path());
    // Another realm's node keeps its own beside.
    let plays = dir.path().join("idle-told-play.jsonl");
    fs::write(&plays, "what play's node told\n").expect("written");

    let _work = started(dir.path(), &store);
    assert_eq!(told_idle(&store), 1, "its starter is told of it");
    let kept = fs::read_to_string(dir.path().join("idle-told-work.jsonl")).unwrap_or_default();
    assert!(
        kept.contains("OAR001") && kept.contains("0e51"),
        "the node of the realm work keeps what it told in work's file: {kept:?}"
    );
    assert_eq!(
        fs::read_to_string(&plays).expect("read"),
        "what play's node told\n",
        "and play's is as play's node left it"
    );
    assert!(
        !dir.path().join("idle-told.jsonl").exists(),
        "neither writes a file both would share"
    );
}

// The same round: nothing held that a node whose file can't be read
// takes none as told and keeps what it tells from there on.
#[tokio::test]
async fn a_file_that_cant_be_read_is_none_told_and_is_kept_afresh() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = a_lane_to_tell_of(dir.path());
    let file = dir.path().join("idle-told-work.jsonl");
    let another = dir.path().join("anothers");
    fs::write(&another, "its own").expect("written");
    std::os::unix::fs::symlink(&another, &file).expect("linked");

    let _work = started(dir.path(), &store);
    assert_eq!(told_idle(&store), 1, "none is taken as told, so it is told");
    assert!(
        fs::symlink_metadata(&file).expect("kept").is_file(),
        "what it tells is kept in a file of its own, in the link's place"
    );
    assert_eq!(
        fs::read_to_string(&another).expect("read"),
        "its own",
        "and what the link named is as it was"
    );
    assert!(
        fs::read_to_string(&file).expect("read").contains("0e51"),
        "which a node started again reads"
    );
}

// The round on each realm's node keeping its own file (7 December
// 2026): the one an earlier node kept for every realm was left unread,
// so the take of that change told each cell once more of every lane
// still idle, which started a turn in each, as the file is kept to
// stop.
#[tokio::test]
async fn what_an_earlier_node_kept_for_every_realm_is_told_to_no_cell_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = a_lane_to_tell_of(dir.path());
    let own = dir.path().join("idle-told-work.jsonl");
    let shared = dir.path().join("idle-told.jsonl");
    drop(started(dir.path(), &store));
    assert_eq!(told_idle(&store), 1, "its starter is told of it");
    // As an earlier node left it: one file, whatever the realm.
    fs::rename(&own, &shared).expect("moved");
    let earlier = fs::read(&shared).expect("read");

    let again = started(dir.path(), &store);
    assert_eq!(
        told_idle(&store),
        1,
        "what the earlier node told, this one tells no cell again"
    );

    // It runs a turn and sits idle afresh: another stretch.
    lane_idle(&store, 31);
    again.read_sessions();
    again.tell_idle();
    assert_eq!(told_idle(&store), 2, "which it is told of as ever");
    let kept = fs::read_to_string(&own).unwrap_or_default();
    assert_eq!(
        kept.lines().count(),
        2,
        "both stretches are kept in the realm's own file from there on: {kept:?}"
    );
    assert_eq!(
        fs::read(&shared).expect("read"),
        earlier,
        "and the earlier file is never written"
    );
}

// What held of the earlier file before it was read at all, and holds
// still: it stands for a realm's node only until that node keeps a
// file of its own.
#[tokio::test]
async fn once_a_realms_node_keeps_its_own_file_the_earlier_one_is_read_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = a_lane_to_tell_of(dir.path());
    let own = dir.path().join("idle-told-work.jsonl");
    drop(started(dir.path(), &store));
    assert_eq!(told_idle(&store), 1, "its starter is told of it");
    fs::rename(&own, dir.path().join("idle-told.jsonl")).expect("moved");
    // Work's node has kept a file since, which holds no stretch.
    fs::write(&own, "").expect("written");

    let _again = started(dir.path(), &store);
    assert_eq!(
        told_idle(&store),
        2,
        "its own file says none was told, whatever the earlier one holds"
    );
}

// The round on that change, of its case of a file that can't be
// read: its link named a file holding no stretch, so it passed whether
// the link was read through or not. This one's names the very stretch
// told.
#[tokio::test]
async fn a_link_where_what_was_told_is_kept_is_never_read_through() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = a_lane_to_tell_of(dir.path());
    let file = dir.path().join("idle-told-work.jsonl");
    let another = dir.path().join("anothers");
    drop(started(dir.path(), &store));
    assert_eq!(told_idle(&store), 1, "its starter is told of it");
    fs::rename(&file, &another).expect("moved");
    let anothers = fs::read(&another).expect("read");
    std::os::unix::fs::symlink(&another, &file).expect("linked");

    drop(started(dir.path(), &store));
    assert_eq!(
        told_idle(&store),
        2,
        "what the link names is not read, so none is taken as told"
    );
    assert!(
        fs::symlink_metadata(&file).expect("kept").is_file(),
        "what it tells is kept in a file of its own, in the link's place"
    );
    assert_eq!(
        fs::read(&another).expect("read"),
        anothers,
        "and what the link named is as it was"
    );

    let _third = started(dir.path(), &store);
    assert_eq!(told_idle(&store), 2, "which a node started again reads");
}
