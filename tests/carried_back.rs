//! `mycelium carry QUEST --to` the machine it is typed on, run as its
//! own process against a stand-in node: with no `--why` it asks that
//! node the one-act carry a launcher asks and runs no step, and with
//! one, or to another machine, it asks no such carry, but where that
//! node's sessions say the quest's run on one other machine: then,
//! with no `--why`, it asks its node whatever machine `--to` names.
//!
//! Round council-20261208T112535582-000001 (F1, F3, F7, F24): the
//! ask and the words were tested apart, and nothing ran the line that
//! chooses between them, so it could have been turned about with
//! every test still passing; and a refusal left its `find` line
//! saying `doing`, with no line after it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

const QUEST: &str = "QEST-20261115-HARBOR";

/// A stand-in node at `socket` whose realm holds no session
/// ([`node_saying`]).
fn node(socket: &Path, carried: &'static str) -> Arc<Mutex<Vec<String>>> {
    node_saying(socket, carried, "")
}

/// HARBOR's session of the quest as a node says it, busy on `machine`.
fn harbour_on(machine: &str) -> String {
    json!({
        "id": "s-harbour", "address": "HARBOR", "machine": machine, "groups": [],
        "state": "busy", "quest": QUEST, "at": "2026-12-09T17:00:00Z",
    })
    .to_string()
}

/// A stand-in node at `socket`, which keeps each line it hears in the
/// order heard. It answers a launcher's hello; its carry with
/// `carried`, a line of the daemon interface; a wire ask for the
/// realm's sessions with `sessions`, each a session as a node says
/// it, with a comma between; and any other line with a refusal.
fn node_saying(socket: &Path, carried: &'static str, sessions: &str) -> Arc<Mutex<Vec<String>>> {
    let sessions = format!(r#"{{"Ok":{{"Sessions":[{sessions}]}}}}"#);
    let listener = UnixListener::bind(socket).expect("the stand-in's socket bound");
    let heard = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&heard);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let (kept, sessions) = (Arc::clone(&kept), sessions.clone());
            std::thread::spawn(move || {
                let reading = stream.try_clone().expect("its other half");
                for line in BufReader::new(reading).lines() {
                    let Ok(line) = line else { return };
                    let answer = if line.contains(r#""ask":"hello""#) {
                        r#"{"id":0,"version":1,"kinds":{}}"#
                    } else if line.contains(r#""ask":"carry""#) {
                        carried
                    } else if line == r#""Sessions""# {
                        &sessions[..]
                    } else {
                        r#"{"Err":"the stand-in answers no such ask"}"#
                    };
                    kept.lock().expect("what it heard").push(line);
                    if writeln!(stream, "{answer}").is_err() {
                        return;
                    }
                }
            });
        }
    });
    heard
}

/// `mycelium carry` of the quest on skiff with `args`, its folders
/// under `home` and its node's socket `socket`, told of no hold and no
/// worker socket: what it ended as and each line it printed.
fn carry(home: &Path, socket: &Path, args: &[&str]) -> (Output, Vec<Value>) {
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .args(["carry", QUEST, "--machine", "skiff"])
        .args(args)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("XDG_DATA_HOME", home.join("d"))
        .env("XDG_CACHE_HOME", home.join("k"))
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .env_remove("MYCELIUM_HELD")
        .env_remove("PI_SESSION_ID")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap_or_else(|_| panic!("no JSON: {line}")))
        .collect();
    (ran, printed)
}

