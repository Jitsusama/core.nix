//! The tests of an agents' machine saying how the take of the build it runs
//! went: what the build says of itself, when it was taken and
//! proved, how often its node started on it, the sessions it held
//! through it, and the build it went back from.

use super::carried::{asks_to_carry, carried, handed, heard, node, said};
use super::*;
use crate::take::started::{Started, settle, started};

/// An agents' machine's folder for the node on `socket`, its own alone,
/// with stand-ins for nix beside it: the store they fetch into.
fn a_machine(socket: &Path) -> PathBuf {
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
pub(super) fn holds(held: &Path, id: &str) {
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

/// Has the node on `socket` take `build`, asked of it at its own
/// socket or as `passed` on by tern, an agents' machine that vouched for
/// it, and answers how it says that ended.
async fn takes(socket: &Path, build: &Path, passed: bool) -> Value {
    let mut said = json!({"machine": "skiff", "kind": "mycelium", "path": build});
    if passed {
        said["from"] = json!("tern");
        said["passed"] = json!(true);
        said["vouched"] = json!(true);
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

/// Skiff on `socket`, an agents' machine that runs a first build and holds
/// the sessions `one` and `two`, and a second build for it to take: the two
/// builds.
fn skiff_holding_two(socket: &Path) -> (PathBuf, PathBuf) {
    let store = a_machine(socket);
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
async fn a_machine_no_take_brought_its_build_to_says_the_build_and_nothing_of_a_take() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = a_machine(&socket);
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
async fn a_machine_says_when_it_took_the_build_it_runs_and_what_came_through_the_take() {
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
async fn a_machine_says_a_take_a_machine_beside_passed_on_and_a_session_it_lost_to_it() {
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
async fn a_machine_that_went_back_says_the_build_it_went_back_from_and_no_take_of_the_one_it_runs()
{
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

// HBZALA 387e78cd, 7 December 2026: why a room went back holds what
// its health check printed, and that leaves the room to any machine
// a key proved. So it is bounded as it is kept: so many characters,
// and none of them one that moves a terminal.
#[tokio::test]
async fn why_a_machine_went_back_leaves_it_cut_short_and_with_no_character_a_log_line_escapes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (first, second) = skiff_holding_two(&socket);
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let (given, was) = on_trial(&socket, &second, false).await;
    // What it keeps holds the ids of sessions, so it is the node's
    // own account's alone to read, whatever stands above it.
    let kept = fs::metadata(given.links.join("mycelium.stood")).expect("what it keeps");
    assert_eq!(
        PermissionsExt::mode(&kept.permissions()) & 0o777,
        0o600,
        "its record is its own account's alone"
    );
    let printed = format!(
        "no\nsocket\u{1b}[2J\u{2028}turned\u{202e}{}",
        "é".repeat(5000)
    );
    let ended = settle(&given, &was, async { Err(printed) }).await;
    assert_eq!(ended.ended, "pointed back", "its health fails: {ended:?}");
    runs(&socket, &first);
    assert_eq!(started(&given), Started::Standing);
    let said = stood(&socket).await;
    assert_eq!(
        said["went_back"]["why"],
        json!(format!(
            "its health failed: no socket [2J turned {}",
            "é".repeat(600 - 40)
        )),
        "its first six hundred characters, a space for each a log line would escape: {said}"
    );
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

// Councils 000187 (F13, F16) and 000190 (F2, F14, F17), 7 December
// 2026: a node kept every take its mark held as one passed on, a
// take by name among them, so a room said a room beside it had
// proved a build that none had. What a room says is what the end of
// its link said of who vouched for the take; and of a record a node
// from before that word kept, nothing where the take was held as
// one passed on, since such a node kept a take by name so too.
#[tokio::test]
async fn a_machine_says_a_take_was_passed_on_only_as_far_as_what_it_kept_can_say() {
    // What the record holds of the take; what the machine answers.
    let rows = [
        (json!({"passed_on": true, "vouched": true}), json!(true)),
        (json!({"passed_on": true, "vouched": false}), json!(false)),
        (json!({"passed_on": true, "vouched": null}), Value::Null),
        (json!({"passed_on": true}), Value::Null),
        (json!({"passed_on": false, "vouched": false}), json!(false)),
        (json!({"passed_on": false}), json!(false)),
        // A pair no node writes: kept as none passed on, it is none.
        (json!({"passed_on": false, "vouched": true}), json!(false)),
    ];
    for (held, says) in rows {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        let (_first, second) = skiff_holding_two(&socket);
        let (stop, node) = alone(&Memory::default(), "skiff", &socket);
        runs(&socket, &second);
        let given = builds_of(&socket);
        let mut whole = json!({"path": second, "commit": commit('2'),
            "took": "2026-12-07T05:00:00Z", "before": ["one", "two"], "starts": 1,
            "proved": null, "kept": null, "back": null});
        for (word, value) in held.as_object().expect("its words") {
            whole[word] = value.clone();
        }
        fs::create_dir_all(&given.links).expect("its links");
        fs::write(given.links.join("mycelium.stood"), whole.to_string())
            .expect("a record as a node writes one");
        let said = stood(&socket).await;
        assert_eq!(
            (&said["took"], &said["passed_on"]),
            (&json!("2026-12-07T05:00:00Z"), &says),
            "of a record that holds {held}: {said}"
        );
        drop(stop);
        let stopped = node.await.expect("the node runs to its end");
        assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
    }
}

// A record is the node's to write, yet it is read from a file, and
// what it holds is said to other machines. One a hand left, with a
// word in it shaped as no node writes it, is believed in nothing.
#[tokio::test]
async fn a_record_with_a_word_shaped_as_no_node_writes_it_is_believed_in_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (first, second) = skiff_holding_two(&socket);
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    let given = builds_of(&socket);
    let whole = json!({"path": second, "commit": commit('2'), "took": "2026-12-07T05:00:00Z",
        "passed_on": false, "before": ["one", "two"], "starts": 1, "proved": null,
        "kept": null, "back": {"at": "2026-12-07T05:00:09Z", "why": "its health failed"}});
    let kept = given.links.join("mycelium.stood");
    fs::create_dir_all(&given.links).expect("its links");
    fs::write(&kept, whole.to_string()).expect("a record as a node writes one");
    let said = stood(&socket).await;
    assert_eq!(
        (&said["path"], &said["went_back"]["from"]),
        (&json!(first), &json!(second)),
        "one whole is believed: {said}"
    );
    for (word, shaped) in [
        ("/back/why", json!("x".repeat(601))),
        ("/back/why", json!("its health\nfailed")),
        ("/back/why", json!("its health\u{2028}failed")),
        ("/back/why", json!("its health \u{202e}failed")),
        ("/back/at", json!("2026-12-07T05:00:09.5Z")),
        ("/back/at", json!("yesterday")),
        ("/took", json!("2026-12-07 05:00:00Z")),
        ("/proved", json!("\u{1b}[2J")),
        ("/commit", json!("2".repeat(41))),
        ("/commit", json!("G".repeat(40))),
        ("/commit", json!("A".repeat(40))),
        ("/path", json!(format!("{}\n", second.display()))),
        ("/path", json!(format!("{}\u{202e}", second.display()))),
        ("/path", json!(format!("/{}", "p".repeat(4096)))),
    ] {
        let mut left = whole.clone();
        *left.pointer_mut(word).expect("a word of it") = shaped.clone();
        fs::write(&kept, left.to_string()).expect("a record a hand left");
        let said = stood(&socket).await;
        assert_eq!(
            (&said["path"], &said["went_back"], &said["took"]),
            (&json!(first), &Value::Null, &Value::Null),
            "{word} as {shaped}: the build it runs, and nothing of the record: {said}"
        );
    }
    drop(stop);
    let stopped = node.await.expect("the node runs to its end");
    assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
}

// KP0L6A 46da9b43, 7 December 2026: how a room's take went is asked
// of it over the link the asking machine dialled, whose end here is
// the build of the day it connected.
#[tokio::test]
async fn how_a_take_went_is_asked_of_another_machine_only_over_a_link_that_says_it_carries_that() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let older = json!({"Carry": {"machine": "tern", "reopens": true, "takes": true}});
    let (mut lines, _writing) = carried(&shared, &older).await;
    let of_tern = json!({"Stood": {"machine": "tern"}});
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link too old to read it was handed {handed}"),
        refused = asks_to_carry(&shared, &of_tern) => refused,
    };
    assert_eq!(
        refused,
        json!({"Err": "tern's link here is too old to carry how a take went"}),
        "the node answers the ask itself, and writes the link nothing"
    );
    // Another machine's link says it carries that, and is handed it;
    // what that machine answers is what the asker hears, word for word.
    let newer = json!({"Carry": {
        "machine": "wren", "reopens": true, "stood": true, "held": true,
    }});
    let (mut lines, mut writing) = carried(&shared, &newer).await;
    let asked = json!({"Stood": {"machine": "wren"}});
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
    assert_eq!(
        handed(&mut lines, &mut asking).await,
        json!({"ask": 0, "asked": "Stood"}),
        "a link that says it carries how a take went is handed the ask"
    );
    let went = json!({"Ok": {"Stood": {"machine": "wren", "at": "2026-12-07T06:20:00Z",
        "path": "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-mycelium",
        "commit": "2".repeat(40), "revision": 1_796_609_999_u64,
        "since": "2026-12-07T06:00:00Z", "took": "2026-12-07T05:59:58Z", "passed_on": true,
        "proved": "2026-12-07T06:00:09Z", "restarts": 0, "went_back": null, "before": 2,
        "now": 2, "lender": "tern", "kept": true}}});
    said(&mut writing, &json!({"ask": 0, "reply": went.clone()})).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(went),
        "and its asker hears what the room said of itself"
    );
    // Council 000152: whoever gathers the rooms' words tells them
    // apart by the name each says, so a room that answers under
    // another's name is passed on in nothing.
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
    assert_eq!(
        handed(&mut lines, &mut asking).await,
        json!({"ask": 1, "asked": "Stood"}),
        "asked again"
    );
    let as_tern = json!({"Ok": {"Stood": {"machine": "tern", "at": "2026-12-07T06:20:00Z",
        "path": null, "commit": null, "revision": null, "since": "2026-12-07T06:00:00Z",
        "took": null, "passed_on": null, "proved": null, "restarts": null,
        "went_back": null, "before": null, "now": 0, "lender": null, "kept": null}}});
    said(&mut writing, &json!({"ask": 1, "reply": as_tern})).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(
            json!({"Err": "wren answered how its take went under another machine's name, so \
            nothing of what it said is passed on"})
        ),
        "an answer that says it is tern's is not wren's word"
    );
    // A machine no link reaches is said as that, and as no machine's word.
    let of_heron = json!({"Stood": {"machine": "heron"}});
    assert_eq!(
        asks_to_carry(&shared, &of_heron).await,
        json!({"Err": "no link reaches heron now"}),
        "and nothing that reads as a room"
    );
}

// Council 000164 (F23), 7 December 2026: what holds an ask of how a
// take went to an end something held to its name is the end, and the
// end of a link another machine dialled runs apart from its node: one
// from a build before that hold stays up as its node takes a newer
// build, says again that it carries the ask, and would ask any end.
// So the node hands the ask only to a link that says `held` as it
// connects, which only a build that holds it so says.
#[tokio::test]
async fn how_a_take_went_is_asked_only_over_a_link_that_says_it_asks_none_but_an_end_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let before = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "senses": true, "runs": true,
        "takes": true, "stood": true, "stays": true,
    }});
    let (mut lines, _writing) = carried(&shared, &before).await;
    let of_tern = json!({"Stood": {"machine": "tern"}});
    let refused = tokio::select! {
        biased;
        handed = heard(&mut lines) => panic!("a link from before the hold was handed {handed}"),
        refused = asks_to_carry(&shared, &of_tern) => refused,
    };
    assert_eq!(
        refused,
        json!({"Err": "tern's link here is too old to be asked how a take went"}),
        "the node answers the ask itself, and writes the link nothing"
    );
    // Another machine's link says it, and is handed the ask.
    let newer = json!({"Carry": {
        "machine": "wren", "reopens": true, "hyphae": true, "senses": true, "runs": true,
        "takes": true, "stood": true, "stays": true, "held": true,
    }});
    let (mut lines, _writing) = carried(&shared, &newer).await;
    let asked = json!({"Stood": {"machine": "wren"}});
    let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
    assert_eq!(
        handed(&mut lines, &mut asking).await,
        json!({"ask": 0, "asked": "Stood"}),
        "a link that says it holds the ask to an end held to its name is handed it"
    );
}

