//! What a session says of the hold it is in. A hold no session of
//! its own was seen in, as a window joined to a hosted session, is
//! known by the one joined. And an orchestrator proved of each of
//! two sessions found in a hold as its own ends it.

use super::told_lost::{booked, ended_here, runs_here, started, told_lost};
use super::*;

/// Keeps in `dir`'s held folder a hold `id` whose holder runs, its
/// program the process `program`, started as `command`.
fn holds(dir: &Path, id: &str, program: u32, command: &[&str]) {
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

// Two sessions found in one hold as its own, each orchestrated by the
// asker: HARBOR's presence names the hold's wake file, and OSPHT4's
// names the hold's program as the process that wrote it. WCJQSG
// orchestrates both, and ends the hold.
#[tokio::test]
async fn an_orchestrator_proved_over_both_sessions_found_in_a_hold_ends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    let held = held_of(&socket);
    let (holder, program) = holds_for_real(&held, "e0d4");
    let _let_go = LetGo(vec![holder, program]);
    let at = jiff::Timestamp::now().to_string();
    store.start_here(
        "s-harbour",
        json!({
            "session": "s-harbour", "addresses": ["HARBOR"],
            "groups": ["#orchestration/wcjqsg", "#repo/mycelium"],
            "busy": false, "state": "listening", "at": at,
            "quest": "QEST-20261115-HARBOR", "orchestratedBy": "WCJQSG",
            "fence": "strict", "wake": held.join("e0d4.wake"),
            "owner": {"pid": P7003, "startTicks": started_at(P7003)},
        }),
        true,
    );
    store.start_here(
        "s-weigh",
        json!({
            "session": "s-weigh", "addresses": ["OSPHT4"],
            "groups": ["#orchestration/ospht4", "#orchestration/wcjqsg"],
            "busy": false, "state": "listening", "at": at,
            "quest": "QEST-20261007-WCJQSG", "orchestratedBy": "WCJQSG",
            "fence": "strict", "owner": {"pid": program},
        }),
        true,
    );
    listed_in_e0d4(&socket, 2).await;

    let ended = ends_e0d4(&socket, P7001).await;
    assert!(
        matches!(ended, Ok(Response::Ended { .. })),
        "WCJQSG orchestrates both: {ended:?}"
    );
    assert!(!runs(holder) && !runs(program), "the hold is gone");
}
