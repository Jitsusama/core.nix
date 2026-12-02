//! `mycelium holds <id>` and `mycelium holds <id> attach` asked of a
//! hold that has ended, its outcome kept beside where its record was:
//! each fails as before, saying how it ended and the last its program
//! showed, so a hold that died as it started says why.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// `mycelium holds` with `args`, its home `home`.
fn holds(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "holds"])
        .args(args)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs")
}

#[test]
fn a_hold_that_ended_says_how_and_what_it_showed_last() {
    let home = tempfile::tempdir().expect("a home");
    let held = home.path().join("r").join("mycelium").join("work.held");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the held folder");
    let outcome = serde_json::json!({
        "id": "gone1",
        "command": ["pi"],
        "since": "2026-12-01T19:00:00Z",
        "at": "2026-12-01T19:00:01Z",
        "code": 127,
        "tail": ["starting", "sh: pi: command not found"],
    });
    fs::write(held.join("gone1.ended"), outcome.to_string()).expect("its outcome");
    for asked in [&["gone1"][..], &["gone1", "attach"][..]] {
        let ran = holds(home.path(), asked);
        let stderr = String::from_utf8_lossy(&ran.stderr);
        assert_eq!(ran.status.code(), Some(1), "{asked:?} fails: {stderr}");
        assert!(
            stderr.contains("nothing is held as gone1: it exited 127 at 2026-12-01T19:00:01Z")
                && stderr.contains("\n  starting\n  sh: pi: command not found"),
            "{asked:?} says how it ended and its last words: {stderr}"
        );
    }
    let ran = holds(home.path(), &["never1"]);
    assert!(
        String::from_utf8_lossy(&ran.stderr)
            .contains("nothing is held as never1; `mycelium holds` lists what is"),
        "one never held here is said as before"
    );
}
