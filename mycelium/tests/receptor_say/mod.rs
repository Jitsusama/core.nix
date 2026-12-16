//! What the tests of a receptor's say share: the say itself, run as a
//! receptor runs it.

use std::path::Path;
use std::process::{Command, Output};

/// Runs `mycelium --realm work receptors say` and `words`, keeping its
/// state in `dir`, with no node running and none of a worker machine's.
pub fn say(dir: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "receptors", "say"])
        .args(words)
        .arg("--state-folder")
        .arg(dir)
        .env("HOME", dir)
        .env("XDG_RUNTIME_DIR", dir)
        .env("XDG_STATE_HOME", dir)
        // No worker socket of the session running the tests, whose say
        // would go to its node and not to `dir`.
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .output()
        .expect("mycelium runs")
}
