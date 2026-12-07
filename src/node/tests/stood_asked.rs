//! The tests of a room saying how the take of the build it runs
//! went: what the build says of itself, when it was taken and
//! proved, how often its node started on it, the sessions it held
//! through it, and the build it went back from.

use super::*;
use crate::take::started::{Started, settle, started};

/// A room's folder for the node on `socket`, its own alone, with
/// stand-ins for nix beside it: the store they fetch into.
fn a_room(socket: &Path) -> PathBuf {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(socket.parent().expect("its folder"))
        .expect("its folder is made, its own alone");
    stand_in_nix(socket)
}

/// A build of mycelium in `store`, told from another by `mark`,
/// that says `revision`, says it takes builds, and says `commit`
/// where one is given, a line each as a build writes them.
fn a_build(store: &Path, mark: char, revision: &str, commit: Option<&str>) -> PathBuf {
    let build = store.join(format!("{}-mycelium", mark.to_string().repeat(32)));
    fs::create_dir_all(build.join("bin")).expect("a build");
    crate::stand_in::program(
        &build.join("bin/mycelium"),
        "#!/bin/sh\necho 'frame Take'\n",
    );
    fs::create_dir_all(build.join("share/mycelium")).expect("its share");
    fs::write(
        build.join("share/mycelium/revision"),
        format!("{revision}\n"),
    )
    .expect("its revision");
    if let Some(commit) = commit {
        fs::write(build.join("share/mycelium/commit"), format!("{commit}\n")).expect("its commit");
    }
    build
}

/// Has the program the node on `socket` is name `build`'s, as a
/// unit starts the build its link names: a restart, to whoever
/// reads which build the node runs.
fn runs(socket: &Path, build: &Path) {
    let program = socket.with_file_name("mycelium");
    let _ = fs::remove_file(&program);
    std::os::unix::fs::symlink(build.join("bin/mycelium"), program)
        .expect("the program the node is names the build");
}

/// A session held in `held` as `id`, by a holder that runs.
fn holds(held: &Path, id: &str) {
    fs::create_dir_all(held).expect("its held sessions' folder");
    let record = json!({"id": id, "command": ["pi"], "folder": "/",
        "holder": std::process::id(), "pid": std::process::id(),
        "since": "2026-12-07T05:00:00Z"});
    fs::write(held.join(format!("{id}.json")), record.to_string()).expect("its record");
    fs::write(hold::socket(held, id), "").expect("its socket");
}

/// Ends the session held in `held` as `id`.
fn ends(held: &Path, id: &str) {
    fs::remove_file(held.join(format!("{id}.json"))).expect("its record goes");
    fs::remove_file(hold::socket(held, id)).expect("its socket goes");
}

/// What the node on `socket` answers of how skiff's take went, as
/// it is written.
async fn stood(socket: &Path) -> Value {
    let asked = json!({"Stood": {"machine": "skiff"}});
    let asked = serde_json::from_value::<Request>(asked).expect("the ask reads");
    let answered = ask(socket.to_owned(), asked).await;
    let answered = serde_json::to_value(&answered).expect("an answer writes");
    let stood = &answered["Ok"]["Stood"];
    assert!(stood.is_object(), "the node answers it: {answered}");
    stood.clone()
}

/// Has the node on `socket` take `build`, asked of it by name or
/// as `passed` on by tern, and answers how it says that ended.
async fn takes(socket: &Path, build: &Path, passed: bool) -> Value {
    let mut said = json!({"machine": "skiff", "kind": "mycelium", "path": build});
    if passed {
        said["from"] = json!("tern");
        said["passed"] = json!(true);
    }
    let asked = serde_json::from_value::<Request>(json!({"Take": said})).expect("a take reads");
    let taken = ask(socket.to_owned(), asked).await;
    let Ok(Response::Taken(taken)) = taken else {
        panic!("skiff takes a signed build: {taken:?}");
    };
    taken["ended"].clone()
}

/// Whether `said` is a time to the second, as a machine says one.
fn is_a_time(said: &Value) -> bool {
    said.as_str().is_some_and(|said| {
        said.parse::<jiff::Timestamp>().is_ok() && said.len() == "2026-12-07T05:00:00Z".len()
    })
}

/// The one commit a build here says, forty of `digit`.
fn commit(digit: char) -> String {
    digit.to_string().repeat(40)
}