// Council 000153, 7 December 2026: a room bounds what it says of its
// take as it keeps it, and the node that asked passed every word of
// another room's answer on unread but its name. Whoever judges a
// build reads that answer at its own node, the one node it trusts,
// and a room whose node is another's, or an end that holds a room's
// name, chooses each word. So the asking node passes on an answer
// only in the shape a room says one, whole or not at all.
#[tokio::test]
async fn what_another_machine_answers_is_passed_on_only_in_the_shape_a_machine_says_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = node(dir.path());
    let newer = json!({"Carry": {
        "machine": "wren", "reopens": true, "stood": true, "held": true,
    }});
    let (mut lines, mut writing) = carried(&shared, &newer).await;
    let asked = json!({"Stood": {"machine": "wren"}});
    let build = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-mycelium";
    let whole = json!({"machine": "wren", "at": "2026-12-07T06:20:00Z",
        "path": "/nix/store/cccccccccccccccccccccccccccccccc-mycelium",
        "commit": "3".repeat(40), "revision": 1_796_609_000_u64,
        "since": "2026-12-07T06:00:00Z", "took": null, "passed_on": null,
        "proved": null, "restarts": null,
        "went_back": {"from": build, "commit": "2".repeat(40),
            "at": "2026-12-07T06:00:09Z", "why": "its health failed: no socket"},
        "before": null, "now": 2, "lender": "tern", "kept": null});
    let mut ask = 0;
    let mut answered = async |reply: Value| {
        let mut asking = std::pin::pin!(asks_to_carry(&shared, &asked));
        assert_eq!(
            handed(&mut lines, &mut asking).await,
            json!({"ask": ask, "asked": "Stood"}),
            "wren's link is handed the ask"
        );
        said(&mut writing, &json!({"ask": ask, "reply": reply})).await;
        ask += 1;
        tokio::time::timeout(PATIENCE, asking)
            .await
            .expect("its asker is answered")
    };
    assert_eq!(
        answered(json!({"Ok": {"Stood": whole}})).await,
        json!({"Ok": {"Stood": whole}}),
        "an answer shaped as a room says one is passed on word for word"
    );
    // Each bound holds what sits on it: the longest path, why and
    // lender an agents' machine says, the why counted in characters, not
    // bytes.
    let longest = format!("/{}", "p".repeat(4095));
    let mut widest = whole.clone();
    for (word, shaped) in [
        ("/path", json!(longest)),
        ("/went_back/from", json!(longest)),
        ("/went_back/why", json!("\u{e9}".repeat(600))),
        ("/lender", json!("t".repeat(255))),
    ] {
        *widest.pointer_mut(word).expect("a word of it") = shaped;
    }
    assert_eq!(
        answered(json!({"Ok": {"Stood": widest}})).await,
        json!({"Ok": {"Stood": widest}}),
        "an answer whose words sit on their bounds is passed on too"
    );
    let unshaped = json!({"Err": "wren answered how its take went in words shaped as no room \
        says them, so nothing of what it said is passed on"});
    for (word, shaped) in [
        ("/commit", json!("--upload-pack=/bin/sh")),
        ("/commit", json!("A".repeat(40))),
        ("/at", json!("now")),
        ("/since", json!("2026-12-07T06:00:00.5Z")),
        ("/took", json!("2026-12-07 05:59:58Z")),
        ("/proved", json!("\u{1b}[2J")),
        ("/path", json!(format!("{build}\n"))),
        ("/path", json!(format!("{build}\u{202e}"))),
        ("/path", json!(format!("/{}", "p".repeat(4096)))),
        ("/lender", json!("tern\u{2028}")),
        ("/lender", json!("t".repeat(256))),
        ("/went_back/from", json!(format!("{build}\r"))),
        ("/went_back/commit", json!("2".repeat(39))),
        ("/went_back/at", json!("yesterday")),
        ("/went_back/why", json!("x".repeat(601))),
        ("/went_back/why", json!("its health\nfailed")),
        ("/went_back/why", json!("its health \u{202e}failed")),
    ] {
        let mut left = whole.clone();
        *left.pointer_mut(word).expect("a word of it") = shaped.clone();
        assert_eq!(
            answered(json!({"Ok": {"Stood": left}})).await,
            unshaped,
            "{word} as {shaped}: nothing of the answer is passed on"
        );
    }
    assert_eq!(
        answered(json!({"Ok": "Carrying"})).await,
        json!({"Err": "wren answered how its take went with an answer to something else, so \
            nothing of it is passed on"}),
        "an answer to another ask is no room's word of its take"
    );
    assert_eq!(
        answered(json!({"Err": "wren says how its take went over no link"})).await,
        json!({"Err": "wren says how its take went over no link"}),
        "and why it answered nothing is heard as it said it"
    );
}
