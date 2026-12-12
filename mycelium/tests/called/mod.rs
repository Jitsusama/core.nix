//! The call a refusal names, run as its asker would run it.
//!
//! A refusal ends with the call that works from where its asker
//! stands, in backticks (the lead's rule of 11 December 2026). A case
//! that only reads those words holds their spelling; these run them:
//! handed to a shell letter for letter, with what the refused ask was
//! given of its environment, so a call that would be refused the same
//! way, or asks another node, fails the case that names it.

use std::process::{Command, Output, Stdio};

/// The call `said` ends by naming: the last it writes in backticks.
///
/// # Panics
///
/// Where it names none, or a backtick is left open.
pub fn named(said: &str) -> &str {
    let parts: Vec<&str> = said.split('`').collect();
    let [.., call, _] = parts.as_slice() else {
        panic!("it names no call in backticks: {said}");
    };
    assert!(parts.len() % 2 == 1, "a backtick is left open: {said}");
    call
}

/// What the call `said` names did, run by a shell as it is written,
/// with each variable `asked`, the ask that was refused, was given or
/// denied, and with this build first on its search path, so the
/// `mycelium` it names is the one that refused.
pub fn called(said: &str, asked: &Command) -> Output {
    let mut shell = Command::new("sh");
    shell.args(["-c", named(said)]);
    for (name, value) in asked.get_envs() {
        match value {
            Some(value) => shell.env(name, value),
            None => shell.env_remove(name),
        };
    }
    let build = std::path::Path::new(env!("CARGO_BIN_EXE_mycelium"));
    let found = (asked.get_envs())
        .find_map(|(name, value)| (name == "PATH").then_some(value).flatten())
        .map(std::ffi::OsStr::to_owned)
        .or_else(|| std::env::var_os("PATH"))
        .unwrap_or_default();
    let path = std::env::join_paths(
        (build.parent().map(std::path::Path::to_path_buf).into_iter())
            .chain(std::env::split_paths(&found)),
    )
    .expect("a search path");
    shell
        .env("PATH", path)
        .stdin(Stdio::null())
        .output()
        .expect("a shell runs the call")
}
