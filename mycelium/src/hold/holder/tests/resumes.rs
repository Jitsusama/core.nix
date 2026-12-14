//! The resumes a holder kept in its timings, as its cases read them.
//!
//! A holder keeps each resume as a line of the file of the day it
//! ended on. A case that runs as the day turns has its holder keep on
//! one day what the case looks for on the next, so the cases read
//! every day's file the folder holds, oldest first, and none by the
//! day it is as they look.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::PATIENCE;
use crate::timings::{self, Act, Heard, Log};

/// The resumes kept in `root`'s timings, as they stand: each day's
/// file read, oldest first.
pub(super) fn resumes_now(root: &Path) -> Vec<timings::Record> {
    let mut days: Vec<PathBuf> = fs::read_dir(root.join(timings::FOLDER))
        .into_iter()
        .flatten()
        .filter_map(|day| Some(day.ok()?.path()))
        .collect();
    days.sort();
    let kept: String = days
        .iter()
        .filter_map(|day| fs::read_to_string(day).ok())
        .collect();
    kept.lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// The resumes kept in `root`'s timings, once there are at least
/// `count`; a test whose holder has ended checks there are no more.
pub(super) async fn resumes_kept(root: &Path, count: usize) -> Vec<timings::Record> {
    let mut look = tokio::time::interval(Duration::from_millis(20));
    tokio::time::timeout(PATIENCE, async {
        loop {
            let kept = resumes_now(root);
            if kept.len() >= count {
                return kept;
            }
            look.tick().await;
        }
    })
    .await
    .unwrap_or_else(|_| {
        let folder = root.join(timings::FOLDER);
        panic!("{count} resumes were never kept in {}", folder.display())
    })
}

// A case whose holder kept a resume before midnight and one after
// reads both, the earlier day's first, whatever day it is as it
// looks: read by the day's own file alone, what was kept the day
// before would be missed, and the case would fail by the clock.
#[test]
fn resumes_kept_on_two_days_are_read_as_one_oldest_first() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let log = Log::at(root.path().join(timings::FOLDER));
    let resume = |session: &str| {
        let ended = (jiff::Timestamp::UNIX_EPOCH, Duration::from_millis(7));
        Heard::default().record((Act::Resume, session), ("skiff", None), ended)
    };
    let (before, after) = (resume("01a1-ab"), resume("01a1-cd"));
    let day = |said: &str| said.parse::<jiff::civil::Date>().expect("a day");
    log.keep(&after, day("2001-01-02"))
        .expect("the later day's is kept");
    log.keep(&before, day("2001-01-01"))
        .expect("the earlier day's is kept");
    assert_eq!(
        resumes_now(root.path()),
        [before, after],
        "wanted: both days' resumes, the earlier day's first"
    );
}
