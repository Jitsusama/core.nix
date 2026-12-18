//! `mycelium carry HYPHA --to MACHINE --ahead SESSION` run as its
//! own process: only the command opens its node's socket, prints and
//! ends with a code, so only this shows that it makes one ask, waits
//! for its one answer, prints the one line a program that orders a
//! move reads, and ends with code 1 for a pass that failed and for a
//! node that isn't there, a line printed all the same.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::mpsc;

use serde_json::{Value, json};

/// The hypha whose scratch goes ahead.
const HARBOUR: &str = "QEST-20261128-HARBOR";

/// A node's socket under `home` that answers the one ask made of it
/// with `answer` and hands that ask to the case, as it was written.
fn node(home: &Path, answer: &Value) -> (PathBuf, mpsc::Receiver<Value>) {
    let path = home.join("node.sock");
    let listener = UnixListener::bind(&path).expect("a node's socket");
    let answer = format!("{answer}\n");
    let (asked, asks) = mpsc::channel();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the command reaches the socket");
        let mut writing = stream.try_clone().expect("the socket clones");
        let mut line = String::new();
        (BufReader::new(stream).read_line(&mut line)).expect("the command writes its ask");
        let said = serde_json::from_str(&line).expect("the ask is JSON");
        // A case that ended already reads no ask.
        let _ = asked.send(said);
        let _ = writing.write_all(answer.as_bytes());
    });
    (path, asks)
}

/// The command run for a pass of the session 0193-ab to tern, asked
/// of the node at `socket`.
fn taken(socket: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .args(["carry", HARBOUR, "--to", "tern", "--ahead", "0193-ab"])
        .output()
        .expect("mycelium runs")
}

/// What `output` printed, which is one line of JSON, and the code
/// it ended with.
fn printed(output: &Output) -> (Value, Option<i32>) {
    let said = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines.len(), 1, "it prints one line: {said:?}");
    let line = serde_json::from_str(lines[0]).expect("the line is JSON");
    (line, output.status.code())
}

#[test]
fn a_pass_that_stands_is_printed_with_its_number_for_the_one_ask_made() {
    let home = tempfile::tempdir().expect("a folder");
    let (socket, asks) = node(home.path(), &json!({"Ok": {"SentAhead": {"pass": 4}}}));

    let (line, code) = printed(&taken(&socket));

    assert_eq!(
        line,
        json!({"kind": "ahead", "session": "0193-ab", "to": "tern", "stands": 4}),
        "the pass its node says stands on tern is printed otherwise"
    );
    assert_eq!(code, Some(0), "a pass that stands ends the command badly");
    assert_eq!(
        asks.recv().expect("the node was asked"),
        json!({"SendAhead": {"quest": HARBOUR, "session": "0193-ab", "to": "tern"}}),
        "the node is asked another thing than one pass of that session to tern"
    );
}

#[test]
fn a_pass_not_due_is_printed_with_its_why_and_ends_the_command_well() {
    let home = tempfile::tempdir().expect("a folder");
    let why = "its scratch holds no file";
    let (socket, _asks) = node(home.path(), &json!({"Ok": {"SentAhead": {"why": why}}}));

    let (line, code) = printed(&taken(&socket));

    assert_eq!(
        line,
        json!({"kind": "ahead", "session": "0193-ab", "to": "tern", "not": why}),
        "why no pass is due is printed otherwise"
    );
    assert_eq!(code, Some(0), "a pass not due ends the command badly");
}

#[test]
fn a_pass_that_failed_is_printed_as_failed_in_the_nodes_words_and_ends_with_code_1() {
    let home = tempfile::tempdir().expect("a folder");
    let why = "skiff's parts of pass 4 of 0193-ab stood still on their way to tern; ask for it \
               again, or carry the session with no pass";
    let (socket, _asks) = node(home.path(), &json!({ "Err": why }));

    let (line, code) = printed(&taken(&socket));

    assert_eq!(
        line,
        json!({"kind": "failed", "why": why}),
        "a pass the node failed is printed in other words"
    );
    assert_eq!(code, Some(1), "a pass that failed ends the command well");
}

#[test]
fn an_answer_that_says_neither_a_pass_nor_a_why_or_both_is_printed_as_failed() {
    for answer in [
        json!({"Ok": {"SentAhead": {}}}),
        json!({"Ok": {"SentAhead": {"pass": 4, "why": "its scratch holds no file"}}}),
        json!({"Ok": {"SentAhead": {"pass": 0}}}),
        json!({"Ok": "Noted"}),
    ] {
        let home = tempfile::tempdir().expect("a folder");
        let (socket, _asks) = node(home.path(), &answer);

        let (line, code) = printed(&taken(&socket));

        assert_eq!(
            line,
            json!({"kind": "failed", "why": "this machine's node answered a pass ahead of \
                   0193-ab with what is no answer to one; ask for it again, or carry the \
                   session with no pass"}),
            "{answer} is read as a pass or as why none was due"
        );
        assert_eq!(code, Some(1), "{answer} ends the command well");
    }
}

#[test]
fn a_machine_with_no_node_at_its_socket_prints_a_pass_that_failed_and_ends_with_code_1() {
    let home = tempfile::tempdir().expect("a folder");

    let (line, code) = printed(&taken(&home.path().join("node.sock")));

    assert_eq!(line["kind"], json!("failed"), "no node is read as a pass");
    let why = line["why"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("this machine's node didn't answer an ask for a pass ahead of 0193-ab: ")
            && why.ends_with("; ask for it again, or carry the session with no pass"),
        "a pass no node took names no machine first or ends on no way: {line}"
    );
    assert_eq!(code, Some(1), "a pass no node took ends the command well");
}
