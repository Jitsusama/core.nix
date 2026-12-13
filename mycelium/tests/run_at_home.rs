//! What `mycelium run` says where its node refuses a strictly fenced
//! run that names no folder and would begin at home, run as its own
//! process against a stand-in node, and the call that refusal names
//! run after it against the same stand-in, to read that it answers.
//!
//! The lead's rule of 11 December 2026: a refusal ends with the call
//! that works from where its asker stands. This one is the node's,
//! said to an asker at the realm's own socket, so the call it names
//! is run letter for letter with what the refused ask was given.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::Value;

mod called;

/// What the node on tern answers a strictly fenced run that names no
/// folder and is told no scratch.
const AT_HOME: &str = "tern would begin this run at home, which its strict fence won't let it \
     write, so the run must name the folder of the work it's for: \
     `mycelium run --folder DIR -- COMMAND`";

/// The asks a stand-in node was given, each as it read it.
type Asked = Arc<Mutex<Vec<Value>>>;

/// A stand-in node at `socket` that refuses each run naming no folder
/// as [`AT_HOME`], says of any other that it runs on tern and ended
/// well, and keeps each ask.
fn stood(socket: &Path) -> Asked {
    let listener = UnixListener::bind(socket).expect("the stand-in's socket");
    let asked: Asked = Arc::default();
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let mut writing = stream.try_clone().expect("the socket clones");
            let Some(Ok(line)) = BufReader::new(stream).lines().next() else {
                continue;
            };
            let ask: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
            let answers = if ask["Run"]["folder"].is_null() {
                vec![serde_json::json!({ "Err": AT_HOME }).to_string()]
            } else {
                vec![
                    r#"{"Ok":{"Running":{"machine":"tern"}}}"#.to_owned(),
                    r#"{"Exited":0}"#.to_owned(),
                ]
            };
            kept.lock().expect("the asks kept").push(ask);
            for answer in answers {
                let _ = writeln!(writing, "{answer}");
            }
        }
    });
    asked
}

/// A folder for one test, short enough for a socket two folders down,
/// with the stand-in answering at the realm's own socket in it.
fn harbour() -> (tempfile::TempDir, PathBuf, Asked) {
    const SHORT: usize = 40;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= SHORT)
        .unwrap_or_else(|| "/tmp".into());
    let dir = tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no folder in {}: {error}", within.display()));
    let runtime = dir.path().join("mycelium");
    std::fs::create_dir(&runtime).expect("the node's folder in the runtime folder");
    let socket = runtime.join("work.sock");
    let asked = stood(&socket);
    (dir, socket, asked)
}

/// `mycelium run -- true`, asked in `dir` of the realm the process is
/// held in, at that realm's own socket, as a session where a node
/// serves it asks, with nothing of the login this test runs in.
fn a_run_naming_no_folder(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["run", "--", "true"])
        .current_dir(dir)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .env("MYCELIUM_REALM", "work")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .stdin(Stdio::null());
    command
}

// A strictly fenced run that named no folder began at home and ended
// 126 in its launcher's words, which name no call. Its node refuses
// it before anything runs: the command ends as a run that never ran
// does, saying the node's words whole, and the call they name, run
// as they write it, names a folder and is answered as run.
#[test]
fn a_run_refused_at_home_says_the_call_that_names_a_folder_and_it_runs() {
    let (dir, _socket, asked) = harbour();
    let mut refused = a_run_naming_no_folder(dir.path());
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
