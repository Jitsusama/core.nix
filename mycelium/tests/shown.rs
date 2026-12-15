//! `mycelium shown`: the sessions workers told this machine's node of
//! that live on workers beside them, asked of the node by a word of
//! their own and printed as the node answers.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::process::Command;

#[test]
fn shown_asks_the_node_by_a_word_of_its_own_and_prints_what_it_answers() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a node's socket");
    // A node the test plays: it answers one ask, with no session.
    let node = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("mycelium connects");
        let mut asked = String::new();
        BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("its ask is read");
        (&stream)
            .write_all(b"{\"Ok\":{\"Shown\":[]}}\n")
            .expect("the answer is written");
        asked
    });

    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(&socket)
        .arg("shown")
        .env("HOME", home.path())
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .output()
        .expect("mycelium runs");

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    // Before the node is joined: a word mycelium refuses asks nothing.
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(
        node.join().expect("the node answered").trim_end(),
        "\"Shown\"",
        "it asks for these alone, by their own word"
    );
    assert_eq!(
        printed.trim_end(),
        "{\"Ok\":{\"Shown\":[]}}",
        "and prints the node's answer as one line"
    );
}
