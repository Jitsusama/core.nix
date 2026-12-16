//! A pass says in the status and the collection when the logs were last
//! read whole.

use super::rent_tests::{Quiet, config_at, file_written};
use super::{Steps, Told, pass, read_kept, read_stamped, said_again};
use crate::history::History;
use crate::ingest::Walks;
use crate::interface::Hub;
use crate::picture::Kept;
use crate::status::Writer;
use serde_json::{Value, json};
use std::os::unix::fs::MetadataExt;

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

/// Runs a pass over an empty history under `dir`, with what the loop
/// `kept` of its reads of the logs, for a case to read what it wrote.
fn passed(dir: &std::path::Path, mut kept: Kept) {
    let config = config_at(dir, Value::Null);
    let (mut writer, mut desk, hub) = (Writer::new(), Quiet, Hub::new(0));
    let told = Told {
        writer: &mut writer,
        desk: &mut desk,
        hub: &hub,
    };
    let steps = &mut Steps::begun();
    pass(&History::memory(), &config, told, &mut kept, NOW, steps).expect("the pass ends");
}

// A pass writes, as `logsReadAt`, when the last whole read of the logs
// began, as the loop kept it: an instant a reader can hold a session's
// start against. With none kept yet the key is left out, so a reader
// never takes a watch that has read nothing whole for one that has.
#[test]
fn a_pass_says_when_the_logs_were_last_read_whole() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let written = |read: Option<f64>| -> Option<Value> {
        let mut kept = Kept::default();
        if let Some(at) = read {
            read_kept(&mut kept, Some(0), at);
        }
        passed(dir.path(), kept);
        file_written(dir.path(), "collection.json")
            .get("logsReadAt")
            .cloned()
    };
    assert_eq!(
        written(None),
        None,
        "a pass with no whole read of the logs behind it said when one was"
    );
    assert_eq!(
        written(Some(NOW - 90.0)),
        Some(json!("2026-10-14T14:28:30Z")),
        "a pass didn't say when the last whole read of the logs began, as an instant"
    );
}

// The status says it too, at its top: the status is written at every
// pass anyway, beside the heartbeat, where the collection is written
// only when its text differs, and a stamp of the pass in it had it
// written again every pass, the idle ones too, waking each reader of
// the file. With no whole read kept the status leaves the key out. It
// says beside it how many logs the last read passed over, so a reader
// sees why an old instant stands.
#[test]
fn a_pass_says_in_its_status_when_the_logs_were_last_read_whole() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let written = |read: Option<f64>, unread: Option<u64>| -> Value {
        let mut kept = Kept::default();
        kept.logs_read = read;
        kept.logs_unread = unread;
        passed(dir.path(), kept);
        file_written(dir.path(), "status.json")
    };
    let none = written(None, None);
    assert_eq!(
        (none.get("logsReadAt"), none.get("logsUnread")),
        (None, None),
        "a status with no read of the logs behind it said when one was whole, or what it missed"
    );
    let passed_over = written(Some(NOW - 90.0), Some(2));
    assert_eq!(
        passed_over.get("logsReadAt"),
        Some(&json!("2026-10-14T14:28:30Z")),
        "a status didn't say when the last whole read of the logs began, as an instant"
    );
    assert_eq!(
        passed_over.get("logsUnread"),
        Some(&json!(2)),
        "a status didn't say how many logs the last read passed over"
    );
}

// A beat says the status again between passes, under a new heartbeat:
// it carries both keys as the pass said them, so a reader that takes
// the newest status never finds the instant gone between two passes.
#[test]
fn a_beat_carries_when_the_logs_were_last_read_whole() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let mut status = crate::status::held(NOW);
    status.logs_read_at = Some("2026-10-14T14:28:30Z".into());
    status.logs_unread = Some(2);
    let runtime = dir.path().join("runtime");
    said_again(&runtime.join("status.json"), &mut status, NOW + 30.0);
    let said = file_written(dir.path(), "status.json");
    assert_eq!(
        (
            said.get("heartbeat"),
            said.get("logsReadAt"),
            said.get("logsUnread")
        ),
        (
            Some(&json!(NOW + 30.0)),
            Some(&json!("2026-10-14T14:28:30Z")),
            Some(&json!(2))
        ),
        "a beat didn't carry when the logs were last read whole and what the last read missed"
    );
}

