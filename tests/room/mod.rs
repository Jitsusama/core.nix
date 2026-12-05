//! What the tests that run `mycelium` as a room's process share: the
//! command run with no node's socket of its own, told a worker socket
//! and the realm it is held in.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// Runs `mycelium --realm work` and `words` with `input` on its input,
/// told the worker socket `worker` and that it is held in the realm
/// `told`, as a room's lanes and its reader are. The only node's
/// socket in its reach is one standing in `dir`: where the tests
/// themselves run in a session, that session's own is named to it by
/// no variable.
pub fn roomed(dir: &Path, worker: &Path, told: &str, words: &[&str], input: &str) -> Output {
    let mut running = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work"])
        .args(words)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        .env_remove("AGENTS_RUNTIME_DIR")
        .env("MYCELIUM_WORKER_SOCKET", worker)
        .env("MYCELIUM_REALM", told)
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
