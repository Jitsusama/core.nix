//! `mycelium regrow SESSION`, as the person runs it and as a
//! worker's session does: the session named reaches this machine's
//! node at its own socket, or the worker socket the session was
//! told, as one line that says nothing else; the answer is said in
//! one line or printed as it was given; and a regrow refused ends 1
//! in the node's words.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Output, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use process::{made, mycelium};
use serde_json::{Value, json};
use worker::on_worker;

mod process;
mod worker;

/// How long a stand-in socket has to be made.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a node answers once the session it regrew is present.
fn regrew() -> Value {
    json!({"Ok": {"Regrew": {
        "session": "019b2c4e-7d1a-7c3e-9f10-5a6b7c8d9e0f",
        "address": "GONE01",
        "started": {"machine": "skiff", "held": "5c0ffee1", "folder": "/home/tern/src/tide",
                    "attach": ["mycelium", "--realm", "work", "attach", "5c0ffee1"]},
        "ended": "0ddba11e",
        "took_ms": 4210
    }}})
}

/// A stand-in for a socket at `socket`, answering each connection's
/// one line with `answer`, and each line it was asked, in order.
fn answering(socket: &Path, answer: &Value) -> mpsc::Receiver<Value> {
    let folder = socket.parent().expect("a socket lies in a folder");
    let mut its_own = std::fs::DirBuilder::new();
    its_own.recursive(true).mode(0o700);
    its_own.create(folder).expect("its folder");
    let listening = UnixListener::bind(socket).expect("a socket");
    let (heard, asked) = mpsc::channel();
    let answer = format!("{answer}\n");
    std::thread::spawn(move || {
        for mut stream in listening.incoming().flatten() {
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            let said = serde_json::from_str(&line).unwrap_or(Value::Null);
            let told = read.is_ok() && heard.send(said).is_ok();
            if !told || stream.write_all(answer.as_bytes()).is_err() {
                return;
            }
        }
    });
    made(folder, socket, PATIENCE);
    asked
}

/// What `mycelium regrow` with `words` after it printed, what it
/// said on its error output, and the code it ended with, run as the
/// person's own login under `home`.
fn regrow_run(home: &Path, words: &[&str]) -> (String, String, Option<i32>) {
    let said: Vec<&str> = ["regrow"].iter().chain(words).copied().collect();
    let mut command = mycelium(home, &said);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    said_by(&command.output().expect("the command runs"))
}

/// What a run printed, what it said on its error output, and the
/// code it ended with.
fn said_by(ended: &Output) -> (String, String, Option<i32>) {
    let printed = String::from_utf8_lossy(&ended.stdout).into_owned();
    let failed = String::from_utf8_lossy(&ended.stderr).into_owned();
    (printed, failed, ended.status.code())
}

// On 16 December 2026 bringing a lead session back took root's hands
// three times, and no command asked a node for it. This one does:
// the session named and nothing else, answered once it is present.
#[test]
fn a_regrow_asks_this_machines_node_for_the_session_named_and_says_where_it_stands() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let socket = home.path().join("r").join("mycelium").join("work.sock");
    let asked = answering(&socket, &regrew());

    let (printed, said, code) = regrow_run(home.path(), &["GONE01"]);

    assert_eq!(
        asked.try_recv().ok(),
        Some(json!({"Regrow": {"session": "GONE01"}})),
        "the node is asked for the session named and nothing else: {said}"
    );
    assert_eq!(code, Some(0), "it ends well: {said}");
    assert_eq!(printed, "", "its line is said, not printed: {printed}");
    assert_eq!(
        said.trim_end(),
        "mycelium regrow: skiff regrew 019b2c4e-7d1a-7c3e-9f10-5a6b7c8d9e0f as GONE01 in the \
         hold 5c0ffee1, in /home/tern/src/tide; its hold 0ddba11e, whose program was not \
         presenting, was ended; present after 4.2 s; join it with: mycelium --realm work \
         attach 5c0ffee1",
        "where it stands, what was ended for it and how long it took"
    );

    // Asked for JSON, the answer is printed as the node gave it.
    let (printed, said, code) = regrow_run(home.path(), &["GONE01", "-o", "json"]);
    let line = serde_json::from_str::<Value>(printed.trim_end()).ok();
    assert_eq!(
        (line, code),
        (Some(regrew()), Some(0)),
        "the answer as it was given: {printed}{said}"
    );
}

