//! What a session says of the hold it is in, which proves nothing of
//! it. A join a session names of itself makes it no session of that
//! hold's own, so it is not the one a lost lane is told by; only a
//! hold no session of its own was seen in is known by the one
//! joined.

use super::told_lost::{booked, ended_here, runs_here, started, told_lost};
use super::*;

/// Keeps in `dir`'s held folder a hold `id` whose holder runs, its
/// program the process `program`, started as `command`.
pub(super) fn holds(dir: &Path, id: &str, program: u32, command: &[&str]) {
    let held = dir.join("held");
    fs::create_dir_all(&held).expect("the held folder");
    let keeps = hold::Held {
        id: id.to_owned(),
        command: command.iter().map(|word| (*word).to_owned()).collect(),
        folder: "/".into(),
        holder: std::process::id(),
        pid: program,
        parked: false,
        since: "2026-12-07T19:00:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&keeps).expect("a record");
    fs::write(held.join(format!("{id}.json")), record).expect("its record");
    fs::write(hold::socket(&held, id), "").expect("its socket stands");
}

/// Takes the hold `id` out of `dir`'s held folder, as its holder does
/// once its program is over.
fn held_no_more(dir: &Path, id: &str) {
    let held = dir.join("held");
    fs::remove_file(held.join(format!("{id}.json"))).expect("its record goes");
    fs::remove_file(hold::socket(&held, id)).expect("its socket goes");
}

// DU4LUY's council, 8 December 2026: the session a lost lane is told
// by was the last the node saw running in its hold, one that only
// says it is joined there among them. Such a one runs on in its host
// as the lane's program dies, so the lane read as running and its
// starter was told nothing. Here the hold's record says its program
// is process 7001, which wrote the lane's presence: that is the
// hold's own session. The other is a host's, and is in the hold only
// by naming, as its conversation, the session the hold's words name.
// The lane's pi hangs up before its holder lets the hold go, so a
// look between sees the other alone running there, whether the node
// lists it before the lane or after.
#[tokio::test]
async fn a_lane_lost_is_told_though_one_that_says_it_is_joined_in_its_hold_runs_on() {
    for joiner in ["0a01", "9j01"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        booked(dir.path(), "skiff", "w1", &json!({}));
        let store = Memory::default();
        runs_here(&store, "OAR001");
        holds(dir.path(), "w1", 7001, &["pi", "--session", "0w01"]);
        let at = jiff::Timestamp::now().to_string();
        let lane = |lives: bool| {
            let says = json!({"session": "0w01", "addresses": ["LANE01"], "groups": [],
                              "busy": false, "state": "listening", "at": at,
                              "owner": {"pid": 7001}});
            store.start_here("0w01", says, lives);
        };
        lane(true);
        let joined = json!({"session": joiner, "addresses": ["JOIN01"], "groups": [],
                            "busy": false, "state": "listening", "at": at,
                            "hosted": {"conversation": "0w01"}});
        store.start_here(joiner, joined, true);
        let skiff = started(dir.path(), &store);
        let in_w1 = (skiff.lock().state.sessions().iter())
            .filter(|one| one.held.as_deref() == Some("w1"))
            .count();
        assert_eq!(in_w1, 2, "the lane and the one joined, listed as {joiner}");

        lane(false);
        skiff.read_sessions();
        skiff.tell_idle();
        let told = told_lost(&store);
        assert_eq!(told.len(), 0, "its hold stands yet: {told:?}");

        held_no_more(dir.path(), "w1");
        ended_here(dir.path(), "w1", 0, &json!({"signal": 9, "pid": 7001}));
        skiff.read_sessions();
        skiff.tell_idle();
        let told = told_lost(&store);
        assert_eq!(
            told.len(),
            1,
            "the lane's loss is told, {joiner} joined: {told:?}"
        );
        assert!(told[0].contains("LANE01 on skiff, held w1,"), "{told:?}");
    }
}

// A hold no session of its own was seen in, as the
// window a person joins to a hosted session, is known by the one
// joined. Its holder killed, that session runs on in its host, so
// nothing was lost and nobody is told its session isn't known.
#[tokio::test]
async fn a_hold_only_joined_that_ends_is_no_loss_while_the_one_joined_runs_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "skiff", "w2", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    holds(dir.path(), "w2", 7002, &["pi", "--session", "9j02"]);
    let at = jiff::Timestamp::now().to_string();
    let joined = json!({"session": "9j02", "addresses": ["JOIN02"], "groups": [],
                        "busy": false, "state": "listening", "at": at,
                        "hosted": {"conversation": "9j02"}});
    store.start_here("9j02", joined, true);
    let skiff = started(dir.path(), &store);
    let in_w2: Vec<String> = (skiff.lock().state.sessions().iter())
        .filter(|one| one.held.as_deref() == Some("w2"))
        .map(|one| one.id.clone())
        .collect();
    assert_eq!(in_w2, ["9j02"], "the one joined, and no other");

    held_no_more(dir.path(), "w2");
    ended_here(dir.path(), "w2", 0, &json!({"signal": 9, "pid": 7002}));
    skiff.read_sessions();
    skiff.tell_idle();
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "its session runs on: {told:?}");
}
