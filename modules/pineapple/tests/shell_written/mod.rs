//! A stand-in program for a test, written so no test finds it busy.
//!
//! A test that wrote its own stand-in held it open to write for a
//! moment. Tests run on threads of one process, so a test beside it
//! that started a program in that moment carried the hold into its
//! child until the child ran its own program, and running the stand-in
//! meanwhile was refused as a text file busy. It failed a look's test
//! so on 6 and 7 December 2026. So each test binary names this file,
//! the crate's unit tests among them, and a shell writes every
//! stand-in: the hold is the shell's alone, and is let go before the
//! shell ends.

use std::path::Path;
use std::process::Command;

/// Writes `script` as the program `path`, which anyone may run, by a
/// shell's hand. The script goes to the shell as an argument and never
/// through its parser, so it is written byte for byte.
pub fn program(path: &Path, script: &str) {
    let written = Command::new("/bin/sh")
        .args(["-c", r#"printf %s "$1" > "$0" && chmod 755 "$0""#])
        .arg(path)
        .arg(script)
        .output()
        .expect("a shell runs");
    assert!(
        written.status.success(),
        "the stand-in {} wasn't written, {}: {}",
        path.display(),
        written.status,
        String::from_utf8_lossy(&written.stderr).trim()
    );
}
