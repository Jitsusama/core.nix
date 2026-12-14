//! What a session on a room reads of the words its room's node holds,
//! as its own process with no node's socket to open: `mycelium
//! messages`, `unanswered` and `forage` asked of the worker socket its
//! node named to it, and what a hold that reads no other seat's words
//! is told in their place.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

mod room;

use room::roomed;

/// A question the stand-in's node holds, as it is sent and as it waits.
const SENT: &str = r#"{"id":"1796700000000-KESTRL-1-00000001","at":"2026-12-08T05:00:00Z","from":"KESTRL","groups":["peer.other1"],"intent":"question","text":"which build is yours?"}"#;
const WAITS: &str = r#"{"key":"unanswered:1796700000000-KESTRL-1-00000001","from":"KESTRL","intent":"question","groups":["@OTHER1"],"waiting_on":["OTHER1"],"heard":1796700000000}"#;

/// The forage of a cell of skiff's, as its node serves it.
const FORAGE: &str = r#"{"key":"forage:OTHER1","cell":"OTHER1","session":"01b2","machine":"skiff","quest":"QEST-20261208-OTHER1","purpose":"Another lane.","status":"active","documents":[],"lineage":[],"waits":[]}"#;

/// Why the stand-in's node refuses a strict hold, as a node says it.
const WHY: &str = "5e551011 runs in the strict fence, so it reads its own machine's cells alone: \
                   what a strict session reads, a stranger's text may ask it to say. The \
                   strict fence refuses this read: say what the work needs to the cell that \
                   started this session, or to the person where none did; what comes back is \
                   theirs to decide";

/// What the stand-in's node answers `line` where its hold reads the
/// realm: the latest messages, or by the daemon interface its hello
/// and a list of what waits or of its cells' forages.
fn answer(line: &str) -> String {
    if line.starts_with(r#"{"Messages":"#) {
        return format!(r#"{{"Ok":{{"Messages":[{SENT}]}}}}"#);
    }
    let id = line
        .split(r#""id":"#)
        .nth(1)
        .and_then(|rest| rest.split([',', '}']).next())
        .unwrap_or("0");
    if line.contains(r#""ask":"hello""#) {
        return format!(
            r#"{{"id":{id},"version":1,"domain":"node","state":"answering","kinds":{{}}}}"#
        );
    }
    let records = if line.contains(r#""kind":"unanswered""#) {
        WAITS
    } else if line.contains(r#""kind":"forage""#) {
        FORAGE
    } else {
        ""
    };
    format!(r#"{{"id":{id},"records":[{records}],"took":0}}"#)
}

/// What it answers `line` where its hold is a strict one: the refusal,
/// in the shape the line was asked in, once.
fn refusal(line: &str) -> String {
    if line.starts_with(r#"{"Messages":"#) {
        return format!(r#"{{"Err":"{WHY}"}}"#);
    }
    format!(r#"{{"id":0,"error":{{"code":"refused","message":"{WHY}"}}}}"#)
}

/// A worker socket in `dir` whose node lets its hold read the realm
/// where `whole` and refuses it once and hangs up where not, with each
/// connection's first line as it was asked.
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
                if !whole {
                    let _ = writeln!(writing, "{}", refusal(&line));
                    break;
                }
                if writeln!(writing, "{}", answer(&line)).is_err() {
                    break;
                }
            }
        }
    });
    (path, asked)
}

/// What `mycelium` and `words` did and printed, and said beside it,
/// held in `work` and told the worker socket `socket`.
fn read(dir: &Path, socket: &Path, words: &[&str]) -> (std::process::Output, String, String) {
    let ran = roomed(dir, socket, "work", words, "");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    let said = String::from_utf8_lossy(&ran.stderr).into_owned();
    (ran, printed, said)
}

// A seat on a room asked `messages`, `unanswered` and `forage` on 8
// December 2026 and each answered "no node answers at" a socket no
// session there has, while `sessions`, `cells` and `hyphae` beside
// them answered through the worker socket. They are asked there too,
// each as a node's own socket is asked it.
#[test]
fn the_words_a_machines_node_holds_are_read_through_its_worker_socket() {
    let dir = tempfile::tempdir().expect("a folder");
    let (socket, asked) = worker(dir.path(), true);
    let (ran, printed, _) = read(dir.path(), &socket, &["messages", "--limit", "5"]);
    assert!(
        ran.status.success()
            && printed.starts_with(r#"{"Ok":{"Messages":[{"#)
            && printed.contains("1796700000000-KESTRL-1-00000001")
            && printed.contains("which build is yours?"),
        "the latest messages, as its node answers them: {ran:?}"
    );
    let (ran, printed, _) = read(dir.path(), &socket, &["unanswered", "-o", "json"]);
    assert!(
        ran.status.success()
            && printed.lines().count() == 1
            && printed.contains(r#""key":"unanswered:1796700000000-KESTRL-1-00000001""#),
        "what waits on the mesh, a record a line: {ran:?}"
    );
    let (ran, printed, _) = read(dir.path(), &socket, &["forage", "-o", "json"]);
    assert!(
        ran.status.success()
            && printed.lines().count() == 1
            && printed.contains(r#""quest":"QEST-20261208-OTHER1""#),
        "its cells' forages, a record a line: {ran:?}"
    );
    let first = std::mem::take(&mut *asked.lock().expect("what was asked"));
    assert!(
        first.len() == 3
            && first[0] == r#"{"Messages":{"groups":">","limit":5}}"#
            && first[1..].iter().all(|hello| hello.contains("hello")),
        "each on a connection of its own, as a node's own socket is asked: {first:?}"
    );
}

// A refusal says what it gives, or it is no guard worth its cost (the
// person's rule of 8 December 2026). A strict hold is refused these
// reads, and each says why in its node's words, where a list refused
// at its hello said only that the node hung up.
#[test]
fn a_hold_refused_the_words_is_told_why_in_its_nodes_words() {
    let dir = tempfile::tempdir().expect("a folder");
    let (socket, _) = worker(dir.path(), false);
    let (ran, printed, _) = read(dir.path(), &socket, &["messages"]);
    assert_eq!(
        printed.trim(),
        format!(r#"{{"Err":"{WHY}"}}"#),
        "a read refused prints why, as a node's refusal prints: {ran:?}"
    );
    for words in [["unanswered", "-o", "json"], ["forage", "-o", "json"]] {
        let (ran, printed, said) = read(dir.path(), &socket, &words);
        assert!(
            !ran.status.success() && printed.is_empty() && said.contains(WHY),
            "{words:?} fails saying why its node refuses it: {ran:?}"
        );
        assert!(
            !said.contains("hung up") && !said.contains("may need updating"),
            "and nothing of a node that left or wants updating: {said}"
        );
    }
}