// A stamp kept while the clock ran ahead, the clock since set right,
// stood ahead of the clock for as long as reads then passed over a
// log: a session begun in that stretch began before the stamp, though
// no read had seen it. A read lets go a stamp later than its own
// clock, whole or not; one not ahead stands as before.
#[test]
fn a_stamp_ahead_of_the_clock_is_let_go_by_a_read_that_is_not_whole() {
    let mut kept = Kept::default();
    kept.logs_read = Some(NOW + 3600.0);
    read_kept(&mut kept, Some(1), NOW);
    assert_eq!(
        kept.logs_read, None,
        "a stamp an hour ahead of the clock stood through a read that wasn't whole"
    );
    kept.logs_read = Some(NOW - 60.0);
    read_kept(&mut kept, Some(1), NOW);
    assert_eq!(
        kept.logs_read,
        Some(NOW - 60.0),
        "a stamp behind the clock didn't stand through a read that wasn't whole"
    );
    read_kept(&mut kept, None, NOW);
    assert_eq!(
        (kept.logs_read, kept.logs_unread),
        (Some(NOW - 60.0), None),
        "a read that failed whole took the last whole read's place, or said what it passed over"
    );
}

// The clock is read before the walk and by the one function that walks
// and stamps: a log made as the clock is read is in the walk that
// follows, so the instant kept never vouches for a log its read didn't
// go to. Read after the walk, the clock here would find the log unread.
#[test]
fn the_clock_is_read_before_the_logs_it_stamps() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let project = dir.path().join("sessions/project");
    std::fs::create_dir_all(&project).expect("the project's folder is made");
    let history = History::memory();
    let mut kept = Kept::default();
    let log = project.join("2026_a.jsonl");
    let clock = || {
        let header =
            r#"{"type":"session","id":"s1","timestamp":"2026-10-14T10:00:00Z","cwd":"/x"}"#;
        std::fs::write(&log, format!("{header}\n")).expect("the log is written");
        NOW
    };
    read_stamped(
        &history,
        &config,
        &mut Walks::default(),
        None,
        &mut kept,
        clock,
    );
    let made = std::fs::metadata(&log).expect("the log is there");
    let read_to = history
        .file(&log.to_string_lossy(), &made.ino().to_string())
        .map(|(offset, _)| offset);
    assert_eq!(
        read_to,
        Some(made.len()),
        "a log made as the clock was read went unread by the walk that the clock stamps"
    );
    assert_eq!(
        (kept.logs_read, kept.logs_unread),
        (Some(NOW), Some(0)),
        "a whole read wasn't stamped by the clock read before it"
    );
}

// A read that passes over a log it can't read is not whole, and leaves
// standing when the last whole one began: a session whose log went
// unread must not be vouched for by the pass that missed it. A folder
// named as a log can't be read as one, whoever runs the test; it holds
// a file, since a file system that keeps a small folder's size at
// nothing would give an empty one the look of a log with nothing new.
#[test]
fn a_read_that_passes_over_a_log_leaves_the_last_whole_read_standing() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let project = dir.path().join("sessions/project");
    std::fs::create_dir_all(&project).expect("the project's folder is made");
    let header = r#"{"type":"session","id":"s1","timestamp":"2026-10-14T10:00:00Z","cwd":"/x"}"#;
    std::fs::write(project.join("2026_a.jsonl"), format!("{header}\n"))
        .expect("the log is written");
    let history = History::memory();
    let mut kept = Kept::default();
    let mut read = |now: f64| {
        let walks = &mut Walks::default();
        read_stamped(&history, &config, walks, None, &mut kept, || now);
        (kept.logs_unread, kept.logs_read)
    };
    assert_eq!(
        read(NOW),
        (Some(0), Some(NOW)),
        "a read of logs that all read wasn't whole, or its beginning wasn't kept"
    );
    let broken = project.join("2026_b.jsonl");
    std::fs::create_dir_all(&broken).expect("the folder named as a log is made");
    std::fs::write(broken.join("held"), "x").expect("the folder is given a file");
    assert_eq!(
        read(NOW + 30.0),
        (Some(1), Some(NOW)),
        "a read that passed over a log was said whole, or took the last whole read's place"
    );
    std::fs::remove_dir_all(&broken).expect("the folder named as a log is removed");
    assert_eq!(
        read(NOW + 60.0),
        (Some(0), Some(NOW + 60.0)),
        "a whole read after one that wasn't didn't take its place"
    );
}
