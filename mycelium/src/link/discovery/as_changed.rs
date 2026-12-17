//! Cases of a links file read as it changes, ahead of the next of
//! the reads its node makes by the clock, and of what such a read
//! leaves to those.

use std::path::Path;
use std::time::Duration;

use tokio::sync::mpsc;

use super::{Dial as _, Discovery as _, Filed, Found, Named, Way};

/// How long a case waits on what it needs before failing.
const PATIENCE: Duration = Duration::from_secs(10);

/// How long a case waits on what must not come.
const QUIET: Duration = Duration::from_millis(300);

/// So long between two reads by the clock that only the first, made
/// as the file is first followed, falls within a case.
const AN_HOUR: Duration = Duration::from_secs(3600);

/// Writes `said` aside and moves it in whole as the links file in
/// `dir`, so no read finds half of it.
fn written(dir: &Path, said: &str) {
    let aside = dir.join("vias.new");
    std::fs::write(&aside, said).expect("written");
    std::fs::rename(&aside, dir.join("vias")).expect("moved in");
}

/// The links file of `dir` followed, read by the clock once in an
/// hour.
fn followed(dir: &Path) -> mpsc::UnboundedReceiver<Found<Way>> {
    Filed {
        listed: Vec::new(),
        file: Some(dir.join("vias")),
        ssh_file: None,
        every: AN_HOUR,
    }
    .found()
}

/// The next machine `found` says to dial, described, with what names
/// it, failing past [`PATIENCE`] in words that say what was waited
/// on, `awaited`.
async fn next(found: &mut mpsc::UnboundedReceiver<Found<Way>>, awaited: &str) -> (String, Named) {
    let found = tokio::time::timeout(PATIENCE, found.recv())
        .await
        .unwrap_or_else(|_| panic!("nothing was dialled in {PATIENCE:?}: {awaited}"))
        .expect("the file is followed still");
    (found.dial.describe(), found.named)
}

#[tokio::test]
async fn a_machine_added_to_the_file_is_dialled_ahead_of_the_next_read_by_the_clock() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "moorage-link:tern\n");
    let mut found = followed(dir.path());
    let (first, _) = next(&mut found, "the file's one line, as it is first read").await;

    written(dir.path(), "moorage-link:tern\nmoorage-link:osprey\n");
    let awaited = "a line added to the file an hour ahead of its next read by the clock";
    let (added, _) = next(&mut found, awaited).await;

    assert_eq!(
        (first.as_str(), added.as_str()),
        ("moorage-link tern", "moorage-link osprey"),
        "the line added is dialled as the file changes, and only it"
    );
}

#[tokio::test]
async fn a_machine_the_changed_file_still_names_is_named_afresh_ahead_of_the_clock() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "moorage-link:tern\n");
    let mut found = followed(dir.path());
    let (_, tern) = next(&mut found, "the file's one line, as it is first read").await;
    let write = tern.write();

    written(dir.path(), "# started again\nmoorage-link:tern\n");
    let afresh = tokio::time::timeout(PATIENCE, tern.afresh(write)).await;

    assert!(
        afresh.is_ok(),
        "tern's line stands in a file whose text changed, and no read in {PATIENCE:?} named \
         it afresh: a machine its provider said is stopped waits on the clock to be dialled"
    );
}

// A file written in place can be read half written, so a line is
// taken out only once two reads by the clock, a beat apart, don't
// name it. Two reads a change wakes may fall inside one write.
#[tokio::test]
async fn a_read_a_change_wakes_takes_no_line_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "moorage-link:tern\n");
    let mut found = followed(dir.path());
    let (_, tern) = next(&mut found, "the file's one line, as it is first read").await;

    written(dir.path(), "moorage-link:osprey\n");
    let (first, _) = next(&mut found, "osprey, in a file that lost tern's line").await;
    written(dir.path(), "moorage-link:osprey\nmoorage-link:skiff\n");
    let (second, _) = next(&mut found, "skiff, in a file that lacks tern's line still").await;
    let ended = tokio::time::timeout(QUIET, tern.unnamed()).await;

    assert_eq!(
        (first.as_str(), second.as_str()),
        ("moorage-link osprey", "moorage-link skiff"),
        "each change is read as it comes, so two reads found tern's line gone"
    );
    assert!(
        ended.is_err(),
        "two reads a change woke found tern's line gone and its link was ended for them: \
         only two reads by the clock take a line out"
    );
}

// A last line no newline ends may be a longer one caught part-way,
// so it is dialled only once two reads by the clock find it the
// same, which two reads a change wakes are not.
#[tokio::test]
async fn a_read_a_change_wakes_dials_no_last_line_without_its_newline() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "moorage-link:tern\n");
    let mut found = followed(dir.path());
    next(&mut found, "the file's one line, as it is first read").await;

    written(
        dir.path(),
        "moorage-link:tern\nmoorage-link:osprey\nmoorage-link:skiff",
    );
    let (first, _) = next(&mut found, "osprey, a whole line over one cut short").await;
    written(
        dir.path(),
        "moorage-link:tern\nmoorage-link:osprey\nmoorage-link:gull\nmoorage-link:skiff",
    );
    let (second, _) = next(&mut found, "gull, a whole line over the same cut one").await;
    let more = tokio::time::timeout(QUIET, found.recv()).await;

    assert_eq!(
        (first.as_str(), second.as_str()),
        ("moorage-link osprey", "moorage-link gull"),
        "each whole line added is dialled as the file changes"
    );
    let more = more.ok().flatten().map(|found| found.dial.describe());
    assert_eq!(
        more, None,
        "two reads a change woke found the last line the same with no newline, and it was \
         dialled for them: only two reads by the clock settle it"
    );
}
