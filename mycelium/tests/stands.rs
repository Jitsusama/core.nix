//! `mycelium stands` as its own process: how sessions stand on this
//! machine, asked by their ids of the node's own socket and, on a
//! worker, of the worker socket its session was told, by one line; a
//! line printed for each in the order asked, or the node's answer as
//! JSON; and a refusal said as it came, printing nothing.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

mod worker;

/// A socket at `path` that answers each line asked of it as a node
/// answers how sessions stand, keeping every line it was asked.
fn stand_in(path: &Path) -> Arc<Mutex<Vec<Value>>> {
    let listener = UnixListener::bind(path).expect("a socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut writing = stream.try_clone().expect("the socket clones");
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                let asked: Value = serde_json::from_str(&line).expect("a line of JSON is asked");
                let answer = node(&asked);
                heard.lock().expect("what was asked").push(asked);
                if writeln!(writing, "{answer}").is_err() {
                    break;
                }
            }
        }
    });
    asked
}

/// What a node answers `asked`: each of five sessions one way, any
/// other as not known, and an ask naming `0bad` refused.
fn node(asked: &Value) -> Value {
    let Some(ids) = asked["Stands"].as_array() else {
        return json!({"Err": "not a request: no ask of how sessions stand"});
    };
    if ids.iter().any(|id| id == "0bad") {
        return json!({"Err": "how sessions stand is asked of 256 at most, and this names 257"});
    }
    let stands: serde_json::Map<String, Value> = (ids.iter())
        .filter_map(Value::as_str)
        .map(|id| {
            let stands = match id {
                "0e51" => json!({"is": "runs"}),
                "0e52" => json!({"is": "parked"}),
                "0e53" => json!({"is": "carried", "to": "kestrel\u{1b}[2J"}),
                "0e54" => json!({"is": "ended", "since": "2026-12-08T06:00:00Z"}),
                _ => json!({"is": "unknown"}),
            };
            (id.to_owned(), stands)
        })
        .collect();
    json!({"Ok": {"Stands": stands}})
}

/// What `mycelium stands` and `words` did, asked of the node's
/// socket at `socket` by name, with what it printed.
fn on_a_machine(home: &Path, socket: &Path, words: &[&str]) -> (Output, String) {
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .arg("stands")
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home)
        .env_remove("AGENTS_RUNTIME_DIR")
        // No worker socket of the session running the tests, as one
        // on a worker is told.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

/// A home with a socket's path in it.
fn home() -> (tempfile::TempDir, PathBuf) {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("stand-in.sock");
    (home, socket)
}

// KP0L6A's order of 8 December 2026 (f8e9a695): whether a session
// is over could be asked of no node by its id, so nothing a person
// typed said it either.
#[test]
fn each_session_named_is_said_as_it_stands_in_the_order_asked() {
    let (home, socket) = home();
    let asked = stand_in(&socket);
    let ids = ["0e54", "0e51", "0e53", "0e52", "0e99"];

    let (ran, printed) = on_a_machine(home.path(), &socket, &ids);
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines,
        [
            "0e54 ended here for good, as this node has seen since 2026-12-08T06:00:00Z, \
             noted by a node that says no rule it judged by",
            "0e51 runs here",
            "0e53 was carried to kestrel\\u{1b}[2J, which started it",
            "0e52 is parked here, to be woken",
            "0e99 isn't known to have ended: nothing here says how it stands",
        ],
        "a line each, in the order asked, and what the node named escaped"
    );
    assert_eq!(
        *asked.lock().expect("what was asked"),
        [json!({"Stands": ids})],
        "one line is asked, naming each"
    );

    let (ran, printed) = on_a_machine(home.path(), &socket, &["0e51", "0e54", "-o", "json"]);
    assert!(ran.status.success(), "it ran");
    assert_eq!(printed.lines().count(), 1, "one line is printed: {printed}");
    let line: Value = serde_json::from_str(&printed).expect("a line of JSON");
    assert_eq!(
        line,
        json!({"0e51": {"is": "runs"},
               "0e54": {"is": "ended", "since": "2026-12-08T06:00:00Z"}}),
        "the node's answer, each id with how it is"
    );
}

// A worker's session has no node's socket: it asks the worker socket
// it was told, by the same line.
#[test]
fn a_worker_machines_session_asks_the_worker_socket_it_was_told_by_the_same_line() {
    let (home, socket) = home();
    let asked = stand_in(&socket);
    let ran = worker::on_worker(home.path(), &socket, "work", &["stands", "0e52"], "");
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "0e52 is parked here, to be woken\n"
    );
    assert_eq!(
        *asked.lock().expect("what was asked"),
        [json!({"Stands": ["0e52"]})]
    );
}

// What the node refuses is said in its words and fails, printing
// nothing; and an ask naming no session is no ask.
#[test]
fn a_refusal_is_said_as_it_came_and_prints_nothing() {
    let (home, socket) = home();
    let _asked = stand_in(&socket);
    let (ran, printed) = on_a_machine(home.path(), &socket, &["0bad"]);
    assert!(!ran.status.success(), "it fails");
    assert!(printed.is_empty(), "nothing is printed: {printed}");
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(failed.contains("256 at most"), "{failed}");

    let (ran, printed) = on_a_machine(home.path(), &socket, &[]);
    assert!(!ran.status.success(), "naming none fails");
    assert!(printed.is_empty(), "{printed}");
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(
        failed.contains("SESSIONS"),
        "it says what to name: {failed}"
    );
}
