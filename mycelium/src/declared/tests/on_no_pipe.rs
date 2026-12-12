//! A machine's declaring is read from a plain file alone, and what
//! stands in its place otherwise is never waited on. A file that
//! isn't there says nothing, as a link that leads nowhere does, and
//! one a link leads to is read.

use std::fs;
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
    // read. The pipe's name is taken away before they are, so a
    // reader that comes to its open later than this finds no file
    // where it would find a pipe nobody holds, and wait on it for
    // good with the join below waiting on it.
    let both = OFlags::RDWR | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let held = rustix::fs::open(&file, both, Mode::empty()).expect("both of the pipe's ends open");
    fs::remove_file(&file).expect("the pipe's name is taken away");
    drop(held);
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

// Our council 000073: the read's one arm tells a file that isn't
// there from one that can't be read by the error's kind, and no case
// held that the first says nothing. A node reads this each minute,
// so a machine that declares nothing would log at each.
#[test]
fn a_declaring_that_isnt_there_declares_nothing_and_says_no_line() {
    let folder = tempfile::tempdir().expect("a folder");
    let before = crate::lines::said().len();
    let declared = read(&folder.path().join("declared.json"));
    assert!(declared.is_none(), "nothing there declares nothing");
    assert_eq!(
        crate::lines::said()[before..],
        [] as [String; 0],
        "and the log says nothing of it"
    );
}

// Our council 000073: a machine's configuration lays its declaring
// as a link to a file kept elsewhere, and the read now judges what
// it opened, so a link is read past to the plain file it leads to.
#[test]
fn a_declaring_a_link_leads_to_is_read_as_the_file_it_leads_to() {
    let folder = tempfile::tempdir().expect("a folder");
    let kept = folder.path().join("kept.json");
    fs::write(
        &kept,
        r#"{"reach": ["internet"], "outlives": [], "costs_money": false, "taints": []}"#,
    )
    .expect("the declaring is written");
    let file = folder.path().join("declared.json");
    std::os::unix::fs::symlink(&kept, &file).expect("a link leads to it");
    let declared = read(&file).expect("a link to a plain file is read");
    assert_eq!(declared.reach, ["internet"], "as the file it leads to says");
}

// A link that leads nowhere, as a machine's configuration leaves
// one when what it led to is taken away, opens as a file that
// isn't there does. So this read declares nothing of it and says
// no line, as of no file, each time it is read; the node's own
// read of the same name for a take is what tells a name that
// stands from none.
#[test]
fn a_declaring_whose_link_leads_nowhere_declares_nothing_and_says_no_line() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("declared.json");
    std::os::unix::fs::symlink(folder.path().join("kept.json"), &file)
        .expect("a link leads nowhere");
    let before = crate::lines::said().len();
    let declared = read(&file);
    assert!(declared.is_none(), "a link to nothing declares nothing");
    assert_eq!(
        crate::lines::said()[before..],
        [] as [String; 0],
        "and the log says nothing of it"
    );
}
