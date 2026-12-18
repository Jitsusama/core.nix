//! `mycelium receptors found`, `mycelium sensed` and `mycelium
//! senseable`, each run as its own process: what it asks a node, what
//! it prints, and how it ends.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use serde_json::{Value, json};

/// A node's socket at `dir`'s `node.sock` that answers each ask of its
/// one client with the next of `answers`, and what it was asked, in
/// order.
fn node_answering(dir: &Path, answers: Vec<Value>) -> (PathBuf, Receiver<Value>) {
    use std::io::{BufRead as _, BufReader};
    let socket = dir.join("node.sock");
    let listening = std::os::unix::net::UnixListener::bind(&socket).expect("it binds");
    let (asked, asks) = channel();
    std::thread::spawn(move || {
        let (stream, _) = listening.accept().expect("a client comes");
        let mut reading = BufReader::new(&stream);
        for answer in answers {
            let mut line = String::new();
            if reading.read_line(&mut line).expect("it asks") == 0 {
                return;
            }
            let ask = serde_json::from_str(&line).expect("an ask is JSON");
            asked.send(ask).expect("the test still listens");
            (&stream)
                .write_all(format!("{answer}\n").as_bytes())
                .expect("it is answered");
        }
    });
    (socket, asks)
}

/// A node's answer that `moved`, `same`, `unwanted` and `refused` lines
/// were each so taken, the refused for `why`.
fn answer(counts: [usize; 4], why: &[&str]) -> Value {
    let [moved, same, unwanted, refused] = counts;
    json!({"Ok": {"Found": {
        "moved": moved, "same": same, "unwanted": unwanted, "refused": refused, "why": why,
    }}})
}

/// Runs `mycelium --realm work receptors found` and `words`, asking the
/// node at `socket`, with `input` on its input.
fn found(dir: &Path, socket: &Path, words: &[&str], input: &str) -> Output {
    let mut running = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .args(["receptors", "found"])
        .args(words)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("mycelium runs");
    let mut writing = running.stdin.take().expect("its input is a pipe");
    // A run that ends before reading all of it closes the pipe.
    let _ = writing.write_all(input.as_bytes());
    drop(writing);
    running.wait_with_output().expect("it ends")
}

/// The next thing the stand-in node was asked, soon.
fn next(asks: &Receiver<Value>) -> Value {
    asks.recv_timeout(Duration::from_secs(10))
        .expect("the node is asked")
}

const TERN: &str = "changes/git.example/jsama/tern";

#[test]
fn a_receptor_hands_the_node_its_lines_and_prints_what_became_of_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, asks) = node_answering(dir.path(), vec![answer([1, 1, 1, 0], &[])]);
    let lines = [
        json!({"unit": format!("{TERN}/12"), "fields": {"checks": "failing"}, "ends": false}),
        json!({"unit": format!("{TERN}/13"), "fields": {"draft": "no"}}),
        json!({"unit": "changes/git.example/jsama/skiff/2", "fields": {}}),
    ];
    let input = format!("{}\n\n{}\n{}\n", lines[0], lines[1], lines[2]);
    let told = found(dir.path(), &socket, &["changes"], &input);
    assert_eq!(
        next(&asks),
        json!({"Found": {"source": "changes", "lines": lines}}),
        "each line as it was written, in order, a blank one skipped"
    );
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "moved 1, same 1, unwanted 1, refused 0\n"
    );
    assert!(
        told.status.success(),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
}

#[test]
fn a_line_refused_fails_the_run_once_the_rest_were_handed_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let why = "changes has no field title";
    let (socket, asks) = node_answering(dir.path(), vec![answer([1, 0, 0, 1], &[why])]);
    let input = format!(
        "{}\nnot json\n{}\n",
        json!({"unit": format!("{TERN}/12"), "fields": {"draft": "no"}}),
        json!({"unit": format!("{TERN}/13"), "fields": {"title": "words"}}),
    );
    let told = found(dir.path(), &socket, &["changes"], &input);
    let asked = next(&asks);
    assert_eq!(
        asked["Found"]["lines"].as_array().map(Vec::len),
        Some(2),
        "a line that is no JSON isn't handed over, and the others still are"
    );
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "moved 1, same 0, unwanted 0, refused 2\n",
        "the line that was no JSON is counted with the node's refused"
    );
    assert_eq!(
        told.status.code(),
        Some(1),
        "a run's failure, not a wrong ask"
    );
    let said = String::from_utf8_lossy(&told.stderr);
    assert!(said.contains(why), "{said}");
    assert!(said.contains("a line is one JSON object"), "{said}");
    assert!(
        !said.contains("words") && !said.contains("not json"),
        "nothing a line held is said back: {said}"
    );
}

