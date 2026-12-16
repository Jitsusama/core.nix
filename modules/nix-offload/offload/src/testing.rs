//! What the unit tests share: stand-in programs they write and run, and
//! a wait for what has no event to wait on.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

/// Whether `ask` is so within five seconds, stretched by the host's
/// pace, asked every few milliseconds. It is for a lock let go: a child
/// another test forks holds copies of this process's files, and their
/// locks, until it execs, so a lock given back may read as taken for
/// that instant, and nothing says when it no longer does.
pub fn soon(ask: impl Fn() -> bool) -> bool {
    let limit = test_pace::Timed::start().allowed(Duration::from_secs(5));
    let began = Instant::now();
    loop {
        if ask() {
            return true;
        }
        if began.elapsed() >= limit {
            return false;
        }
        // Polls: a lock let go has no event to wait on.
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Write a script to run through `cp`, so no thread of this process ever
/// holds it open for writing: a test forking meanwhile would keep that
/// handle until its child execs, and a script run then is refused as busy
/// (ETXTBSY), which failed a run on 31 October and another on 9 November.
pub fn executable(path: &Path, script: &str) {
    let draft = path.with_extension("draft");
    fs::write(&draft, script).expect("writing the draft");
    let copied = Command::new("cp")
        .arg(&draft)
        .arg(path)
        .status()
        .expect("running cp");
    assert!(copied.success(), "copying {}", path.display());
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("making it executable");
}