// WT3NC4's row, 16 December 2026: a refused regrow ends 1, where a
// refused start still ends 0, so whatever runs it reads the refusal
// from its end and the node's words from its line.
#[test]
fn a_regrow_refused_ends_1_in_the_nodes_words() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let socket = home.path().join("r").join("mycelium").join("work.sock");
    let why = "GONE01 isn't regrown: a session presents in its hold 0ddba11e, so its program \
               runs. `mycelium sessions` says how it stands";
    let refusal = json!({"Err": why});
    let asked = answering(&socket, &refusal);

    let (printed, said, code) = regrow_run(home.path(), &["GONE01"]);

    assert!(asked.try_recv().is_ok(), "the node is asked: {said}");
    assert_eq!(
        (said.trim_end(), printed.as_str(), code),
        (format!("mycelium regrow: {why}").as_str(), "", Some(1)),
        "the node's words, and an end of 1"
    );
    let (printed, said, code) = regrow_run(home.path(), &["GONE01", "-o", "json"]);
    let line = serde_json::from_str::<Value>(printed.trim_end()).ok();
    assert_eq!(
        (line, code),
        (Some(refusal), Some(1)),
        "as JSON the refusal is printed as given, and it ends 1 all the same: {said}"
    );
}

// A node from before the ask reads no request in it. The command
// says that, and that nothing was ended or begun, never the list of
// every request that node knows.
#[test]
fn a_regrow_asked_of_a_node_from_before_it_says_so_and_ends_1() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let socket = home.path().join("r").join("mycelium").join("work.sock");
    let before = json!({"Err": "not a request: unknown variant `Regrow`, expected one of \
                                `Present`, `Gone`, `Send`"});
    let asked = answering(&socket, &before);

    let (_, said, code) = regrow_run(home.path(), &["GONE01"]);

    assert!(asked.try_recv().is_ok(), "the node is asked: {said}");
    assert_eq!(
        (said.trim_end(), code),
        (
            "mycelium regrow: this machine's node is from before it regrew a session, so it \
             read no ask in this and nothing was ended or begun: it regrows one once it \
             runs a build that does",
            Some(1)
        ),
        "what a node from before the ask answers, in the command's words"
    );
}

// A worker's session has no node socket: its regrow of a session
// beside it goes to the worker socket its node told it, the same
// line, and is answered the same.
#[test]
fn a_workers_session_asks_its_regrow_of_the_worker_socket_it_was_told() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let worker = home.path().join("worker.sock");
    let asked = answering(&worker, &regrew());

    let ran = on_worker(home.path(), &worker, "work", &["regrow", "GONE01"], "");

    let (_, said, code) = said_by(&ran);
    assert_eq!(
        asked.try_recv().ok(),
        Some(json!({"Regrow": {"session": "GONE01"}})),
        "the worker socket is asked for the session named and nothing else: {said}"
    );
    assert_eq!(code, Some(0), "it ends well: {said}");
    assert!(
        said.contains("skiff regrew 019b2c4e-7d1a-7c3e-9f10-5a6b7c8d9e0f as GONE01"),
        "and says where it stands: {said}"
    );
    let refusal = json!({"Err": "a session that runs strictly fenced regrows none"});
    let worker = home.path().join("strict.sock");
    let asked = answering(&worker, &refusal);
    let ran = on_worker(home.path(), &worker, "work", &["regrow", "GONE01"], "");
    let (_, said, code) = said_by(&ran);
    assert!(
        asked.try_recv().is_ok(),
        "the worker socket is asked: {said}"
    );
    assert_eq!(
        (said.trim_end(), code),
        (
            "mycelium regrow: a session that runs strictly fenced regrows none",
            Some(1)
        ),
        "a refusal there ends 1 in the node's words"
    );
}
