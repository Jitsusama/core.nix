//! A command that asks its node one thing, run against a node the
//! test plays: the node answers that one ask with a line the test
//! gives it, and the test reads what the command printed, said and
//! asked.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Output};

/// Runs `mycelium` with `command` against a node the test plays at a
/// socket under `home`, which answers its one ask with `answer`;
/// with what the command printed and said, and reads what the node
/// was asked.
pub fn asked_of_a_node_answering(
    home: &Path,
    command: &str,
    answer: String,
) -> (Output, impl FnOnce() -> String) {
    let socket = home.join("node.sock");
    let listener = UnixListener::bind(&socket).expect("a node's socket");
    let node = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("mycelium connects");
        let mut asked = String::new();
        BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("its ask is read");
        (&stream)
            .write_all(format!("{answer}\n").as_bytes())
            .expect("the answer is written");
        asked
    });
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(&socket)
        .arg(command)
        .env("HOME", home)
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .output()
        .expect("mycelium runs");
    // Joined only where asked: a word mycelium refuses asks nothing,
    // and its node would wait for an ask that never comes.
    (ran, move || node.join().expect("the node answered"))
}
