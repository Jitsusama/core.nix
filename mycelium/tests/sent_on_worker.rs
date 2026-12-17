//! `mycelium send --from NAME` typed by a process a worker machine's
//! node holds, with no node's socket to open: the line is asked of
//! the worker socket that node named to it, written as the mesh
//! writes a message, for the node to say as the session of the hold
//! the process runs in.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

mod worker;

use worker::on_worker;

/// What a node that kept the line answers: the stand-in's own word,
/// which the command prints as it came.
const SENT: &str = r#"{"Ok":{"Sent":{"id":"1795000000000-HARBOR-4242-ab12cd"}}}"#;

/// What a node from before the ask answers it.
const OLDER: &str = "{\"Err\":\"not an ask of the worker socket: unknown variant `SendOwn`, \
                     expected one of `Presence`, `Cells`\"}";

/// A worker socket in `dir` whose node answers every connection's
/// first line `answer`, with each line as it was asked.
fn worker(dir: &Path, answer: &'static str) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
    let path = dir.join("worker.sock");
    let listener = UnixListener::bind(&path).expect("a worker socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_ok_and(|read| read > 0) {
                heard.lock().expect("heard").push(line.trim().to_owned());
                let _ = stream.write_all(format!("{answer}\n").as_bytes());
            }
        }
    });
    (path, asked)
}

fn said(output: &[u8]) -> String {
    String::from_utf8_lossy(output).into_owned()
}

/// The id of a question KELP01 asked.
const ANSWERED: &str = "1795000000000-KELP01-7-0c0ffee0";

/// A question from HARBOR to KELP01 that answers [`ANSWERED`], its
/// words read from the command's input.
const LINE: [&str; 10] = [
    "send",
    "--from",
    "HARBOR",
    "--intent",
    "question",
    "--re",
    ANSWERED,
    "--text",
    "-",
    "peer.kelp01",
];

// A session on a worker machine has no node socket, and a command it
// runs was refused a send outright, so whatever told a cell its
// answer ran on a machine whose node is the asker's own. The line is
// asked of the worker socket the process was told, once, as a
// message the mesh would write: who it is from, to whom, what it
// says and asks, and what it answers.
#[test]
fn a_held_process_asks_its_line_of_the_worker_socket_as_a_message() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), SENT);
    let ran = on_worker(home.path(), &worker, "work", &LINE, "gate 12 ended green\n");
    let why = said(&ran.stderr);
    assert!(ran.status.success(), "it is said: {why}");
    assert_eq!(
        said(&ran.stdout).trim(),
        SENT,
        "what the node answered, as it came"
    );
    let heard = asked.lock().expect("heard").clone();
    let [line] = heard.as_slice() else {
        panic!("the worker socket is asked once: {heard:?}; it said: {why}");
    };
    let ask: Value = serde_json::from_str(line).expect("a line of JSON");
    let message = &ask["SendOwn"]["message"];
    assert_eq!(
        ask.as_object().map(serde_json::Map::len),
        Some(1),
        "the one ask, and nothing beside it: {ask}"
    );
    assert_eq!(
        (
            &message["from"],
            &message["to"],
            &message["text"],
            &message["intent"],
            &message["re"],
        ),
        (
            &json!("HARBOR"),
            &json!(["@KELP01"]),
            &json!("gate 12 ended green"),
            &json!("question"),
            &json!(ANSWERED),
        ),
        "the line as it was typed: {message}"
    );
    let id = message["id"].as_str().expect("its id");
    let stamp = message["at"].as_str().expect("its time");
    let at: jiff::Timestamp = stamp.parse().expect("a time");
    assert!(
        id.starts_with(&format!("{}-HARBOR-", at.as_millisecond())),
        "an id of the mesh's shape, of its own time and sender: {id}, {stamp}"
    );
}

// A command and the node it asks aren't built together. A node from
// before it took the ask refuses it in its parser's words, which say
// nothing a session can act on: the command says what the node is
// and who to tell.
#[test]
fn a_line_asked_of_a_node_from_before_says_who_to_tell() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker(home.path(), OLDER);
    let ran = on_worker(home.path(), &worker, "work", &LINE, "merged\n");
    assert_eq!(
        said(&ran.stderr),
        "mycelium: the node here was started before it took a line said from a hold \
         through its worker socket, and a session starts no node: tell your \
         orchestrator, as a finding, that this machine's node runs a build from before \
         it (not an ask of the worker socket: unknown variant `SendOwn`, expected one \
         of `Presence`, `Cells`)\n",
        "said as a node from before is"
    );
    assert!(!ran.status.success(), "and it fails");
    assert!(ran.stdout.is_empty(), "printing nothing");
}

// What the node refuses is the node's to say: a name its hold's
// session doesn't answer to, or a process in no hold, is told in
// the node's own words and nothing is printed.
#[test]
fn a_line_the_node_refuses_fails_in_the_nodes_words() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker(
        home.path(),
        r#"{"Err":"this process runs in no hold here"}"#,
    );
    let ran = on_worker(home.path(), &worker, "work", &LINE, "merged\n");
    assert_eq!(
        said(&ran.stderr),
        "mycelium: this process runs in no hold here\n",
        "the node's why, whole"
    );
    assert!(!ran.status.success(), "and it fails");
    assert!(ran.stdout.is_empty(), "printing nothing");
}

// A worker socket is of the node that holds the process, for the
// realm it told it: a line for another realm is never asked of it,
// and where no node answers for that realm the command says why the
// socket it was told wasn't asked.
#[test]
fn a_line_for_a_realm_the_process_isnt_held_in_asks_no_worker_socket() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), SENT);
    let ran = on_worker(home.path(), &worker, "home", &LINE, "merged\n");
    let why = said(&ran.stderr);
    assert!(
        why.starts_with(&format!(
            "mycelium: the worker socket at {} wasn't asked: it answers for the realm \
             this process is held in, and MYCELIUM_REALM names home where work was asked\n\
             mycelium: no node answers at ",
            worker.display()
        )),
        "why it wasn't asked, then that no node answers: {why}"
    );
    assert!(!ran.status.success(), "and it fails");
    assert!(
        asked.lock().expect("heard").is_empty(),
        "the worker socket is asked nothing"
    );
}
