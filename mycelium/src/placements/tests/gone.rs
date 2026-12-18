//! Cases of what goes from a log's folder as a day's file is first
//! written, and of what the node's log says of each file that goes.

use std::fs;
use std::path::{Path, PathBuf};

use super::named::{realm, weighed};
use crate::placement::tests::needing;
use crate::placements::Log;

/// The day each case here keeps a start under.
const DAY: jiff::civil::Date = jiff::civil::date(2026, 11, 16);

/// The name of a day's file from four weeks before [`DAY`].
const OLD: &str = "2026-10-19.jsonl";

/// A folder of placements, empty, under `folder`.
fn placements(folder: &Path) -> PathBuf {
    let kept = folder.join("placements");
    fs::create_dir_all(&kept).expect("the placements' folder made");
    kept
}

/// Keeps one start under [`DAY`] in `kept`, the first line its log
/// keeps.
fn keep_a_start(kept: &Path) {
    let start = weighed(needing(Vec::new()), true, realm());
    Log::at(kept.to_path_buf())
        .keep(&start, DAY)
        .expect("the start kept");
}

#[test]
fn a_folder_named_as_an_old_day_stays() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let kept = placements(folder.path());
    fs::create_dir(kept.join(OLD)).expect("a folder named as a day");
    keep_a_start(&kept);
    assert!(
        kept.join(OLD).is_dir(),
        "a folder named as a day four weeks back stays where it is"
    );
}

#[test]
fn a_day_that_goes_is_said_with_the_bytes_it_held() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let kept = placements(folder.path());
    let old = kept.join(OLD);
    fs::write(&old, "a line\n").expect("an old day's file");
    keep_a_start(&kept);
    assert_eq!(
        crate::lines::said_holding(OLD),
        [format!("{} was let go, 7 bytes", old.display())],
        "the log says the one day that went, once, and the 7 bytes it held"
    );
}

#[test]
fn a_link_named_as_an_old_day_stays_and_nothing_is_said_of_it() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let kept = placements(folder.path());
    let elsewhere = folder.path().join("elsewhere.jsonl");
    fs::write(&elsewhere, "a line\n").expect("a file outside the folder");
    std::os::unix::fs::symlink(&elsewhere, kept.join(OLD)).expect("a link named as a day");
    keep_a_start(&kept);
    let link = fs::symlink_metadata(kept.join(OLD)).map(|found| found.is_symlink());
    assert!(
        matches!(link, Ok(true)),
        "a link named as a day four weeks back stays a link in the folder: {link:?}"
    );
    let said = crate::lines::said_holding(OLD);
    assert!(
        said.is_empty(),
        "the log says nothing of the link, since only a plain file goes: {said:?}"
    );
}
