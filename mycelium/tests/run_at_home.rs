//! What `mycelium run` and `mycelium start` say where their node
//! refuses a strictly fenced run or start that names no folder and
//! would begin at home, each run as its own process against a stand-in
//! node, and the call that refusal names run after it against the same
//! stand-in, to read that it answers.
//!
//! A refusal ends with the call that works from where its asker
//! stands. These are the node's, said to an asker at the realm's
//! own socket, so the call each names is run letter for letter with
//! what the refused ask was given.

use std::path::Path;
use std::process::Command;

use mycelium::hold::start::{Needs, begins_strictly};
use serde_json::Value;

mod called;
mod stand_in;

/// What the node on tern answers a strictly fenced run that names no
/// folder and is told no scratch.
const AT_HOME: &str = "tern would begin this run at home, which its strict fence won't let it \
     write, so the run must name the folder of the work it's for: \
     `mycelium run --folder DIR -- COMMAND`";

/// What the node on tern answers a strictly fenced start that names
/// no folder, in the words the node itself refuses one by.
fn start_at_home() -> String {
    begins_strictly(None, Needs::AwayFromHome, Path::new("/home/tern"), "tern")
        .expect_err("a strict start naming no folder is refused")
}

/// What the stand-in answers a start that names a folder: a program
/// held on tern.
const HELD: &str = r#"{"Ok":{"Started":{"machine":"tern","held":"h1","attach":["true"]}}}"#;

/// What the stand-in says of `ask`: each run naming no folder refused
/// as [`AT_HOME`] and each start naming none as [`start_at_home`], any
/// other run said to run on tern and end well, and any other start
/// said to be held there.
fn answers(ask: &Value) -> Vec<String> {
    let run = ask["Run"].is_object();
    let act = if run { &ask["Run"] } else { &ask["Start"] };
    match (run, act["folder"].is_null()) {
        (true, true) => vec![serde_json::json!({ "Err": AT_HOME }).to_string()],
        (false, true) => vec![serde_json::json!({ "Err": start_at_home() }).to_string()],
        (true, false) => stand_in::ran(),
        (false, false) => vec![HELD.to_owned()],
    }
}

/// `mycelium run -- true`, or `mycelium start -- true` where `act` is
/// `start`, asked in `dir` as a session where a node serves it asks.
fn naming_no_folder(act: &str, dir: &Path) -> Command {
    stand_in::asking(&[act, "--", "true"], dir)
}

// A strictly fenced run that named no folder began at home and ended
// 126 in its launcher's words, which name no call. Its node refuses
// it before anything runs: the command ends as a run that never ran
// does, saying the node's words whole, and the call they name, run
// as they write it, names a folder and is answered as run.
#[test]
fn a_run_refused_at_home_says_the_call_that_names_a_folder_and_it_runs() {
    let (dir, asked) = stand_in::harbour(answers);
    let mut refused = naming_no_folder("run", dir.path());
    let ran = refused.output().expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert_eq!(
        (ran.status.code(), said.as_str()),
        (Some(255), format!("mycelium: {AT_HOME}\n").as_str()),
        "it never ran, and says the node's words whole"
    );
    assert!(ran.stdout.is_empty(), "and prints nothing: {ran:?}");

    let ran = called::called(&said, &refused);
    assert!(
        ran.status.success(),
        "the call it names is answered as run: {ran:?}"
    );
    let asks = asked.lock().expect("the asks kept").clone();
    let [first, second] = asks.as_slice() else {
        panic!("the node is asked twice, once by each call: {asks:?}");
    };
    assert_eq!(
        (&first["Run"]["folder"], &first["Run"]["command"]),
        (&Value::Null, &serde_json::json!(["true"])),
        "the run refused named no folder"
    );
    let here = std::env::current_dir().expect("this test stands in a folder");
    assert_eq!(
        (&second["Run"]["folder"], &second["Run"]["command"]),
        (
            &serde_json::json!(here.join("DIR")),
            &serde_json::json!(["COMMAND"])
        ),
        "and the call named asks a run of its command in the folder it names, from where it is run"
    );
}

// A strictly fenced start that names no folder is refused by its
// node before anything begins. The command prints the node's answer
// whole, and the call its words name, run as they write it, names a
// folder and is answered as held.
#[test]
fn a_start_refused_at_home_says_the_call_that_names_a_folder_and_it_starts() {
    let (dir, asked) = stand_in::harbour(answers);
    let mut refused = naming_no_folder("start", dir.path());
    let ran = refused.output().expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    let answered: Value = serde_json::from_str(&printed).unwrap_or(Value::Null);
    let why = start_at_home();
    assert_eq!(
        answered,
        serde_json::json!({ "Err": why }),
        "it prints the node's refusal whole: {ran:?}"
    );

    let ran = called::called(&why, &refused);
    assert!(
        ran.status.success(),
        "the call it names is answered: {ran:?}"
    );
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    let answered: Value = serde_json::from_str(&printed).unwrap_or(Value::Null);
    let held = &answered["Ok"]["Started"];
    assert_eq!(
        (&held["machine"], &held["held"]),
        (&serde_json::json!("tern"), &serde_json::json!("h1")),
        "and prints the program held as the node answered it: {printed}"
    );
    let asks = asked.lock().expect("the asks kept").clone();
    let [first, second] = asks.as_slice() else {
        panic!("the node is asked twice, once by each call: {asks:?}");
    };
    assert_eq!(
        (&first["Start"]["folder"], &first["Start"]["command"]),
        (&Value::Null, &serde_json::json!(["true"])),
        "the start refused named no folder"
    );
    let here = std::env::current_dir().expect("this test stands in a folder");
    assert_eq!(
        (&second["Start"]["folder"], &second["Start"]["command"]),
        (
            &serde_json::json!(here.join("DIR")),
            &serde_json::json!(["COMMAND"])
        ),
        "and the call named asks a start of its command in the folder it names"
    );
}