#[test]
fn more_lines_than_a_node_takes_at_once_go_in_as_many_asks_as_they_need() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let answers = vec![answer([1024, 0, 0, 0], &[]), answer([0, 6, 0, 0], &[])];
    let (socket, asks) = node_answering(dir.path(), answers);
    let lines: Vec<String> = (1..=1030)
        .map(|number| {
            json!({"unit": format!("{TERN}/{number}"), "fields": {"draft": "no"}}).to_string()
        })
        .collect();
    let input = lines.join("\n");
    let told = found(dir.path(), &socket, &["changes"], &input);
    let sizes: Vec<_> = [next(&asks), next(&asks)]
        .iter()
        .map(|asked| asked["Found"]["lines"].as_array().map(Vec::len))
        .collect();
    assert_eq!(sizes, [Some(1024), Some(6)]);
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "moved 1024, same 6, unwanted 0, refused 0\n",
        "what became of them is summed over the asks"
    );
    assert!(told.status.success());
}

#[test]
fn a_word_that_cant_be_a_source_is_asked_wrongly_and_a_node_that_refuses_is_a_failed_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = dir.path().join("none.sock");
    let told = found(dir.path(), &nowhere, &["Changes"], "");
    assert_eq!(
        told.status.code(),
        Some(64),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
    let line = json!({"unit": format!("{TERN}/12"), "fields": {}}).to_string();
    let gone = found(dir.path(), &nowhere, &["changes"], &line);
    assert_eq!(
        gone.status.code(),
        Some(1),
        "no node answering is a failed run"
    );
    assert!(gone.stdout.is_empty(), "and nothing is printed of it");
    let refusing = json!({"Err": "only the person's own login may say what a receptor found"});
    let (socket, asks) = node_answering(dir.path(), vec![refusing]);
    let refused = found(dir.path(), &socket, &["changes"], &line);
    next(&asks);
    assert_eq!(refused.status.code(), Some(1));
    assert!(
        refused.stdout.is_empty(),
        "a node's refusal prints no counts"
    );
    let said = String::from_utf8_lossy(&refused.stderr);
    assert!(said.contains("only the person's own login"), "{said}");
}

/// Runs `mycelium --realm work sensed` and `words`, asking the node at
/// `socket`.
fn sensed(dir: &Path, socket: &Path, words: &[&str]) -> Output {
    asked("sensed", dir, socket, words)
}

/// Runs `mycelium --realm work` with `command` and `words`, asking the
/// node at `socket`.
fn asked(command: &str, dir: &Path, socket: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .arg(command)
        .args(words)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .output()
        .expect("mycelium runs")
}

#[test]
fn a_cell_is_printed_what_it_senses_a_record_a_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let record = |want: &str, seq: u64| {
        json!({
            "cell": "AAAAAA", "want": want, "said": format!("{TERN}/12"), "state": "taken",
            "why": null, "seq": seq, "told": [],
        })
    };
    let records = json!([record("sense@1", 14), record("sense@2", 13)]);
    let answers = vec![json!({"Ok": {"Sensed": records}})];
    let (socket, asks) = node_answering(dir.path(), answers);
    let told = sensed(dir.path(), &socket, &["--cell", "AAAAAA", "--after", "12"]);
    assert_eq!(
        next(&asks),
        json!({"Sensed": {"cell": "AAAAAA", "after": 12}}),
        "the cell and the count it read up to"
    );
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        format!("{}\n{}\n", record("sense@1", 14), record("sense@2", 13)),
        "each record whole, a line each, in the node's order"
    );
    assert!(
        told.status.success(),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
}

#[test]
fn an_asker_that_isnt_the_cell_ends_77_and_one_no_node_can_answer_ends_69() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let why = "the session that asks isn't the cell it names";
    let (socket, asks) = node_answering(dir.path(), vec![json!({"Ok": {"Unheld": why}})]);
    let unheld = sensed(dir.path(), &socket, &["--cell", "BBBBBB"]);
    assert_eq!(
        next(&asks),
        json!({"Sensed": {"cell": "BBBBBB", "after": 0}}),
        "with no count, all of it is asked for"
    );
    assert_eq!(unheld.status.code(), Some(77));
    assert!(unheld.stdout.is_empty(), "nothing is printed of the cell");
    let said = String::from_utf8_lossy(&unheld.stderr);
    assert!(said.contains(why), "{said}");
    let nowhere = dir.path().join("none.sock");
    let gone = sensed(dir.path(), &nowhere, &["--cell", "AAAAAA"]);
    assert_eq!(gone.status.code(), Some(69), "no node answers");
    let older = dir.path().join("older");
    std::fs::create_dir(&older).expect("a folder");
    let unknown = json!({"Err": "not a request: unknown variant `Sensed`, expected one of"});
    let (socket, asks) = node_answering(&older, vec![unknown]);
    let old = sensed(dir.path(), &socket, &["--cell", "AAAAAA"]);
    next(&asks);
    assert_eq!(old.status.code(), Some(69), "nor a node of an older build");
    let failing = dir.path().join("failing");
    std::fs::create_dir(&failing).expect("a folder");
    let (socket, asks) =
        node_answering(&failing, vec![json!({"Err": "who asks couldn't be told"})]);
    let failed = sensed(dir.path(), &socket, &["--cell", "AAAAAA"]);
    next(&asks);
    assert_eq!(
        failed.status.code(),
        Some(1),
        "a node that fails is a failed run"
    );
    let wordless = sensed(dir.path(), &nowhere, &[]);
    assert_eq!(
        wordless.status.code(),
        Some(64),
        "and no cell named is asked wrongly"
    );
}