/// The lines `heard` holds that ask a node a carry in one act.
fn carries_asked(heard: &Arc<Mutex<Vec<String>>>) -> Vec<Value> {
    heard
        .lock()
        .expect("what it heard")
        .iter()
        .filter(|line| line.contains(r#""ask""#))
        .map(|line| serde_json::from_str(line).expect("an ask"))
        .collect()
}

#[test]
fn a_carry_typed_to_its_own_machine_asks_its_node_and_no_other_carry_does() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node(
        &socket,
        r#"{"id":1,"carried":{"sessions":[{"session":"s-harbour","machine":"skiff"}]}}"#,
    );

    let (ran, printed) = carry(home.path(), &socket, &["--to", "skiff"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "the node carried it: {said}");
    assert_eq!(
        carries_asked(&heard),
        [
            json!({"id": 0, "ask": "hello"}),
            json!({"id": 1, "ask": "carry", "quest": QUEST, "to": "skiff"}),
        ],
        "its node is asked as a launcher asks: a hello, then the carry"
    );
    assert_eq!(
        heard.lock().expect("what it heard").len(),
        2,
        "and nothing else, so no step ran here"
    );
    let [first, last] = printed.as_slice() else {
        panic!("a line saying it asks, then the node's answer: {printed:?}");
    };
    assert_eq!(
        (&first["step"], &first["state"]),
        (&json!("find"), &json!("doing")),
        "it says first that it asks its node: {first}"
    );
    assert!(
        first["said"]
            .as_str()
            .is_some_and(|said| said.contains("ending this command doesn't stop it")),
        "and that the carry is the node's, not the command's: {first}"
    );
    assert_eq!(
        last,
        &json!({"sessions": [{"session": "s-harbour", "machine": "skiff"}]}),
        "and last where its sessions went, as the node said it"
    );

    // An ordered carry to this machine, and the person's to another,
    // run a carry's steps as they did and ask no node a carry.
    heard.lock().expect("what it heard").clear();
    for args in [
        &["--to", "skiff", "--why", "skiff is short of memory"][..],
        &["--to", "tern"][..],
    ] {
        let (ran, _) = carry(home.path(), &socket, args);
        assert!(!ran.status.success(), "{args:?} carries nothing: {ran:?}");
    }
    assert!(
        carries_asked(&heard).is_empty(),
        "and neither asks the node a carry in one act"
    );
    assert!(
        !heard.lock().expect("what it heard").is_empty(),
        "though each asked the node as a carry's steps do"
    );
}

#[test]
fn a_carry_typed_to_its_own_machine_that_its_node_refuses_says_its_find_failed() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let _heard = node(
        &socket,
        r#"{"id":1,"error":{"code":"refused","message":"no link reaches tern now"}}"#,
    );

    let (ran, printed) = carry(home.path(), &socket, &["--to", "skiff"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains("no link reaches tern now"),
        "it fails in the node's own words: {said}"
    );
    let [first, last] = printed.as_slice() else {
        panic!("a line saying it asks, then one saying that failed: {printed:?}");
    };
    assert_eq!(first["state"], "doing", "it says first that it asks");
    assert_eq!(
        last,
        &json!({"step": "find", "state": "failed", "said": "no link reaches tern now"}),
        "and closes the step it opened with why, as every carry does"
    );
}

// Until 9 December 2026 the person's carry asked its node only where
// `--to` named the machine it was typed on. Typed at home for a quest
// whose seat runs on a room, to the room beside it, it ran a carry's
// steps at home, found no session there and went on with what the
// quest left at home: no word typed at home moved a room's seat to
// another room, though the node's one-act carry has that room carry
// it wherever it is asked to (a lead's order of that day, on the
// person's «do we not have a way to do that yet?»).
#[test]
fn a_carry_typed_where_its_sessions_run_on_one_other_machine_asks_its_node_for_any_machine() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node_saying(
        &socket,
        r#"{"id":1,"carried":{"sessions":[{"session":"s-harbour","machine":"wren"}]}}"#,
        &harbour_on("tern"),
    );

    let (ran, printed) = carry(home.path(), &socket, &["--to", "wren"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "the node had it carried: {said}");
    assert_eq!(
        carries_asked(&heard),
        [
            json!({"id": 0, "ask": "hello"}),
            json!({"id": 1, "ask": "carry", "quest": QUEST, "to": "wren"}),
        ],
        "its node is asked as a launcher asks, for the machine `--to` names"
    );
    assert_eq!(
        *heard.lock().expect("what it heard"),
        [
            r#""Sessions""#.to_owned(),
            json!({"id": 0, "ask": "hello"}).to_string(),
            json!({"id": 1, "ask": "carry", "quest": QUEST, "to": "wren"}).to_string(),
        ],
        "after its sessions and nothing else, so no step ran here"
    );
    let [first, last] = printed.as_slice() else {
        panic!("a line saying it asks, then the node's answer: {printed:?}");
    };
    assert_eq!(
        first,
        &json!({
            "step": "find",
            "state": "doing",
            "said": format!(
                "asking skiff's node to have {QUEST} carried to wren from tern, the machine \
                 its sessions run on; the node carries it, so ending this command doesn't \
                 stop it"
            ),
        }),
        "it says first that it asks its node, naming where from and where to"
    );
    assert_eq!(
        last,
        &json!({"sessions": [{"session": "s-harbour", "machine": "wren"}]}),
        "and last where its sessions went, as the node said it"
    );
}

#[test]
fn a_carry_its_node_refuses_to_have_carried_between_two_others_says_its_find_failed() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let _heard = node_saying(
        &socket,
        r#"{"id":1,"error":{"code":"refused","message":"no link reaches tern now"}}"#,
        &harbour_on("tern"),
    );

    let (ran, printed) = carry(home.path(), &socket, &["--to", "wren"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains("no link reaches tern now"),
        "it fails in the node's own words: {said}"
    );
    let [first, last] = printed.as_slice() else {
        panic!("a line saying it asks, then one saying that failed: {printed:?}");
    };
    assert_eq!(first["state"], "doing", "it says first that it asks");
    assert_eq!(
        last,
        &json!({"step": "find", "state": "failed", "said": "no link reaches tern now"}),
        "and closes the step it opened with why, as every carry does"
    );
}

// What the change of 9 December 2026 left as it was: where the node's
// sessions say the quest's run on the machine typed on, on several
// machines or on one the node can't say, the carry's own steps run
// where it is typed and say which, and no node is asked a carry in
// one act; an ordered carry never asks one, wherever they run.
#[test]
fn a_carry_whose_sessions_run_here_or_on_several_machines_runs_its_own_steps() {
    let home = tempfile::tempdir().expect("a home");
    let here = harbour_on("skiff");
    let several = format!("{},{}", harbour_on("tern"), harbour_on("kestrel"));
    let unread = "{";
    let elsewhere = harbour_on("tern");
    let cases = [
        ("here", &here[..], &["--to", "wren"][..]),
        ("several", &several[..], &["--to", "wren"][..]),
        ("unread", unread, &["--to", "wren"][..]),
        (
            "ordered",
            &elsewhere[..],
            &["--to", "wren", "--why", "tern is short of memory"][..],
        ),
    ];
    for (name, sessions, args) in cases {
        let socket = home.path().join(format!("{name}.sock"));
        let heard = node_saying(&socket, r#"{"id":1,"carried":{"sessions":[]}}"#, sessions);
        let (ran, printed) = carry(home.path(), &socket, args);
        assert!(!ran.status.success(), "{name} carries nothing: {ran:?}");
        assert!(
            carries_asked(&heard).is_empty(),
            "{name}: no node is asked a carry in one act"
        );
        assert_eq!(
            printed.first().map(|line| &line["said"]),
            Some(&json!(format!("finding {QUEST}'s sessions here"))),
            "{name}: a carry's own steps run where it is typed: {printed:?}"
        );
    }
}

/// A carry to the machine a quest's sessions already run on, typed on
/// another machine, moves no session: its own steps run where it is
/// typed, with what the quest left there, as before 9 December 2026.
/// Asked of the node, that machine would refuse it at its first step,
/// its sessions being there already, and the node asked might give
/// it a seat on the quest on the way.
#[test]
fn a_carry_to_the_machine_its_sessions_run_on_runs_its_own_steps() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node_saying(
        &socket,
        r#"{"id":1,"carried":{"sessions":[]}}"#,
        &harbour_on("tern"),
    );
    let (ran, printed) = carry(home.path(), &socket, &["--to", "tern"]);
    assert!(
        carries_asked(&heard).is_empty(),
        "no node is asked a carry in one act: {ran:?}"
    );
    assert_eq!(
        printed.first().map(|line| &line["said"]),
        Some(&json!(format!("finding {QUEST}'s sessions here"))),
        "a carry's own steps run where it is typed: {printed:?}"
    );
    assert!(
        !printed.iter().any(|line| line["said"]
            .as_str()
            .is_some_and(|said| said.contains("node to have"))),
        "no line says a node was asked: {printed:?}"
    );
}