/// Skiff on `socket`, a room that runs a first build and holds the
/// sessions `one` and `two`, and a second build for it to take:
/// the two builds.
fn skiff_holding_two(socket: &Path) -> (PathBuf, PathBuf) {
    let store = a_room(socket);
    let first = a_build(&store, 'a', "1796605410", Some(&commit('1')));
    let second = a_build(&store, 'b', "1796609999", Some(&commit('2')));
    runs(socket, &first);
    let held = held_of(socket);
    holds(&held, "one");
    holds(&held, "two");
    (first, second)
}

/// Has the node on `socket` take `second`, `passed` on or asked by
/// name, and start as it, its health yet to pass: what takes its
/// builds, and the trial to prove.
async fn on_trial(
    socket: &Path,
    second: &Path,
    passed: bool,
) -> (crate::take::Given, crate::take::pointed::Was) {
    assert_eq!(takes(socket, second, passed).await, json!("restarting"));
    runs(socket, second);
    let given = builds_of(socket);
    let Started::Proving(was) = started(&given) else {
        panic!("the build taken is on trial as its node starts on it");
    };
    // The node takes clients, which a trial's health is timed from.
    given.taking.notify_one();
    (given, was)
}

// KP0L6A 46da9b43, 7 December 2026: whether a main was good for every
// room was read from a log on the one machine that made the rooms.
// Joel, 00:34 EST that day: "all of them need to be able to do all
// the things". So a room answers for itself, and of a build no take
// brought it says the build alone, every other word null: none is
// left out and none says nought for what the room can't know.
#[tokio::test]
async fn a_room_no_take_brought_its_build_to_says_the_build_and_nothing_of_a_take() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = a_room(&socket);
    let build = a_build(&store, 'a', "1796605410", Some(&commit('1')));
    runs(&socket, &build);
    holds(&held_of(&socket), "one");
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let said = stood(&socket).await;
    assert!(
        is_a_time(&said["at"]) && is_a_time(&said["since"]),
        "it says its clock and when its node began, to the second: {said}"
    );
    assert_eq!(
        said,
        json!({"machine": "skiff", "at": said["at"], "path": build,
            "commit": commit('1'), "revision": 1_796_605_410_u64, "since": said["since"],
            "took": null, "passed_on": null, "proved": null, "restarts": null,
            "went_back": null, "before": null, "now": 1, "lender": null, "kept": null}),
        "the build it runs, the sessions it holds, and null for all of a take"
    );
    // A build from before one said its commit, or one that says
    // something that names none in full.
    for unsaid in [None, Some("2222222"), Some("main")] {
        let older = a_build(&store, 'c', "1796605410", unsaid);
        runs(&socket, &older);
        let said = stood(&socket).await;
        assert_eq!(
            (&said["path"], &said["commit"], &said["revision"]),
            (&json!(older), &Value::Null, &json!(1_796_605_410_u64)),
            "a build saying {unsaid:?} as its commit is matched by its path alone: {said}"
        );
        fs::remove_dir_all(&older).expect("the build goes");
    }
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

