//! A receptor's reading as a power loss may leave it: its file
//! renamed into place before its bytes reached the disk comes back
//! empty or cut short, which its node reads as no reading yet and
//! its next round writes over.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use jiff::Timestamp;

use crate::receptor::{self, Counts, Living, Record, Source, State};

/// Every process lives.
struct Lives;

impl Living for Lives {
    fn lives(&self, _: u32, _: Option<u64>) -> bool {
        true
    }
}

fn at(text: &str) -> Timestamp {
    text.parse().expect("a time")
}

fn slack() -> Record {
    Record {
        source: Source::Slack,
        realm: "work".to_owned(),
        state: State::Reading,
        since: at("2026-12-18T11:00:00Z"),
        read_at: at("2026-12-18T11:10:00Z"),
        every: 300,
        pid: 4242,
        started: Some(700),
        counts: Counts {
            hour: 2,
            today: 5,
            addressed: 1,
        },
    }
}

/// What the work realm's node holds of `folder`, serving every source.
fn judged(folder: &Path) -> BTreeMap<Source, Record> {
    let now = at("2026-12-18T11:11:00Z");
    receptor::judged(folder, "work", now, &Lives, &|_| true)
}

/// The receptors' folder of a node, with slack's file holding `bytes`.
fn left(state: &Path, bytes: &[u8]) -> std::path::PathBuf {
    let folder = receptor::folder(state);
    receptor::write(&folder, "work", slack(), &Lives).expect("written");
    fs::write(folder.join("slack.json"), bytes).expect("left");
    folder
}

#[test]
fn a_reading_left_empty_is_no_reading_yet() {
    let state = tempfile::tempdir().expect("a folder");
    let folder = left(state.path(), b"");
    assert_eq!(
        judged(&folder),
        BTreeMap::new(),
        "an empty file is read as no reading"
    );
}

#[test]
fn a_reading_left_cut_short_is_no_reading_yet() {
    let state = tempfile::tempdir().expect("a folder");
    let whole = serde_json::to_vec(&slack()).expect("json");
    let folder = left(state.path(), &whole[..whole.len() / 2]);
    assert_eq!(
        judged(&folder),
        BTreeMap::new(),
        "half a record is read as no reading"
    );
}

#[test]
fn the_next_round_writes_over_a_reading_left_empty() {
    let state = tempfile::tempdir().expect("a folder");
    let folder = left(state.path(), b"");
    receptor::write(&folder, "work", slack(), &Lives).expect("written again");
    assert_eq!(
        judged(&folder).get(&Source::Slack),
        Some(&slack()),
        "the round after an empty file stands as it was written"
    );
}
