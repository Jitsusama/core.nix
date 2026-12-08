//! What a session on a room reads of what is held, as its own process
//! with no node's socket to open and a folder of holds it may not
//! read: `mycelium holds` and `holds ID` ask the worker socket its node
//! named to it for the record of the hold it runs in, and list after
//! it what the session's own account holds.

use std::io::{BufRead as _, BufReader, Write as _};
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
