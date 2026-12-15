//! What a session on a worker reads of its realm's networks, as its own
//! process with no node's socket to open: `mycelium networks` asked of
//! the worker socket its node named to it, as `mycelium cells` is,
//! since the networks are drawn of the cells and nothing more.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

mod worker;

use worker::on_worker;

/// The session of skiff's a stand-in holds, and tern's, which only a
/// read of the realm lists.
const HERE: &str = r#"{"key":"session:HERE01","id":"01a1","address":"HERE01","title":"Here","state":"busy","machine":"skiff","groups":[]}"#;
const FAR: &str = r#"{"key":"session:FAR001","id":"02f9","address":"FAR001","title":"Far","state":"busy","machine":"tern","groups":[]}"#;

/// What the stand-in's node answers `line`: this machine's cells, saying
/// its hold reads the realm where `whole` and why it doesn't where not,
/// then the realm's by the daemon interface, its hello and a list of
/// each kind; or nothing, hanging up, where it is refused the realm.
fn answer(whole: bool, line: &str) -> Option<String> {
    let skiff = r#"{"name":"skiff","state":"ready"}"#;
    if line == r#"{"Cells":{}}"# {
        let reach = if whole {
            r#","whole":true"#
        } else {
            r#","alone":"its hold runs in the strict fence""#
        };
        return Some(format!(
            r#"{{"Ok":{{"Cells":{{"realm":"work","sessions":[{HERE}],"machines":[{skiff}]{reach}}}}}}}"#
        ));
    }
    if !whole {
        return None;
    }
    let id = line
        .split(r#""id":"#)
        .nth(1)
        .and_then(|rest| rest.split([',', '}']).next())
        .unwrap_or("0");
    let records = if line.contains(r#""kind":"session""#) {
        format!("{HERE},{FAR}")
    } else if line.contains(r#""kind":"machine""#) {
        format!(r#"{skiff},{{"name":"tern","state":"ready"}}"#)
    } else {
        String::new()
    };
    Some(if line.contains(r#""ask":"hello""#) {
        format!(r#"{{"id":{id},"version":1,"domain":"node","state":"answering","kinds":{{}}}}"#)
    } else {
        format!(r#"{{"id":{id},"records":[{records}],"took":0}}"#)
    })
}

/// A worker socket in `dir` whose node lets its hold read the realm
/// where `whole`, with each connection's first line as it was asked.
fn worker(dir: &Path, whole: bool) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let path = dir.join("worker.sock");
    let listener = UnixListener::bind(&path).expect("a worker socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut writing = stream.try_clone().expect("the socket clones");
            let mut first = true;
            for line in BufReader::new(stream).lines() {
                let Ok(line) = line else { break };
                if std::mem::take(&mut first) {
                    heard.lock().expect("what was asked").push(line.clone());
                }
                let Some(answer) = answer(whole, &line) else {
                    break;
                };
                if writeln!(writing, "{answer}").is_err() {
                    break;
                }
            }
        }
    });
    (path, asked)
}

/// What `mycelium networks` and `words` did and printed, held in `work`
/// and told the worker socket `socket`.
fn networks(dir: &Path, socket: &Path, words: &[&str]) -> (std::process::Output, String) {
    let ran = on_worker(dir, socket, "work", &[&["networks"], words].concat(), "");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    (ran, printed)
}

// `networks` draws the mycelium `cells` lists, read the same way, yet on
// a room it asked a node's socket no session there has and was told "no
// node answers at" it, while `cells` beside it answered (8 December
// 2026). It is read as the cells are: this machine's first, then the
// realm's on a connection of its own where its hold may read that.
#[test]
fn networks_of_the_realm_are_read_through_a_worker_socket_as_its_cells_are() {
    let dir = tempfile::tempdir().expect("a folder");
    let (socket, asked) = worker(dir.path(), true);
    let (ran, printed) = networks(dir.path(), &socket, &["-o", "json"]);
    assert!(
        ran.status.success()
            && ["HERE01", "FAR001", "skiff", "tern"]
                .iter()
                .all(|cell| printed.contains(cell)),
        "the realm's cells follow its networks, another machine's among them: {ran:?}"
    );
    assert!(ran.stderr.is_empty(), "with nothing more to say: {ran:?}");
    let first = std::mem::take(&mut *asked.lock().expect("what was asked"));
    assert!(
        first.first().map(String::as_str) == Some(r#"{"Cells":{}}"#)
            && first.get(1).is_some_and(|hello| hello.contains("hello")),
        "this machine's, then the realm's on its own connection: {first:?}"
    );
    // Drawn for a person, they are read the same way.
    let (ran, printed) = networks(dir.path(), &socket, &[]);
    assert!(
        ran.status.success() && !printed.is_empty() && ran.stderr.is_empty(),
        "the networks are drawn for a person too: {ran:?}"
    );
}

// A hold refused the realm draws its networks of its own machine's cells
// alone, and is told so and why, as a read of the cells is.
#[test]
fn networks_refused_the_realm_are_drawn_of_this_machine_alone() {
    let dir = tempfile::tempdir().expect("a folder");
    let (socket, asked) = worker(dir.path(), false);
    let (ran, printed) = networks(dir.path(), &socket, &["-o", "json"]);
    assert!(
        ran.status.success() && printed.contains("HERE01") && !printed.contains("FAR001"),
        "this machine's cells and no other's: {ran:?}"
    );
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("this machine's cells alone: its hold runs in the strict fence"),
        "and it says they are this machine's alone, and why: {said}"
    );
    assert_eq!(
        *asked.lock().expect("what was asked"),
        [r#"{"Cells":{}}"#],
        "this machine's, whose answer says how far its hold reads, and no more"
    );
}
