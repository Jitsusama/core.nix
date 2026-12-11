//! `mycelium entries`: a session's entries asked of this machine's
//! node by a word of its own, and what its reader said printed as it
//! is, a whole line at a time, however the node's answer ends.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output};

/// What `mycelium entries` ends with where the node cut its answer
/// at a bound of its own: not now, as the shared table of exits has
/// it.
const TRY_AGAIN: i32 = 75;

/// Runs `mycelium entries` with `words` against a node the test
/// plays at a socket under `home`, which answers its one ask with
/// `answer`, a line each, and hangs up; with what the command
/// printed and said, and reads what the node was asked.
fn asked_of_a_node_answering(
    home: &Path,
    words: &[&str],
    answer: Vec<String>,
) -> (Output, impl FnOnce() -> String) {
    let socket = home.join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a node's socket");
    let node = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("mycelium connects");
        let mut asked = String::new();
        BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("its ask is read");
        for line in answer {
            (&stream)
                .write_all(format!("{line}\n").as_bytes())
                .expect("the answer is written");
        }
        asked
    });
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(&socket)
        .arg("entries")
        .args(words)
        .env("HOME", home)
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .output()
        .expect("mycelium runs");
    // Joined only where asked: a word mycelium refuses asks nothing,
    // and its node would wait for an ask that never comes.
    (ran, move || node.join().expect("the node answered"))
}

/// The node's first line where it has skiff's reader say them.
fn entering() -> String {
    "{\"Ok\":{\"Entering\":{\"machine\":\"skiff\"}}}".to_owned()
}

/// The line a node sends `bytes` of what a reader said as.
fn out(bytes: impl AsRef<[u8]>) -> String {
    format!("{{\"Out\":\"{}\"}}", STANDARD.encode(bytes))
}

/// What a command printed and what it said, as text.
fn printed_and_said(ran: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

// The row itself: the portal runs this in a process of its own and
// reads the reader's lines from what it prints, so they are printed
// as the reader said them, however the node cut them into pieces.
#[test]
fn entries_asks_the_node_by_its_word_and_prints_what_the_reader_said_as_it_is() {
    let home = tempfile::tempdir().expect("a home");
    let lines = "{\"type\":\"header\",\"session\":\"s-a\"}\n\
                 {\"type\":\"entry\",\"entry\":{\"id\":\"e2\",\"text\":\"caf\u{e9}\"}}\n\
                 {\"type\":\"caught-up\"}\n";
    // A piece ends where the node cut it: within a line, and within
    // a character of more than one byte.
    let within = lines.find('\u{e9}').expect("a character of two bytes") + 1;
    let (first, rest) = lines.as_bytes().split_at(within);
    let answer = vec![entering(), out(first), out(rest), "\"Ended\"".to_owned()];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a", "--after", "e1"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(
        asked().trim_end(),
        "{\"Entries\":{\"session\":\"s-a\",\"after\":\"e1\"}}",
        "it asks for the session's entries after the one named"
    );
    assert_eq!(printed, lines, "and prints what the reader said as it is");
    assert_eq!(said, "", "saying nothing more");
}

#[test]
fn entries_with_no_entry_named_asks_for_the_whole() {
    let home = tempfile::tempdir().expect("a home");
    let answer = vec![entering(), "\"Ended\"".to_owned()];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(
        asked().trim_end(),
        "{\"Entries\":{\"session\":\"s-a\"}}",
        "it names no entry to read after"
    );
    assert_eq!(
        printed, "",
        "and prints nothing where the reader said nothing"
    );
}

// A node ends its reader at a bound of its own, and what it sent
// after the last line break is no line. The portal reads lines, so
// what is no line is not printed; it asks again after the last
// entry it read, and the end says that there is more to ask for.
#[test]
fn entries_cut_at_the_nodes_bound_prints_whole_lines_alone_and_ends_as_not_now() {
    let home = tempfile::tempdir().expect("a home");
    let whole = "{\"type\":\"entry\",\"entry\":{\"id\":\"e2\"}}\n";
    let why = "an ask for entries is answered 33554432 bytes at most: ask again after this entry";
    let answer = vec![
        entering(),
        out(format!("{whole}{{\"type\":\"ent")),
        format!("{{\"Cut\":{{\"after\":\"e2\",\"why\":\"{why}\"}}}}"),
    ];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(
        ran.status.code(),
        Some(TRY_AGAIN),
        "it ends as not now: {said}"
    );
    asked();
    assert_eq!(printed, whole, "it prints the lines that came whole alone");
    assert!(
        said.contains("e2") && said.contains(why),
        "and says the entry to ask again after, and why: {said}"
    );
}

#[test]
fn entries_whose_reader_failed_prints_whole_lines_alone_and_fails_saying_why() {
    let home = tempfile::tempdir().expect("a home");
    let whole = "{\"type\":\"header\",\"session\":\"s-a\"}\n";
    let answer = vec![
        entering(),
        out(format!("{whole}{{\"type\":\"ent")),
        "{\"Failed\":\"pi-record ended as 3\"}".to_owned(),
    ];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "it fails: {said}");
    asked();
    assert_eq!(printed, whole, "it prints the lines that came whole alone");
    assert!(
        said.contains("pi-record ended as 3"),
        "and says why, in the node's words: {said}"
    );
}

// A node that stops as it answers closes the connection with no
// last line. Ended well, a pipe would read a log cut short as whole.
#[test]
fn entries_at_a_node_that_hangs_up_before_the_end_fails_saying_to_ask_again() {
    let home = tempfile::tempdir().expect("a home");
    let whole = "{\"type\":\"entry\",\"entry\":{\"id\":\"e2\"}}\n";
    let answer = vec![entering(), out(format!("{whole}{{\"type\":\"ent"))];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "it fails: {said}");
    asked();
    assert_eq!(printed, whole, "it prints the lines that came whole alone");
    assert!(
        said.contains("hung up before its answer ended"),
        "and says what the node did: {said}"
    );
}

#[test]
fn entries_the_node_refuses_fails_in_the_nodes_words_and_prints_nothing() {
    let home = tempfile::tempdir().expect("a home");
    let why = "this machine's node was given no reader of entries (--entries-with)";
    let answer = vec![format!("{{\"Err\":\"{why}\"}}")];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "it fails: {said}");
    asked();
    assert!(
        said.contains(why),
        "it says why, in the node's words: {said}"
    );
    assert_eq!(printed, "", "and prints nothing a pipe reads as a line");
}

// The command is run first right after a build is taken, at a node
// started before it took the word, which refuses it as no request.
#[test]
fn entries_at_a_node_from_before_the_word_fails_saying_to_restart_it() {
    let home = tempfile::tempdir().expect("a home");
    let answer = vec![
        "{\"Err\":\"not a request: unknown variant `Entries`, expected `Machines`\"}".to_owned(),
    ];

    let (ran, asked) = asked_of_a_node_answering(home.path(), &["s-a"], answer);

    let (printed, said) = printed_and_said(&ran);
    assert_eq!(ran.status.code(), Some(1), "it fails: {said}");
    asked();
    assert!(
        said.contains("restart it on this build"),
        "it says what to do: {said}"
    );
    assert_eq!(printed, "", "and prints nothing a pipe reads as a line");
}
