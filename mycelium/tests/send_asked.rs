//! `mycelium send`: what it asks its node, once, for a session's
//! line and for a program's, run as its own process against a
//! stand-in node that keeps each ask it was given.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{self, Receiver};

/// What the stand-in answers every ask: nothing is sent there.
const REFUSAL: &str = r#"{"Err":"a stand-in sends nothing"}"#;

/// A node at `socket` refusing each ask, one connection an ask as
/// the command makes them, handing on each ask before it answers,
/// so every ask is in hand once the command that made it has ended.
fn node_refusing(socket: &Path) -> Receiver<String> {
    let listener = UnixListener::bind(socket).expect("the node's socket");
    let (given, asked) = mpsc::channel();
    std::thread::spawn(move || {
        while let Ok((client, _)) = listener.accept() {
            let mut ask = String::new();
            let _ = BufReader::new(&client).read_line(&mut ask);
            let _ = given.send(ask);
            let _ = writeln!(&client, "{REFUSAL}");
        }
    });
    asked
}

/// Each line a stand-in node was asked by `mycelium send` and
/// `words`, typed in a home that holds nothing else, with what the
/// command said of itself and the code it ended with.
fn asked_by(words: &[&str]) -> (Vec<String>, String) {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("node.sock");
    let asked = node_refusing(&socket);
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(&socket)
        .arg("send")
        .args(words)
        .current_dir(home.path())
        .env("HOME", home.path())
        .env("XDG_RUNTIME_DIR", home.path().join("r"))
        .env("XDG_STATE_HOME", home.path().join("s"))
        .env("MYCELIUM_REALM", "work")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs");
    let asked = asked.try_iter().collect();
    let said = String::from_utf8_lossy(&ran.stderr);
    (asked, format!("{said}(ended {:?})", ran.status.code()))
}

// A command and the node it asks are not built together: a machine
// whose command is newer than its running node asks that node all
// the same. So what a session's send is asked as is held byte for
// byte, the barest and one that says each thing a send may.
#[test]
fn a_sessions_send_is_asked_of_its_node_in_the_bytes_it_always_was() {
    let (asked, said) = asked_by(&["--from", "HARBOR", "--text", "merged", "peer.kelp01"]);
    let bare = r#"{"Send":{"from":"HARBOR","groups":["peer.kelp01"],"text":"merged"}}"#;
    assert_eq!(
        asked,
        [bare.to_owned() + "\n"],
        "the barest send, asked once; the command said: {said}"
    );

    let (asked, said) = asked_by(&[
        "--from",
        "HARBOR",
        "--intent",
        "fyi",
        "--re",
        "1-KELP01-1-a",
        "--proposes",
        "--text",
        "he says yes",
        "@KELP01",
        "#quest/4uhc5q",
    ]);
    let whole = concat!(
        r#"{"Send":{"from":"HARBOR","groups":["peer.kelp01","quest.4uhc5q"],"intent":"fyi","#,
        r#""text":"he says yes","re":"1-KELP01-1-a","proposes":true}}"#,
    );
    assert_eq!(
        asked,
        [whole.to_owned() + "\n"],
        "a send that says each, asked once; the command said: {said}"
    );
}

// A send names who says it, and one that names nobody is refused
// where it is typed, with no node asked.
#[test]
fn a_send_that_names_no_sayer_asks_no_node() {
    let (asked, said) = asked_by(&["--text", "merged", "peer.kelp01"]);
    assert!(asked.is_empty(), "no node is asked: {asked:?}");
    assert!(
        said.ends_with("(ended Some(64))"),
        "it ends as a line typed wrongly does: {said}"
    );
}

// A program that is no session says its line with a label, and its
// node writes the sender: the ask names none, and carries the label
// as the one key more than a session's send holds.
#[test]
fn a_programs_send_asks_its_node_to_say_it_naming_no_sender() {
    let (asked, said) = asked_by(&[
        "--program",
        "nightly-backup",
        "--text",
        "the backup ran",
        "peer.kelp01",
    ]);
    let program = concat!(
        r#"{"Send":{"from":"","groups":["peer.kelp01"],"text":"the backup ran","#,
        r#""program":"nightly-backup"}}"#,
    );
    assert_eq!(
        asked,
        [program.to_owned() + "\n"],
        "asked once, with its label; the command said: {said}"
    );
}
