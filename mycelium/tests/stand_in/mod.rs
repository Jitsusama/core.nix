//! A stand-in node at a realm's own socket, and a call asked of it as
//! a session where a node serves it asks.
//!
//! A case that reads what a command says of its node's refusal, and
//! then runs the call that refusal names, wants one node to answer
//! both: this one answers each ask as its case says and keeps what it
//! was asked, so the case reads what the call named asked too.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use serde_json::Value;

/// The asks a stand-in node was given, each as it read it.
pub type Asked = Arc<Mutex<Vec<Value>>>;

/// What a stand-in says of a run it takes: that it runs on tern, and
/// that it ended well.
pub fn ran() -> Vec<String> {
    vec![
        r#"{"Ok":{"Running":{"machine":"tern"}}}"#.to_owned(),
        r#"{"Exited":0}"#.to_owned(),
    ]
}

/// A stand-in node at `socket` that says of each ask the lines
/// `answers` gives for it, and keeps each ask.
fn stood(socket: &Path, answers: fn(&Value) -> Vec<String>) -> Asked {
    let listener = UnixListener::bind(socket).expect("the stand-in's socket");
    let asked: Asked = Arc::default();
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let mut writing = stream.try_clone().expect("the socket clones");
            let Some(Ok(line)) = BufReader::new(stream).lines().next() else {
                continue;
            };
            let ask: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
            let said = answers(&ask);
            kept.lock().expect("the asks kept").push(ask);
            for answer in said {
                let _ = writeln!(writing, "{answer}");
            }
        }
    });
    asked
}

/// A folder for one test, short enough for a socket two folders down,
/// with a stand-in in it that answers at the socket of the realm
/// `work` as `answers` says.
pub fn harbour(answers: fn(&Value) -> Vec<String>) -> (tempfile::TempDir, Asked) {
    const SHORT: usize = 40;
    let within = Some(std::env::temp_dir())
        .filter(|within| within.as_os_str().len() <= SHORT)
        .unwrap_or_else(|| "/tmp".into());
    let dir = tempfile::tempdir_in(&within)
        .unwrap_or_else(|error| panic!("no folder in {}: {error}", within.display()));
    let runtime = dir.path().join("mycelium");
    std::fs::create_dir(&runtime).expect("the node's folder in the runtime folder");
    let asked = stood(&runtime.join("work.sock"), answers);
    (dir, asked)
}

/// `mycelium` given `words`, asked in `dir` of the realm the process
/// is held in, at that realm's own socket, as a session where a node
/// serves it asks, with nothing of the login this test runs in.
pub fn asking(words: &[&str], dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(words)
        .current_dir(dir)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .env("MYCELIUM_REALM", "work")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .stdin(Stdio::null());
    command
}
