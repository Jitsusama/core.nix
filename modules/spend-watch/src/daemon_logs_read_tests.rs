//! A pass says in the collection when the logs were last read whole.

use super::rent_tests::{Quiet, config_at, file_written};
use super::{Steps, Told, pass, read_logs, read_whole};
use crate::history::History;
use crate::ingest::Walks;
use crate::interface::Hub;
use crate::picture::Kept;
use crate::status::Writer;
use serde_json::{Value, json};

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

// A pass writes, as `logsReadAt`, when the last whole read of the logs
// began, as the loop kept it: an instant a reader can hold a session's
// start against. With none kept yet the key is left out, so a reader
// never takes a watch that has read nothing whole for one that has.
#[test]
fn a_pass_says_when_the_logs_were_last_read_whole() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let written = |read: Option<f64>| -> Option<Value> {
        let config = config_at(dir.path(), Value::Null);
        let (mut writer, mut desk, hub) = (Writer::new(), Quiet, Hub::new(0));
        let told = Told {
            writer: &mut writer,
            desk: &mut desk,
            hub: &hub,
        };
        let mut kept = Kept::default();
        if let Some(at) = read {
            read_whole(&mut kept, true, at);
        }
        pass(
            &History::memory(),
            &config,
            told,
            &mut kept,
            NOW,
            &mut Steps::begun(),
        )
        .expect("the pass ends");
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

// A read that passes over a log it can't read is not whole, and leaves
// standing when the last whole one began: a session whose log went
// unread must not be vouched for by the pass that missed it. A folder
// named as a log can't be read as one, whoever runs the test.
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
        let whole = read_logs(&history, &config, &mut Walks::default(), None, now);
        read_whole(&mut kept, whole, now);
        (whole, kept.logs_read)
    };
    assert_eq!(
        read(NOW),
        (true, Some(NOW)),
        "a read of logs that all read wasn't whole, or its beginning wasn't kept"
    );
    let broken = project.join("2026_b.jsonl");
    std::fs::create_dir_all(&broken).expect("the folder named as a log is made");
    assert_eq!(
        read(NOW + 30.0),
        (false, Some(NOW)),
        "a read that passed over a log was said whole, or took the last whole read's place"
    );
    std::fs::remove_dir(&broken).expect("the folder named as a log is removed");
    assert_eq!(
        read(NOW + 60.0),
        (true, Some(NOW + 60.0)),
        "a whole read after one that wasn't didn't take its place"
    );
}
