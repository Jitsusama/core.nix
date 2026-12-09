//! How the records of what is held are read ([`super::held`]): each
//! without waiting, through no link, and only as a plain file of a
//! bounded length.

use super::{Held, held, socket};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

/// Keeps in `dir` a hold `id` of this process's: its socket, and its
/// record followed by spaces, as JSON lets one be, until it is `long`
/// bytes, or as it is written where that is longer.
fn holds(dir: &Path, id: &str, long: usize) {
    let one = Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: dir.to_owned(),
        holder: std::process::id(),
        pid: std::process::id(),
        parked: false,
        since: "2026-11-23T13:11:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let mut record = serde_json::to_vec(&one).expect("a record");
    record.resize(record.len().max(long), b' ');
    fs::write(dir.join(format!("{id}.json")), record).expect("it is written");
    fs::write(socket(dir, id), b"").expect("its socket stands in");
}

/// The ids `held` reads in `dir`, sorted, so nothing here leans on
/// the order a folder gives its names in.
fn ids_held(dir: &Path) -> Vec<String> {
    let mut ids: Vec<String> = held(dir).into_iter().map(|one| one.id).collect();
    ids.sort();
    ids
}

// ISXEG8 39259cf3 (#713 E), round 000088: every reader of what is
// held, the node's one thread among them, waited for good on a pipe
// a held program left among the records.
#[test]
fn what_is_held_is_read_while_a_pipe_stands_among_its_records() {
    use rustix::fs::{Mode, OFlags};
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", 0);
    let pipe = dir.path().join("gh78.json");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a pipe made");
    let (told, heard) = std::sync::mpsc::channel();
    let folder = dir.path().to_owned();
    let reading = std::thread::spawn(move || {
        let _ = told.send(ids_held(&folder));
    });
    let read = heard.recv_timeout(Duration::from_secs(10));
    // A read that waits on the pipe is let go by a writer that stays
    // a while, as either kernel wants one, so this ends either way.
    let began = Instant::now();
    while !reading.is_finished() {
        assert!(
            began.elapsed() < Duration::from_secs(30),
            "a read that waits on something other than the pipe never ends"
        );
        let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let writer = rustix::fs::open(&pipe, flags, Mode::empty());
        std::thread::sleep(Duration::from_millis(10));
        drop(writer);
    }
    assert_eq!(
        read.expect("what is held is read while a pipe stands among its records"),
        ["ab12"],
        "the plain record alone"
    );
}

// Round council-20261205T185859974-000004 (F10) on #1098, and KP0L6A
// d004fbc7: a running hold whose record went past the bound left
// every list in silence.
#[test]
fn a_record_passed_over_for_its_length_is_said_once() {
    // The most bytes of a record that are read.
    const MOST: usize = 8 << 20;
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "cd34", MOST);
    holds(dir.path(), "ef56", MOST + 1);
    assert_eq!(ids_held(dir.path()), ["cd34"], "the one within the bound");
    assert_eq!(ids_held(dir.path()), ["cd34"], "and so again");
    let folder = dir.path().display().to_string();
    let said: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.contains(&folder))
        .collect();
    assert_eq!(
        said.len(),
        1,
        "one line however often it is read, and none of the record as long as the \
         bound: {said:?}"
    );
    assert!(
        said[0].contains("ef56.json") && said[0].contains("longer than"),
        "it names the record and says why: {said:?}"
    );
}

// Round 000093: what a held program leaves among the records is read
// only so far and through no link, and a record as long as the bound
// is a record still. This holds what is listed, not that the length
// is asked before the read: either refuses the longer one.
#[test]
fn a_record_is_read_through_no_link_and_only_so_long() {
    // The most bytes of a record that are read.
    const MOST: usize = 8 << 20;
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", 0);
    // One as long as a record may be, and one a byte longer: each a
    // whole record, then spaces.
    holds(dir.path(), "cd34", MOST);
    holds(dir.path(), "ef56", MOST + 1);
    // One reached only through a link, as nothing a holder writes is.
    holds(dir.path(), "gh78", 0);
    let kept = dir.path().join("gh78.kept");
    fs::rename(dir.path().join("gh78.json"), &kept).expect("it is moved");
    std::os::unix::fs::symlink(&kept, dir.path().join("gh78.json")).expect("a link made");
    assert_eq!(
        ids_held(dir.path()),
        ["ab12", "cd34"],
        "the plain records of no more than the bound: not the one a byte past it, nor \
         one behind a link"
    );
}
