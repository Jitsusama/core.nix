//! `mycelium carry QUEST --to` the machine it is typed on, run as its
//! own process against a stand-in node: with no `--why` it asks that
//! node the one-act carry a launcher asks and runs no step, and with
//! one, or to another machine, it asks no such carry. Said with a
//! reason of a quest whose sessions run, it asks its node the carry
//! with that reason where they run on another machine or no session
//! runs the command, and runs its own steps where a session does.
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

/// A stand-in node at `socket`, which keeps each line it hears in the
/// order heard. It answers a launcher's hello; its carry with
/// `carried`, a line of the daemon interface; a wire ask for the
/// realm's sessions with none; and any other line with a refusal.
fn node(socket: &Path, carried: &'static str) -> Arc<Mutex<Vec<String>>> {
    node_holding(socket, carried, "")
}

/// As [`node`], its answer to a wire ask for the realm's sessions
/// holding `sessions`, each as the wire writes one.
fn node_holding(
    socket: &Path,
    carried: &'static str,
    sessions: &'static str,
) -> Arc<Mutex<Vec<String>>> {
    let held = format!(r#"{{"Ok":{{"Sessions":[{sessions}]}}}}"#);
    let listener = UnixListener::bind(socket).expect("the stand-in's socket bound");
    let heard = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&heard);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let kept = Arc::clone(&kept);
            let held = held.clone();
            std::thread::spawn(move || {
                let reading = stream.try_clone().expect("its other half");
                for line in BufReader::new(reading).lines() {
                    let Ok(line) = line else { return };
                    let answer = if line.contains(r#""ask":"hello""#) {
                        r#"{"id":0,"version":1,"kinds":{}}"#
                    } else if line.contains(r#""ask":"carry""#)
                        || line.contains(r#""ask":"carry-withdrawn""#)
                    {
                        carried
                    } else if line == r#""Sessions""# {
                        held.as_str()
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
/// under `home` and its node's socket `socket`, told of no hold, no
/// worker socket and no session that runs it: what it ended as and
/// each line it printed.
fn carry(home: &Path, socket: &Path, args: &[&str]) -> (Output, Vec<Value>) {
    carry_run_by(None, home, socket, args)
}

/// As [`carry`], run by the session `session` where one is named, as
/// its own pi names it to what it runs.
fn carry_run_by(
    session: Option<&str>,
    home: &Path,
    socket: &Path,
    args: &[&str],
) -> (Output, Vec<Value>) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command.env_remove("PI_SESSION_ID");
    if let Some(session) = session {
        command.env("PI_SESSION_ID", session);
    }
    let ran = command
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

// The steward's ruling of 16 December 2026 (WCJQSG 9893e521): the
// word by which a carry goes though nothing shows its sessions to be
// work is the person's alone, so it is a word of the person's carry
// and of no other. A carry said with a reason is an orchestrator's
// or a session's own, and the line that gives both is refused as it
// is read, before any node is asked.
#[test]
fn the_word_that_a_carry_goes_though_unshown_is_said_with_no_reason() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node(&socket, "");
    let args = [
        "--to",
        "tern",
        "--though-unshown",
        "--why",
        "wren has more room",
    ];
    let (ran, _) = carry(home.path(), &socket, &args);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains("'--though-unshown' cannot be used with"),
        "the line is refused for giving the word with a reason: {said}"
    );
    assert!(
        heard.lock().expect("what it heard").is_empty(),
        "and no node is asked anything"
    );
}

// The owner's order of 9 December 2026: a program on the machine
// that made the rooms asks a room's seat carried to the room beside
// by typing the carry with its reason. A carry's steps run where the
// sessions are, so run here they found none of a quest whose seat
// runs on a room; the node is asked instead, with the reason.
#[test]
fn a_carry_with_a_reason_of_a_quest_on_another_machine_asks_its_node_with_the_reason() {
    const ON_TERN: &str = concat!(
        r#"{"id":"s-harbour","address":"HARBOR","machine":"tern","groups":[],"#,
        r#""state":"busy","quest":"QEST-20261115-HARBOR","at":"2026-12-09T21:00:00Z"}"#,
    );
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node_holding(
        &socket,
        r#"{"id":1,"carried":{"step":"handed","state":"done","machine":"wren","handed":["HARBOR"]}}"#,
        ON_TERN,
    );
    let why = "wren has more room";
    let (ran, printed) = carry(home.path(), &socket, &["--to", "wren", "--why", why]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "the node had it carried: {said}");
    assert_eq!(
        carries_asked(&heard),
        [
            json!({"id": 0, "ask": "hello"}),
            json!({"id": 1, "ask": "carry", "quest": QUEST, "to": "wren", "why": why}),
        ],
        "its node is asked the carry with its reason, once"
    );
    assert_eq!(
        printed.last(),
        Some(
            &json!({"step": "handed", "state": "done", "machine": "wren",
                     "handed": ["HARBOR"]})
        ),
        "and what the node answered is its last line: {printed:?}"
    );
}

/// The quest's one session, standing on skiff, where the command is
/// typed, as the wire writes one.
const ON_SKIFF: &str = concat!(
    r#"{"id":"s-harbour","address":"HARBOR","machine":"skiff","groups":[],"#,
    r#""state":"busy","quest":"QEST-20261115-HARBOR","at":"2026-12-09T21:00:00Z"}"#,
);

// A machine declares the one unit its sessions leave by, and its
// node carries a quest's sessions off it at that unit's asking. The
// command asked its node only of a quest on another machine: typed
// by that unit of a quest whose sessions stand where it runs, it ran
// an orchestrator's steps itself, its steer came from no session,
// and no program moved a session off the machine it ran on.
#[test]
fn a_carry_with_a_reason_that_no_session_asks_of_a_quest_here_asks_its_node_with_the_reason() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node_holding(
        &socket,
        r#"{"id":1,"carried":{"step":"handed","state":"done","machine":"wren","handed":["HARBOR"]}}"#,
        ON_SKIFF,
    );
    let why = "skiff's sessions leave for the cloud";
    let (ran, printed) = carry(home.path(), &socket, &["--to", "wren", "--why", why]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "the node carried it: {said}");
    assert_eq!(
        carries_asked(&heard),
        [
            json!({"id": 0, "ask": "hello"}),
            json!({"id": 1, "ask": "carry", "quest": QUEST, "to": "wren", "why": why}),
        ],
        "its node is asked the carry with its reason, once, and judges who asks"
    );
    assert_eq!(
        printed.last(),
        Some(
            &json!({"step": "handed", "state": "done", "machine": "wren",
                     "handed": ["HARBOR"]})
        ),
        "and what the node answered is its last line: {printed:?}"
    );
}

// A program that empties a machine says for how many seconds the
// order of each carry stands through a refusal. Only a node waits
// an order out, so said with `--stands` the carry is its node's to
// ask whoever runs the command, a session among them, and the count
// goes in the ask as typed.
#[test]
fn a_carry_said_with_how_long_its_order_stands_asks_its_node_with_the_count() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node_holding(
        &socket,
        concat!(
            r#"{"id":1,"carried":{"step":"handed","state":"done","machine":"wren","#,
            r#""handed":["HARBOR"],"standsUntil":"2026-12-17T07:42:00.000Z"}}"#,
        ),
        ON_SKIFF,
    );
    let why = "skiff's sessions leave for the cloud";
    let args = ["--to", "wren", "--why", why, "--stands", "1200"];
    let (ran, printed) = carry_run_by(Some("s-harbour"), home.path(), &socket, &args);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "the node carried it: {said}");
    assert_eq!(
        carries_asked(&heard),
        [
            json!({"id": 0, "ask": "hello"}),
            json!({"id": 1, "ask": "carry", "quest": QUEST, "to": "wren", "why": why,
                   "stands": 1200}),
        ],
        "its node is asked the carry with its reason and the count, once"
    );
    assert_eq!(
        printed.last().map(|last| &last["standsUntil"]),
        Some(&json!("2026-12-17T07:42:00.000Z")),
        "and the last line says until when the order stands, as the node answered: {printed:?}"
    );
}

// The program takes back an order it left standing in an ask of its
// own, which a node from before one answers as none it knows. Said
// as a carry with no reason, such a node would carry the quest for
// the person's login.
#[test]
fn a_carry_said_withdrawn_asks_its_node_a_taking_back_and_no_carry() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node_holding(
        &socket,
        r#"{"id":1,"carried":{"step":"withdrawn","state":"done","machine":"wren","sessions":["HARBOR"]}}"#,
        ON_SKIFF,
    );
    let (ran, printed) = carry(home.path(), &socket, &["--to", "wren", "--withdrawn"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "the node took it back: {said}");
    assert_eq!(
        carries_asked(&heard),
        [
            json!({"id": 0, "ask": "hello"}),
            json!({"id": 1, "ask": "carry-withdrawn", "quest": QUEST, "to": "wren"}),
        ],
        "its node is asked the taking back, once, and nothing else"
    );
    assert_eq!(
        printed.last(),
        Some(
            &json!({"step": "withdrawn", "state": "done", "machine": "wren",
                     "sessions": ["HARBOR"]})
        ),
        "and what the node answered is its last line: {printed:?}"
    );
}

// A count no session holds an order for, and each pairing of words
// that says two things at once, is refused as the line is read,
// with no node asked.
#[test]
fn a_carry_typed_with_a_count_or_a_pairing_no_order_takes_asks_no_node() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node_holding(&socket, "", ON_SKIFF);
    let why = ["--why", "wren has more room"];
    let (range, both) = ("is not in 1..=3600", "cannot be used with");
    let lines: [(&[&str], &str); 7] = [
        (&[why[0], why[1], "--stands", "0"], range),
        (&[why[0], why[1], "--stands", "3601"], range),
        (&["--stands", "1200"], "--why <WHY>"),
        (&[why[0], why[1], "--itself", "--stands", "1200"], both),
        (&[why[0], why[1], "--withdrawn"], both),
        (&[why[0], why[1], "--stands", "1200", "--withdrawn"], both),
        (&["--though-unshown", "--withdrawn"], both),
    ];
    for (line, why) in lines {
        let args = [&["--to", "wren"], line].concat();
        let (ran, _) = carry(home.path(), &socket, &args);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            ran.status.code() == Some(64) && said.contains(why),
            "{line:?} is refused as the line is read, saying {why:?}: {said}"
        );
    }
    assert!(
        heard.lock().expect("what it heard").is_empty(),
        "and its node is asked nothing"
    );
}

// An orchestrator orders its quest carried from its own session,
// which its pi names to the command, and each session is told by
// the steer the node proves that orchestrator by. Its node carries
// for no session, so the command asks it no carry in one act.
#[test]
fn a_carry_with_a_reason_that_a_session_asks_of_a_quest_here_runs_its_own_steps() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let heard = node_holding(&socket, "", ON_SKIFF);
    let args = ["--to", "wren", "--why", "wren has more room"];
    let (ran, _) = carry_run_by(Some("s-orchestrator"), home.path(), &socket, &args);
    assert!(
        !ran.status.success(),
        "the stand-in takes no steer: {ran:?}"
    );
    assert!(
        carries_asked(&heard).is_empty(),
        "its node is asked no carry in one act"
    );
    assert!(
        !heard.lock().expect("what it heard").is_empty(),
        "though the node was asked as a carry's steps ask it"
    );
}
