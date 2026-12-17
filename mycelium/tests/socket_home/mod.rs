//! A home for a test that runs `mycelium` against a stand-in node: a
//! temporary folder of the test's own, and the path in it where the
//! stand-in answers.

use std::path::PathBuf;

/// A home with a socket's path in it.
pub fn home() -> (tempfile::TempDir, PathBuf) {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("stand-in.sock");
    (home, socket)
}
