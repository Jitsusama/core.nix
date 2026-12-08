//! What a session on a room reads of what is held, as its own process
//! with no node's socket to open and a folder of holds it may not
//! read: `mycelium holds` and `holds ID` ask the worker socket its node
//! named to it for the record of the hold it runs in, and list after
//! it what the session's own account holds. A hold of that account's
//! that has ended still says how it ended.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

mod room;

use room::roomed;

/// The record the stand-in's node keeps of the hold its asker runs in.
const OWN: &str = r#"{"id":"5e551011","command":["pi"],"folder":"/world/trees/own","holder":4141,"pid":4242,"since":"2026-12-08T05:00:00Z"}"#;

/// What a node from before the ask answers it.
const OLDER: &str = r#"{"Err":"not an ask of the worker socket: unknown variant `HeldOwn`, expected one of `Presence`, `Cells`"}"#;

/// A worker socket in `dir` whose node answers every connection's
/// first line `answer`, with each line as it was asked.
fn worker(dir: &Path, answer: String) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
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

// KP0L6A 5b10b930, 8 December 2026, from Q6MSGA's seat proof: a seat's
// `mycelium holds` read no hold of its room's, its own included (rc 0
// and nothing printed; `holds ID` rc 1, "nothing is held as ID"),
// since the folder of holds there is the node's alone.
#[test]
fn a_rooms_seat_lists_the_hold_it_runs_in() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, asked) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));

    let listed = roomed(home.path(), &worker, "work", &["holds"], "");
    let why = said(&listed.stderr);
    assert!(listed.status.success(), "it lists: {why}");
    assert_eq!(
        said(&listed.stdout).trim(),
        OWN,
        "its own hold's record, as its node keeps it"
    );

    let one = roomed(home.path(), &worker, "work", &["holds", "5e551011"], "");
    assert!(one.status.success(), "{}", said(&one.stderr));
    assert_eq!(said(&one.stdout).trim(), OWN, "and by its id");
    assert_eq!(
        *asked.lock().expect("heard"),
        [r#"{"HeldOwn":{}}"#, r#"{"HeldOwn":{}}"#],
        "each asks its node once, naming no hold"
    );

    // Another hold of the room's is none it reads, and is told which
    // it runs in and where each session's hold is said.
    let other = roomed(home.path(), &worker, "work", &["holds", "b0b0d1ce"], "");
    let why = said(&other.stderr);
    assert!(
        !other.status.success() && said(&other.stdout).is_empty(),
        "another's is not read: {why}"
    );
    assert!(
        why.contains("5e551011") && why.contains("mycelium sessions"),
        "it says its own, and what says the rest: {why}"
    );
}

// A node from before the ask refuses it, and a seat then reads what it
// read before: nothing of its room's, said, and the list ends well.
#[test]
fn a_rooms_seat_whose_node_answers_no_record_is_told_so_and_lists_as_before() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker(home.path(), OLDER.to_owned());

    let listed = roomed(home.path(), &worker, "work", &["holds"], "");
    let why = said(&listed.stderr);
    assert!(listed.status.success(), "the list ends well: {why}");
    assert!(said(&listed.stdout).is_empty(), "it lists nothing");
    assert!(
        why.contains("wasn't read of its node") && why.contains("HeldOwn"),
        "and says why its own hold is missing: {why}"
    );

    let one = roomed(home.path(), &worker, "work", &["holds", "5e551011"], "");
    let why = said(&one.stderr);
    assert!(!one.status.success(), "its id finds nothing: {why}");
    assert!(why.contains("nothing is held as 5e551011"), "{why}");
}

// KP0L6A 4b25c200, 8 December 2026, found by EBA482F1 on a room whose
// node answered the ask: `holds ID` of a hold the seat's own account
// held that had ended said "isn't read from here" and no longer how it
// ended or its last words, so a lane that died as it started said
// nothing. Only an id of which nothing is kept is one it can't read.
#[test]
fn a_rooms_seat_asked_of_its_own_hold_that_ended_is_told_how_it_ended() {
    let home = tempfile::tempdir().expect("a home");
    let (worker, _) = worker(home.path(), format!(r#"{{"Ok":{{"HeldOwn":{OWN}}}}}"#));
    let held = home.path().join("mycelium").join("work.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the held folder");
    let outcome = serde_json::json!({
        "id": "gone1",
        "command": ["pi"],
        "since": "2026-12-01T19:00:00Z",
        "at": "2026-12-01T19:00:01Z",
        "code": 127,
        "tail": ["starting", "sh: pi: command not found"],
    });
    fs::write(held.join("gone1.ended"), outcome.to_string()).expect("its outcome");
    fs::write(held.join("torn1.ended"), b"{\"id\": \"to").expect("a torn one");

    let ended = roomed(home.path(), &worker, "work", &["holds", "gone1"], "");
    let why = said(&ended.stderr);
    assert_eq!(ended.status.code(), Some(1), "it fails: {why}");
    assert!(
        why.contains("nothing is held as gone1: it exited 127 at 2026-12-01T19:00:01Z")
            && why.contains(r#"its last words: "starting", "sh: pi: command not found""#),
        "it says how it ended and its last words: {why}"
    );

    let torn = roomed(home.path(), &worker, "work", &["holds", "torn1"], "");
    let why = said(&torn.stderr);
    assert!(
        why.contains("nothing is held as torn1: it ended, but how can't be read"),
        "rather than as one it can't read from here: {why}"
    );

    // One of which nothing is kept is another's, or never was.
    let never = roomed(home.path(), &worker, "work", &["holds", "never1"], "");
    let why = said(&never.stderr);
    assert!(
        why.contains("never1 isn't read from here: this runs in 5e551011"),
        "as before: {why}"
    );
}
