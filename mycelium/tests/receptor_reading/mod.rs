//! What the tests of what a reading receptor says of its changes
//! share: its say with its standing words, and what a say refused as a
//! wrong ask printed.

use std::path::Path;
use std::process::Output;

use crate::receptor_say::say;

/// `source`'s receptor saying it reads, with `more` after its standing
/// words.
pub fn reading(dir: &Path, source: &str, more: &[&str]) -> Output {
    let pid = std::process::id().to_string();
    let standing = [
        source, "--state", "reading", "--every", "300", "--pid", &pid,
    ];
    let words: Vec<&str> = standing
        .iter()
        .copied()
        .chain(more.iter().copied())
        .collect();
    say(dir, &words)
}

/// What `said` printed as it failed, where it ended 64, as a wrong ask
/// does; panics where it ended any other way.
pub fn refusal(said: &Output, what: &str) -> String {
    let words = String::from_utf8_lossy(&said.stderr).into_owned();
    assert_eq!(
        said.status.code(),
        Some(64),
        "{what} wasn't refused as a wrong ask: {words}"
    );
    words
}
