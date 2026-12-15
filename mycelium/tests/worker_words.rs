//! What a session on a worker reads of the words its worker's node holds,
//! as its own process with no node's socket to open: `mycelium
//! messages`, `unanswered` and `forage` asked of the worker socket its
//! node named to it, and what a hold that reads no other session's words
//! is told in their place; and the call a session refused a quest is
//! told works, run from there as it is lettered.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

mod worker;

use worker::on_worker;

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

/// A quest's open view, as the stand-in's node answers it.
const OPENED: &str = "{\"Ok\":{\"Hypha\":{\"record\":{\"id\":\"QEST-20261208-OTHER1\",\
                      \"title\":\"Other work\"},\"document\":{\"Open\":{\"summary\":\
                      \"what it leaves open\"}}}}}";

/// How the machine a worker hangs from ends what it tells a session
/// it reads no quest as it would at home, of this quest: as
/// `src/link/hyphae/reach.rs` says it and a case of
/// `src/link/tests/read_as_here.rs` holds it to, letter for letter.
const ANY_CELL: &str = "A quest's open view is answered to any cell: `mycelium hyphae show \
                        QEST-20261208-OTHER1 --open`";

/// What the stand-in's node answers `line` where its hold reads the
/// realm: the latest messages, a quest's open view, or by the daemon
/// interface its hello and a list of what waits or of its cells'
/// forages.
fn answer(line: &str) -> String {
    if line.starts_with(r#"{"Hyphae":"#) {
        return OPENED.to_owned();
    }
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
    let ran = on_worker(dir, socket, "work", words, "");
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

// A refusal that names a call is held to it: the call this one ends
// on is run as it is lettered, from where it is said, a session on a
// worker machine told its worker socket and the realm it is held in,
// and is answered the quest's open view over the one connection that
// asks that socket anything, which it opens with the view's ask.
#[test]
fn the_call_a_session_refused_a_quest_is_told_reads_its_open_view_as_lettered() {
    let dir = tempfile::tempdir().expect("a folder");
    let (socket, asked) = worker(dir.path(), true);
    let ticked: Vec<&str> = ANY_CELL.split('`').collect();
    let [_, call, ""] = ticked.as_slice() else {
        panic!("one call between backticks, which the words end on: {ANY_CELL}");
    };
    let mut words = call.split(' ');
    assert_eq!(words.next(), Some("mycelium"), "a call of the command");
    let ran = std::process::Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(words)
        .env("MYCELIUM_REALM", "work")
        .env("MYCELIUM_WORKER_SOCKET", &socket)
        .env("HOME", dir.path())
        .env("XDG_RUNTIME_DIR", dir.path())
        .env("XDG_STATE_HOME", dir.path())
        .env_remove("AGENTS_RUNTIME_DIR")
        .stdin(std::process::Stdio::null())
        .output()
        .expect("mycelium runs");
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert!(
        ran.status.success()
            && printed.contains("QEST-20261208-OTHER1  Other work")
            && printed.contains("summary: what it leaves open"),
        "the call runs as lettered and prints the quest's open view: {ran:?}"
    );
    let first = std::mem::take(&mut *asked.lock().expect("what was asked"));
    let [ask] = first.as_slice() else {
        panic!("one connection asks the worker socket anything: {first:?}");
    };
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(ask).expect("an ask in JSON"),
        serde_json::json!({"Hyphae": {"quest": "QEST-20261208-OTHER1", "document": "open"}}),
        "which opens with the ask for that quest's open view"
    );
}
