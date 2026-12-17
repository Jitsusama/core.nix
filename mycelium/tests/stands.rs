//! `mycelium stands` as its own process: how sessions stand on this
//! machine, asked by their ids of the node's own socket and, on a
//! worker, of the worker socket its session was told, by one line; a
//! line printed for each in the order asked, or the node's answer as
//! JSON; and a refusal said as it came, printing nothing. With
//! `--on MACHINE` it asks the node of that machine's sessions, by
//! one line that names it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

mod socket_home;
mod worker;

use socket_home::home;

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
    if asked.get("StandsOn").is_some() {
        return elsewhere(&asked["StandsOn"]);
    }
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

/// What a node answers `on`, an ask how sessions stand on another
/// machine: of tern's as of its own; of gull's as a node from before
/// the ask answers a line it can't read; of ibis's as a worker socket
/// does; and of any other's that no link reaches it.
fn elsewhere(on: &Value) -> Value {
    let unread = "unknown variant `StandsOn`, expected one of `Present`, `Stands`";
    match on["machine"].as_str() {
        Some("tern") => node(&json!({"Stands": on["sessions"]})),
        Some("gull") => json!({"Err": format!("not a request: {unread}")}),
        Some("ibis") => json!({"Err": format!("not an ask of the worker socket: {unread}")}),
        _ => json!({"Err": "wren is reached by no link here now, and this ask dials none; \
                             ask again once `mycelium machines` says a link reaches it"}),
    }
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

// A node says how its own sessions stand, so what reads the ends of
// sessions on other machines had no command to ask them by: named
// with `--on`, the machine is asked by the node this one reaches.
#[test]
fn sessions_on_a_machine_named_are_asked_of_this_node_by_one_line_that_names_it() {
    let (home, socket) = home();
    let asked = stand_in(&socket);

    let words = ["--on", "tern", "0e54", "0e51", "-o", "json"];
    let (ran, printed) = on_a_machine(home.path(), &socket, &words);
    let failed = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{failed}");
    assert_eq!(printed.lines().count(), 1, "one line is printed: {printed}");
    let line: Value = serde_json::from_str(&printed).expect("a line of JSON");
    assert_eq!(
        line,
        json!({"0e51": {"is": "runs"},
               "0e54": {"is": "ended", "since": "2026-12-08T06:00:00Z"}}),
        "the node's answer, each id with how it is there"
    );
    assert_eq!(
        *asked.lock().expect("what was asked"),
        [json!({"StandsOn": {"machine": "tern", "sessions": ["0e54", "0e51"]}})],
        "one line is asked, naming the machine and each session"
    );

    let (ran, printed) = on_a_machine(home.path(), &socket, &["--on", "tern", "0e52", "0e99"]);
    assert!(ran.status.success(), "it ran");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(
        lines,
        [
            "tern: 0e52 is parked here, to be woken",
            "tern: 0e99 isn't known to have ended: nothing here says how it stands",
        ],
        "a line each, opening with the machine whose word it is"
    );
}

// The node's refusal names the machine and is said as it came. A
// node from before the ask, and a worker socket, which answers of
// its own machine alone, each refuse the line as one they can't
// read: that is said by the machine's name, with what to do.
#[test]
fn a_machine_that_cant_be_asked_is_said_by_its_name_with_what_to_do_and_nothing_printed() {
    let (home, socket) = home();
    let _asked = stand_in(&socket);
    let said = [
        (
            "wren",
            "wren is reached by no link here now, and this ask dials none",
        ),
        (
            "gull",
            "gull can't be asked how sessions stand from here: the node at this socket is from \
             before it asked another machine",
        ),
        (
            "ibis",
            "ibis can't be asked how sessions stand from here: a worker socket answers of its \
             own machine alone",
        ),
    ];
    for (machine, why) in said {
        let (ran, printed) = on_a_machine(home.path(), &socket, &["--on", machine, "0e51"]);
        assert!(!ran.status.success(), "asking of {machine} fails");
        assert!(printed.is_empty(), "nothing is printed: {printed}");
        let failed = String::from_utf8_lossy(&ran.stderr);
        assert!(failed.contains(why), "{failed}");
        assert!(
            machine == "wren" || failed.trim_end().ends_with("with --socket"),
            "it ends on what to do: {failed}"
        );
    }
}
