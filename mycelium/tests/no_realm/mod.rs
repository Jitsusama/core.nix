//! What the tests of what `mycelium` prints before any node is asked
//! share: the command run with no realm set and nothing inked, so a
//! help reads the same wherever the tests run.

use std::process::{Command, Stdio};

/// `mycelium` asked `words`, with no realm set and nothing inked.
pub fn mycelium(words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mycelium"));
    command
        .args(words)
        .env_remove("MYCELIUM_REALM")
        .env_remove("COLUMNS")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null());
    command
}
