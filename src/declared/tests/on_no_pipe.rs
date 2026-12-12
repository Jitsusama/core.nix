//! A machine's declaring is read from a plain file alone, and what
//! stands in its place otherwise is never waited on.

use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use rustix::fs::{Mode, OFlags};

use super::super::read;

/// Longer than reading a small file takes, so a case fails rather
/// than hangs.
const PATIENCE: Duration = Duration::from_secs(10);

// A node reads what its machine declares in place, on the one
// thread that serves it, as it measures its machine each minute and
// at a dozen asks beside. Until 12 December 2026 that read opened
// whatever stood at the path and waited on it: a pipe laid there
// held the whole node until something wrote its other end, which a
// test of the node's own met by its own pipe (87 runs of 6305 on a
// machine kept busy).
#[test]
fn a_pipe_where_a_machines_declaring_is_read_declares_nothing_and_is_never_waited_on() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("declared.json");
    let made = Command::new("mkfifo")
        .arg(&file)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "mkfifo made no pipe: {made}");
    // Read apart, so a pipe waited on fails the case rather than
    // hanging it; the lines are that thread's own.
    let (says, heard) = mpsc::channel();
    let reading = std::thread::spawn({
        let file = file.clone();
        move || says.send((read(&file).is_some(), crate::lines::said()))
    });
    let came = heard.recv_timeout(PATIENCE);
    // A reader that did wait is let go, the case failed or not: both
    // ends opened at once wait on nobody, and let go they end its
    // read.
    let both = OFlags::RDWR | OFlags::NONBLOCK | OFlags::CLOEXEC;
    drop(rustix::fs::open(&file, both, Mode::empty()).expect("both of the pipe's ends open"));
    let sent = reading.join().expect("the reading's run");
    sent.expect("the case hears the reading");

    let (declared, said) = came.expect("a pipe is never waited on");
    assert!(!declared, "a pipe declares nothing");
    let told = format!(
        "what {} declares can't be read: it isn't a plain file",
        file.display()
    );
    assert_eq!(said, [told], "and the log says what stands there");
}