// Z3U3FS 53ade50b, 7 December 2026: `proved` moves on two rooms that
// each say one commit, health passed, every session kept, no start
// since and no going back. A room says each of those of the build
// it runs, and `kept` is what the take lost: judged once, as its
// health passes.
#[tokio::test]
async fn a_room_says_when_it_took_the_build_it_runs_and_what_came_through_the_take() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (first, second) = skiff_holding_two(&socket);
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    assert_eq!(takes(&socket, &second, false).await, json!("restarting"));
    let said = stood(&socket).await;
    assert_eq!(
        (&said["path"], &said["commit"], &said["took"]),
        (&json!(first), &json!(commit('1')), &Value::Null),
        "until it restarts it runs the first, and says nothing of a take of that: {said}"
    );
    runs(&socket, &second);
    let given = builds_of(&socket);
    let Started::Proving(was) = started(&given) else {
        panic!("the build taken is on trial as its node starts on it");
    };
    let said = stood(&socket).await;
    assert!(
        is_a_time(&said["took"]),
        "when its link was pointed: {said}"
    );
    assert_eq!(
        said,
        json!({"machine": "skiff", "at": said["at"], "path": second,
            "commit": commit('2'), "revision": 1_796_609_999_u64, "since": said["since"],
            "took": said["took"], "passed_on": false, "proved": null, "restarts": 0,
            "went_back": null, "before": 2, "now": 2, "lender": null, "kept": null}),
        "on trial: taken, started once, its health not yet passed"
    );
    given.taking.notify_one();
    let ended = settle(&given, &was, async { Ok(()) }).await;
    assert_eq!(ended.ended, "took", "its health passes: {ended:?}");
    let said = stood(&socket).await;
    assert!(is_a_time(&said["proved"]), "when its health passed: {said}");
    assert_eq!(
        (
            &said["kept"],
            &said["before"],
            &said["now"],
            &said["restarts"]
        ),
        (&json!(true), &json!(2), &json!(2), &json!(0)),
        "both sessions held as its link was pointed are held as its health passes: {said}"
    );
    // A session that leaves after took nothing from the take, and a
    // start after is counted.
    ends(&held_of(&socket), "two");
    assert_eq!(started(&given), Started::Standing);
    let later = stood(&socket).await;
    assert_eq!(
        (
            &later["kept"],
            &later["before"],
            &later["now"],
            &later["restarts"]
        ),
        (&json!(true), &json!(2), &json!(1), &json!(1)),
        "kept stands as judged, the count now is one fewer, and one restart: {later}"
    );
    assert_eq!(
        (&later["took"], &later["proved"], &later["went_back"]),
        (&said["took"], &said["proved"], &Value::Null),
        "and the take is said as before: {later}"
    );
    // What stands as its record through a link is no node's record.
    let record = socket.with_file_name("links").join("mycelium.stood");
    let elsewhere = dir.path().join("elsewhere");
    fs::rename(&record, &elsewhere).expect("its record is moved");
    std::os::unix::fs::symlink(&elsewhere, &record).expect("a link stands in its place");
    let unread = stood(&socket).await;
    assert_eq!(
        (
            &unread["path"],
            &unread["took"],
            &unread["proved"],
            &unread["kept"]
        ),
        (&json!(second), &Value::Null, &Value::Null, &Value::Null),
        "a record read through a link would be anyone's, so it is read as none: {unread}"
    );
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

#[tokio::test]
async fn a_room_says_a_take_a_room_beside_passed_on_and_a_session_it_lost_to_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_first, second) = skiff_holding_two(&socket);
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let (given, was) = on_trial(&socket, &second, true).await;
    // One of the two doesn't come through the restart.
    ends(&held_of(&socket), "one");
    let ended = settle(&given, &was, async { Ok(()) }).await;
    assert_eq!(ended.ended, "took", "its health passes: {ended:?}");
    let said = stood(&socket).await;
    assert_eq!(
        (
            &said["passed_on"],
            &said["kept"],
            &said["before"],
            &said["now"]
        ),
        (&json!(true), &json!(false), &json!(2), &json!(1)),
        "tern passed it on, and a session held before isn't held as its health passes: {said}"
    );
    // One that starts after makes the counts even and mends nothing.
    holds(&held_of(&socket), "three");
    let later = stood(&socket).await;
    assert_eq!(
        (&later["kept"], &later["before"], &later["now"]),
        (&json!(false), &json!(2), &json!(2)),
        "the session lost is lost, whatever the room holds since: {later}"
    );
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

// Z3U3FS 53ade50b: `proved` must never move onto a main some room
// went back from, so a room that went back says which build, by its
// commit, and says no take of the build it went back to.
#[tokio::test]
async fn a_room_that_went_back_says_the_build_it_went_back_from_and_no_take_of_the_one_it_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (first, second) = skiff_holding_two(&socket);
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let (given, was) = on_trial(&socket, &second, false).await;
    let ended = settle(&given, &was, async { Err("no socket".to_owned()) }).await;
    assert_eq!(ended.ended, "pointed back", "its health fails: {ended:?}");
    // Asked before it restarts, it runs the build its trial failed on.
    let said = stood(&socket).await;
    assert_eq!(
        (&said["path"], &said["proved"], &said["went_back"]),
        (&json!(second), &Value::Null, &Value::Null),
        "still the build taken, never proved: {said}"
    );
    runs(&socket, &first);
    assert_eq!(started(&given), Started::Standing);
    let said = stood(&socket).await;
    let back = &said["went_back"];
    assert!(
        is_a_time(&back["at"]),
        "when its link was pointed back: {said}"
    );
    assert_eq!(
        said,
        json!({"machine": "skiff", "at": said["at"], "path": first,
            "commit": commit('1'), "revision": 1_796_605_410_u64, "since": said["since"],
            "took": null, "passed_on": null, "proved": null, "restarts": null,
            "went_back": {"from": second, "commit": commit('2'), "at": back["at"],
                "why": "its health failed: no socket"},
            "before": null, "now": 2, "lender": null, "kept": null}),
        "the build gone back from, with its commit and why, and null for a take"
    );
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}
