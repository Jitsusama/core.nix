//! What `mycelium sensed --cell` reaches from a hold, by the realm it
//! names and the realm its hold is told: the worker socket its node
//! named to it, the node's own socket where one stands at its place,
//! or neither, ending before it asks anything.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

mod worker;

use worker::on_worker;

/// The read every leg asks: a cell's senses by its address.
const READ: [&str; 3] = ["sensed", "--cell", "8HOME1"];

/// How the read is asked of a socket, as a node is asked it.
const ASKED: &str = r#"{"Sensed":{"cell":"8HOME1","after":0}}"#;

/// A socket at `path` that answers each read of what a cell senses
/// with none moved, as a node answers a cell that senses nothing yet,
/// with each line it was asked.
fn answering(path: &Path) -> Arc<Mutex<Vec<String>>> {
    let listener = UnixListener::bind(path).expect("a socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut writing = stream.try_clone().expect("the socket clones");
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                heard.lock().expect("what was asked").push(line.clone());
                let answer = if line.starts_with(r#"{"Sensed":"#) {
                    r#"{"Ok":{"Sensed":[]}}"#
                } else {
                    r#"{"Err":"not an ask of this socket"}"#
                };
                if writeln!(writing, "{answer}").is_err() {
                    break;
                }
            }
        }
    });
    asked
}

/// Each line `asked` holds, taken from it.
fn taken(asked: &Mutex<Vec<String>>) -> Vec<String> {
    std::mem::take(&mut *asked.lock().expect("what was asked"))
}

/// `mycelium` asked the read with no `--realm`, its folders in `dir`,
/// told the worker socket `worker` and no realm, as a hold whose
/// environment names none.
fn unnamed(dir: &Path, worker: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(READ)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .env_remove("AGENTS_RUNTIME_DIR")
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env_remove("MYCELIUM_REALM")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs")
}

/// The node's own socket for the realm `work`, where a command whose
/// runtime folder is `dir` looks for it.
fn nodes_socket(dir: &Path) -> PathBuf {
    let folder = dir.join("mycelium");
    std::fs::create_dir(&folder).expect("the node's folder is made");
    folder.join("work.sock")
}

// KP0L6A on the call a refused read of what a cell senses names: said
// with no realm, it was read as reaching the node again by the
// asker's own environment, which nothing ran. Run here from each
// stand: told no realm, the call naming none is refused before it
// asks anything, and the call naming its realm is answered by the
// worker socket where the hold is told it, and by the node's own
// socket where one stands and the hold is told none.
#[test]
fn a_read_of_what_a_cell_senses_is_answered_where_its_realm_is_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let worker = dir.path().join("worker.sock");
    let by_worker = answering(&worker);
    let ran = unnamed(dir.path(), &worker);
    assert!(
        !ran.status.success(),
        "told no realm, a call naming none is refused: {ran:?}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("say which realm"),
        "and told to name one: {said}"
    );
    assert_eq!(taken(&by_worker), [""; 0], "and asks nothing");
    let ran = on_worker(dir.path(), &worker, "work", &READ, "");
    assert!(
        ran.status.success(),
        "told its realm, the call naming it is answered: {ran:?}"
    );
    assert_eq!(taken(&by_worker), [ASKED], "by the worker socket");
    let ran = on_worker(dir.path(), &worker, "", &READ, "");
    assert!(
        !ran.status.success(),
        "told no realm and with no node's socket at its place, it is refused: {ran:?}"
    );
    assert_eq!(
        taken(&by_worker),
        [""; 0],
        "and the worker socket is asked none"
    );
    let by_node = answering(&nodes_socket(dir.path()));
    let ran = on_worker(dir.path(), &worker, "", &READ, "");
    assert!(
        ran.status.success(),
        "told no realm, with the node's socket at its place, it is answered: {ran:?}"
    );
    assert_eq!(taken(&by_node), [ASKED], "by the node's own socket");
    assert_eq!(taken(&by_worker), [""; 0], "and not the worker socket");
}
