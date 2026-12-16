//! `mycelium vita` as its own process, asked of a node at a socket
//! with its state kept under a temporary home, for the tests of the
//! count and of the count kept.

use std::path::Path;
use std::process::{Command, Stdio};

/// `mycelium vita` with `words`, asked of the node at `socket`, its
/// state kept under `home`.
pub fn asked(home: &Path, socket: &Path, words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .arg("vita")
        .args(words)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home)
        .env("XDG_STATE_HOME", home)
        .env("COLUMNS", "100")
        .env_remove("AGENTS_RUNTIME_DIR")
        // No worker socket of the session running the tests, as one on
        // a worker is told.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .stdin(Stdio::null());
    command
}
