//! What a session on a worker reads of how its realm's network stands, as
//! its own process with no node's socket to open: `mycelium health`
//! asked of the worker socket its node named to it, and saying only
//! what that node answered.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

mod worker;

use worker::on_worker;

/// What a worker socket's node from before it read the realm answers a
/// read of it.
const OLDER: &str = r#"{"Err":"not an ask of the worker socket: unknown variant `Machines`, expected one of `Presence`, `Cells`"}"#;

/// A machine named `name` that stands as `state` says, as a node
/// answers one.
fn machine(name: &str, state: &str) -> String {
    format!(
        r#"{{"name":"{name}","measured_at":"2026-11-12T09:00:00Z","state":"{state}","arch":"x86_64","cpu":{{}}}}"#
    )
}

/// A worker socket in `dir` whose node lets its hold read a realm of
/// `machines` and no session, or, given none, is one from before it
/// read the realm there; with every line it was asked, a connection's
/// first marked `>`.
fn worker(dir: &Path, machines: Option<&[String]>) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let path = dir.join("worker.sock");
    let listener = UnixListener::bind(&path).expect("a worker socket");
    let machines = machines.map(|all| format!(r#"{{"Ok":{{"Machines":[{}]}}}}"#, all.join(",")));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut writing = stream.try_clone().expect("the socket clones");
            let mut mark = ">";
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                let answer = match (line.as_str(), &machines) {
                    (r#""Machines""#, Some(machines)) => machines.as_str(),
                    (r#""Sessions""#, Some(_)) => r#"{"Ok":{"Sessions":[]}}"#,
                    _ => OLDER,
                };
                heard
                    .lock()
                    .expect("what was asked")
                    .push(format!("{mark}{line}"));
                mark = "";
                if writeln!(writing, "{answer}").is_err() {
                    break;
                }
            }
        }
    });
    (path, asked)
}

/// Each line `asked` holds, taken from it.
fn taken(asked: &Mutex<Vec<String>>) -> Vec<String> {
    std::mem::take(&mut *asked.lock().expect("what was asked"))
}

// A seat on a room asked `mycelium health` on 6 December 2026, to
// read whether its room still reached the machine that made it, and
// was told no node answers at its account's socket, which a room's
// session never has; it took `--socket` and a reader's time. Health
// is drawn from the realm's machines and sessions, which the worker
// socket answers a hold that reads the realm, so it is asked there as
// they are, and of the realm it is held in alone.
//
// What a node keeps of each link lies in its own account, which a
// seat on a room is not: drawn from the seat's own store, which keeps
// none, the line said a link that dropped all day never dropped and
// one refused only out of reach (council 000039, F1). So it says it
// kept none, says each link only as the node holds its machine, and
// neither reads nor makes a store of the seat's.
#[test]
fn a_session_with_no_node_socket_reads_health_through_its_worker_socket() {
    let dir = tempfile::tempdir().expect("a folder");
    let realm = [
        machine("skiff", "ready"),
        machine("tern", "ready"),
        machine("osprey", "unreachable"),
    ];
    let (socket, asked) = worker(dir.path(), Some(&realm));
    let health = ["health", "--machine", "skiff"];
    let ran = on_worker(dir.path(), &socket, "work", &health, "");
    let printed = String::from_utf8_lossy(&ran.stdout);
    let line: Value = serde_json::from_str(printed.trim()).unwrap_or_default();
    assert!(ran.status.success(), "a realm of three machines: {ran:?}");
    assert_eq!(
        (&line["realm"], &line["kept"], &line["links"]),
        (
            &json!("work"),
            &json!(false),
            &json!([
                {"machine": "osprey", "state": "down"},
                {"machine": "tern", "state": "up"},
            ])
        ),
        "each link as the node holds it, nothing a store keeps, and skiff no link: {printed}"
    );
    assert_eq!(
        taken(&asked),
        [r#">"Machines""#, r#""Sessions""#],
        "read on one connection, as of a node's own socket"
    );
    assert!(
        !dir.path().join("mycelium").exists(),
        "and nothing is made in the seat's own account to read it"
    );
    for told in ["home", ""] {
        let ran = on_worker(dir.path(), &socket, told, &health, "");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success() && said.contains("no node answers at"),
            "one held in another realm, or told none, asks the node's own socket: {ran:?}"
        );
        assert!(
            said.contains("wasn't asked: it answers for the realm this process is held in"),
            "and is told why the worker socket it was told wasn't asked: {said}"
        );
    }
    assert_eq!(
        taken(&asked),
        [""; 0],
        "and the worker socket is asked none"
    );
    // A node from before it read the realm there says what to do, as
    // it does of the realm's other reads.
    let older = tempfile::tempdir().expect("a folder");
    let (socket, _) = worker(older.path(), None);
    let ran = on_worker(older.path(), &socket, "work", &health, "");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success() && ran.stdout.is_empty() && said.contains("starts no node"),
        "health of a node from before fails, saying what to do: {ran:?}"
    );
}