#[test]
fn what_may_be_sensed_is_printed_as_one_line_for_the_session_named_or_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = json!({"fence": "strict", "sources": {
        "cells": {"units": [["NODE"]], "fields": {"state": ["busy", "idle"]},
                  "open": ["cells/kestrel"]},
    }});
    let answers = vec![json!({"Ok": {"Senseable": said}})];
    let (socket, asks) = node_answering(dir.path(), answers.clone());
    let told = asked("senseable", dir.path(), &socket, &["--session", "AAAAAA"]);
    assert_eq!(
        next(&asks),
        json!({"Senseable": {"address": "AAAAAA"}}),
        "the session that asks is named by its address"
    );
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        format!("{said}\n"),
        "the node's answer whole, as one line"
    );
    assert!(
        told.status.success(),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
    let unnamed = dir.path().join("unnamed");
    std::fs::create_dir(&unnamed).expect("a folder");
    let (socket, asks) = node_answering(&unnamed, answers);
    let told = asked("senseable", dir.path(), &socket, &[]);
    assert_eq!(
        next(&asks),
        json!({"Senseable": {}}),
        "and with none named, none is said"
    );
    assert!(told.status.success(), "which is answered all the same");
}

#[test]
fn a_node_from_before_it_said_what_may_be_sensed_ends_69_as_no_node_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = dir.path().join("none.sock");
    let gone = asked("senseable", dir.path(), &nowhere, &[]);
    assert_eq!(gone.status.code(), Some(69), "no node answers");
    let unknown = json!({"Err": "not a request: unknown variant `Senseable`, expected one of"});
    let (socket, asks) = node_answering(dir.path(), vec![unknown]);
    let old = asked("senseable", dir.path(), &socket, &[]);
    next(&asks);
    assert_eq!(old.status.code(), Some(69), "nor a node of an older build");
    assert!(old.stdout.is_empty(), "and nothing is printed of it");
    let why = String::from_utf8_lossy(&old.stderr);
    assert!(why.contains("says nothing of what may be sensed"), "{why}");
    let failing = dir.path().join("failing");
    std::fs::create_dir(&failing).expect("a folder");
    let (socket, asks) = node_answering(&failing, vec![json!({"Err": "it couldn't be read"})]);
    let failed = asked("senseable", dir.path(), &socket, &[]);
    next(&asks);
    assert_eq!(
        failed.status.code(),
        Some(1),
        "a node that fails is a failed run"
    );
}

#[test]
fn a_cell_that_waits_asks_once_and_prints_nothing_where_nothing_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, asks) = node_answering(dir.path(), vec![json!({"Ok": {"Sensed": []}})]);
    let words = ["--cell", "AAAAAA", "--after", "12", "--wait", "30"];
    let told = sensed(dir.path(), &socket, &words);
    assert_eq!(
        next(&asks),
        json!({"SensedWithin": {"cell": "AAAAAA", "after": 12, "within": 30}}),
        "the wait is the node's to keep, so it is asked once, by an ask of its own"
    );
    assert!(
        told.stdout.is_empty(),
        "nothing moved, so nothing is printed"
    );
    assert!(
        told.status.success(),
        "{}",
        String::from_utf8_lossy(&told.stderr)
    );
}

#[test]
fn a_node_that_cant_wait_ends_69_and_never_reads_as_nothing_having_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let unknown = "not a request: unknown variant `SensedWithin`, expected one of `Sensed`";
    let (socket, asks) = node_answering(dir.path(), vec![json!({"Err": unknown})]);
    let told = sensed(dir.path(), &socket, &["--cell", "AAAAAA", "--wait", "30"]);
    assert_eq!(
        next(&asks),
        json!({"SensedWithin": {"cell": "AAAAAA", "after": 0, "within": 30}}),
        "a wait is no word a node that can't wait takes for a plain read"
    );
    assert_eq!(
        told.status.code(),
        Some(69),
        "so a caller that waits again is told why and doesn't ask on and on"
    );
    let why = String::from_utf8_lossy(&told.stderr);
    assert!(why.contains("can't wait"), "{why}");
    assert!(
        told.stdout.is_empty(),
        "and nothing is printed that could read as a record"
    );
}
