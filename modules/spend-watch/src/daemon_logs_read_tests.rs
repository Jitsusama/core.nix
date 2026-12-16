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

// The collection bears no stamp of when the logs were last read whole:
// it is written only when its text differs, and the stamp had it
// written again at every whole pass, the idle ones too, waking each
// reader of the file. Its reader takes the status's.
#[test]
fn a_pass_stamps_no_read_of_the_logs_in_its_collection() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let mut kept = Kept::default();
    read_kept(&mut kept, Some(0), NOW - 90.0);
    passed(dir.path(), kept);
    assert_eq!(
        file_written(dir.path(), "collection.json").get("logsReadAt"),
        None,
        "a pass stamped its collection with when the logs were last read whole"
    );
    assert_eq!(
        file_written(dir.path(), "status.json").get("logsReadAt"),
        Some(&json!("2026-10-14T14:28:30Z")),
        "the status didn't say what the collection no longer does"
    );
}

/// A link at `at` that leads to itself: nothing can list it or look
/// through it, whoever runs the test, where a folder barred by its
/// mode opens to root.
fn looped(at: &std::path::Path) {
    let name = at.file_name().expect("the link has a name");
    std::os::unix::fs::symlink(name, at).expect("the link is made");
}

/// A log at `at` holding a session's header and nothing more.
fn log_at(at: &std::path::Path) {
    let header = r#"{"type":"session","id":"s1","timestamp":"2026-10-14T10:00:00Z","cwd":"/x"}"#;
    std::fs::write(at, format!("{header}\n")).expect("the log is written");
}

// A project's folder the walk can't list may hold a session's log, and
// so may a log the read can't look at: each is passed over and counted,
// so the read is not whole and the last whole one's instant stands.
// Taken as holding nothing, a watch out of file handles or refused its
// folders said every log read, and its reader took each session there
// as having spent nothing. A file among the projects, and a log gone
// since the walk, hold nothing to read and are not counted.
#[test]
fn a_folder_that_cant_be_listed_and_a_log_that_cant_be_looked_at_are_passed_over() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let config = config_at(dir.path(), Value::Null);
    let sessions = dir.path().join("sessions");
    let project = sessions.join("project");
    std::fs::create_dir_all(&project).expect("the project's folder is made");
    log_at(&project.join("2026_a.jsonl"));
    std::fs::write(sessions.join("note.txt"), "x").expect("a file among the projects");
    let gone = project.join("2026_gone.jsonl");
    std::os::unix::fs::symlink("nowhere", &gone).expect("a log that leads nowhere");
    let history = History::memory();
    let mut kept = Kept::default();
    // One walker through every read, as the loop's: what one walk
    // couldn't list is not held against the next.
    let mut walks = Walks::default();
    let mut read = |now: f64| {
        read_stamped(&history, &config, &mut walks, None, &mut kept, || now);
        (kept.logs_unread, kept.logs_read)
    };
    assert_eq!(
        read(NOW),
        (Some(0), Some(NOW)),
        "a file among the projects, or a log gone since the walk, was counted as passed over"
    );
    let barred = sessions.join("barred");
    looped(&barred);
    assert_eq!(
        read(NOW + 30.0),
        (Some(1), Some(NOW)),
        "a read whose walk couldn't list a project's folder was said whole"
    );
    let unseen = project.join("2026_b.jsonl");
    looped(&unseen);
    assert_eq!(
        read(NOW + 60.0),
        (Some(2), Some(NOW)),
        "a read that couldn't look at a log wasn't counted with the folder unlisted"
    );
    std::fs::remove_file(&barred).expect("the folder's link is removed");
    std::fs::remove_file(&unseen).expect("the log's link is removed");
    assert_eq!(
        read(NOW + 90.0),
        (Some(0), Some(NOW + 90.0)),
        "a whole read after the folder and the log were mended didn't take its place"
    );
}

// An agents' pattern's folder that can't be listed, and another
// machine's sessions brought here that can't be, are each a folder
// passed over. This machine's own sessions that can't be listed are
// the read itself: it says no count at all, and the last whole read's
// instant stands.
#[test]
fn the_walk_of_every_root_counts_what_it_cant_list() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let mut config = config_at(dir.path(), Value::Null);
    let sessions = dir.path().join("sessions");
    std::fs::create_dir_all(sessions.join("project")).expect("the project's folder is made");
    let run = dir.path().join("runs/r1");
    std::fs::create_dir_all(&run).expect("a run's folder is made");
    let pattern = format!("{}/runs/*/logs/*.jsonl", dir.path().display());
    let rooted = format!("{}/held/*/*.jsonl", dir.path().display());
    config.agents = serde_json::from_value(json!([
        {"pattern": pattern, "kind": "council"},
        {"pattern": rooted, "kind": "fleet"},
    ]))
    .expect("the agents' patterns read");
    let brought = dir.path().join("brought");
    config.machines = serde_json::from_value(json!([{"name": "other", "sessions": brought}]))
        .expect("the brought machine reads");
    let history = History::memory();
    let mut kept = Kept::default();
    let mut walks = Walks::default();
    let mut read = |now: f64| {
        read_stamped(&history, &config, &mut walks, None, &mut kept, || now);
        (kept.logs_unread, kept.logs_read)
    };
    assert_eq!(
        read(NOW),
        (Some(0), Some(NOW)),
        "a run with no logs' folder, a pattern with no root, or a machine with nothing \
         brought, was counted"
    );
    looped(&run.join("logs"));
    assert_eq!(
        read(NOW + 30.0),
        (Some(1), Some(NOW)),
        "a read whose walk couldn't list an agents' folder was said whole"
    );
    looped(&brought);
    assert_eq!(
        read(NOW + 60.0),
        (Some(2), Some(NOW)),
        "another machine's sessions that couldn't be listed weren't counted as a folder"
    );
    looped(&dir.path().join("held"));
    assert_eq!(
        read(NOW + 75.0),
        (Some(3), Some(NOW)),
        "a pattern whose root couldn't be reached wasn't counted as a folder"
    );
    std::fs::rename(&sessions, dir.path().join("aside")).expect("the sessions are set aside");
    looped(&sessions);
    assert_eq!(
        read(NOW + 90.0),
        (None, Some(NOW)),
        "a read that couldn't list this machine's own sessions said a count, or was whole"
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
    // Each key is said by what the loop kept of it alone: a whole read
    // says none passed over, a first read that wasn't whole says its
    // count with no instant, and a read that was no read leaves the
    // count out under the last whole one's instant.
    let keys = |read: Option<f64>, unread: Option<u64>| {
        let said = written(read, unread);
        (
            said.get("logsReadAt").cloned(),
            said.get("logsUnread").cloned(),
        )
    };
    let instant = Some(json!("2026-10-14T14:28:30Z"));
    assert_eq!(
        keys(Some(NOW - 90.0), Some(0)),
        (instant.clone(), Some(json!(0))),
        "a whole read's status didn't say it passed over none"
    );
    assert_eq!(
        keys(None, Some(1)),
        (None, Some(json!(1))),
        "a first read that wasn't whole said an instant, or left out its count"
    );
    assert_eq!(
        keys(Some(NOW - 90.0), None),
        (instant, None),
        "a read that was no read said a count, or let go the last whole one's instant"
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
    // A read that was no read lets go a stamp ahead of its clock too.
    kept.logs_read = Some(NOW + 3600.0);
    read_kept(&mut kept, None, NOW);
    assert_eq!(
        (kept.logs_read, kept.logs_unread),
        (None, None),
        "a stamp an hour ahead of the clock stood through a read that was no read"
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
