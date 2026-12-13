//! The tests of the name the record of a stop's machines is read
//! back under. A build after this one keeps it under a later name,
//! `starts.stopped.machines`. This one reads that where it stands
//! and the name it writes itself where it doesn't; it writes that
//! one alone and takes the later away as it does, so a node from
//! before this build, started again on the same state folder,
//! reads what this one kept. The log names a file of the two that
//! couldn't be read, and a later one that couldn't be taken away.

use super::*;

/// The name a build after this one keeps the record under.
const LATER: &str = "starts.stopped.machines";

/// What the log's line of a record that couldn't be read says
/// after naming whose stop it is of and before why.
const UNREAD: &str = "couldn't be read, so its resume lets none of them go, and each is asked \
                      as one never reached: ";

/// What a state folder under `dir` holds beside its stop's mark
/// that is named after the mark, in the order of their names: the
/// record of the machines the stop reached, under each name it
/// stands under.
fn kept_beside(dir: &Path) -> Vec<PathBuf> {
    let state = fs::read_dir(dir.join("state")).expect("the state folder is read");
    let mut kept: Vec<PathBuf> = state
        .flatten()
        .map(|file| file.path())
        .filter(|file| file.file_stem() == Some("starts.stopped".as_ref()))
        .collect();
    kept.sort();
    kept
}

/// A node on `dir` whose stop reached wren, left with no link, and
/// the one file it keeps that in, which holds the stop and wren as
/// its own to let go. The node is handed back so it stands until
/// its case ends: with no link it asks nothing and writes nothing.
async fn stopped_before(dir: &Path) -> (Shared<Memory>, PathBuf) {
    let before = works_here(dir);
    let mut link = carried(&before, &carries()).await;
    let stopped = starts(&persons(&before), "stop").await;
    assert_eq!(stopped, stand(true), "the node before stops its starts");
    stopped_with_ours(&mut link, 0).await;
    drop(link);
    let kept = kept_beside(dir);
    let [file] = kept.as_slice() else {
        panic!("the node before keeps what its stop reached in one file: {kept:?}")
    };
    let lines = fs::read_to_string(file).expect("its record is read");
    assert_eq!(lines, "stop\nours wren\n", "what the node before kept");
    (before, file.clone())
}

/// Heron, as the list names a machine a record holds that no link
/// reaches.
fn heron_unreached() -> Value {
    json!([{"machine": "heron", "stands": "untold", "ended": "unreached"}])
}

// A node of a later build keeps the record under the later name
// alone. One of this build started after it, as a build rolled
// back is, reads it there: read under the name it writes alone, it
// would find no record, and the person's resume would let wren go
// nowhere.
#[tokio::test]
async fn a_record_kept_under_the_later_name_alone_is_read_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_before, earlier) = stopped_before(dir.path()).await;
    fs::rename(&earlier, earlier.with_file_name(LATER)).expect("kept as a later build keeps it");
    let shared = works_here(dir.path());
    lists(&persons(&shared), &wren_ended("untold", "unreached")).await;
}

// Both names stand where a later build wrote its own and this one's
// was never taken away. The later is the newer, so it is the one
// read: here it holds heron and the other wren.
#[tokio::test]
async fn the_later_name_is_read_where_both_stand() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_before, earlier) = stopped_before(dir.path()).await;
    fs::write(earlier.with_file_name(LATER), "stop\nours heron\n").expect("the later is kept");
    let shared = works_here(dir.path());
    lists(&persons(&shared), &heron_unreached()).await;
}

// What this build writes it writes under its own name, and takes
// the later away: left there, the later would be read at the next
// start in place of what was written since. The resume here keeps
// wren, which no link reaches to let go, and no stop.
#[tokio::test]
async fn a_word_kept_is_written_under_this_builds_name_and_the_later_taken_away() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_before, earlier) = stopped_before(dir.path()).await;
    fs::rename(&earlier, earlier.with_file_name(LATER)).expect("kept as a later build keeps it");
    let shared = works_here(dir.path());
    let resumed = starts(&persons(&shared), "resume").await;
    assert_eq!(resumed, stand(false), "the resume is done and answered");
    let kept = kept_beside(dir.path());
    assert_eq!(
        kept,
        std::slice::from_ref(&earlier),
        "the record stands under the name this build writes, and no other"
    );
    let lines = fs::read_to_string(&earlier).expect("its record is read");
    assert_eq!(lines, "ours wren\n", "what the resume left to keep");
}

// A record with nothing left to keep is taken away under both
// names: the later, left standing, would be read at the next start
// as the record of a stop the person has resumed.
#[tokio::test]
async fn a_record_with_nothing_left_to_keep_is_taken_away_under_both_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_before, earlier) = stopped_before(dir.path()).await;
    fs::write(earlier.with_file_name(LATER), "stop\n").expect("the later is kept");
    let shared = works_here(dir.path());
    let resumed = starts(&persons(&shared), "resume").await;
    assert_eq!(resumed, stand(false), "the resume is done and answered");
    let kept = kept_beside(dir.path());
    assert!(
        kept.is_empty(),
        "nothing is kept under either name: {kept:?}"
    );
}

// A record under the later name that can't be read is read as none,
// whatever the other name holds: that one is older, and a resume by
// it could let go a machine the person has since stopped by name.
// So the list names no machine, and the log says once that the
// record couldn't be read, naming the file that couldn't: at the
// person's next word, which is where each machine is asked, and not
// again at the one after.
#[tokio::test]
async fn a_later_name_that_cant_be_read_is_read_as_no_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_before, earlier) = stopped_before(dir.path()).await;
    let later = earlier.with_file_name(LATER);
    fs::create_dir(&later).expect("a folder where the later would be");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    lists_none(&person, true).await;
    for word in 1..=2 {
        let resumed = starts(&person, "resume").await;
        assert_eq!(resumed, stand(false), "resume {word} is done and answered");
    }
    said_unread_once(&later);
}

/// Holds that the log said once that the record couldn't be read,
/// ending on the file that couldn't, `unread`, and why: a folder
/// stands where a file is read.
fn said_unread_once(unread: &Path) {
    let mut said = crate::lines::said();
    said.retain(|line| line.contains(UNREAD));
    let [line] = said.as_slice() else {
        panic!("the log says once that the record couldn't be read: {said:?}")
    };
    let ends = format!("{}: Is a directory (os error 21)", unread.display());
    assert!(
        line.ends_with(&ends),
        "the line ends on the file that couldn't be read and why, {ends:?}: {line}"
    );
}

// The log names the file under this build's own name too where
// that is the one that couldn't be read: two names are read now,
// and a line that names neither leaves the person to guess which.
#[tokio::test]
async fn a_record_under_this_builds_name_that_cant_be_read_is_named_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_before, earlier) = stopped_before(dir.path()).await;
    fs::remove_file(&earlier).expect("the record is taken away");
    fs::create_dir(&earlier).expect("a folder where the record would be");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    lists_none(&person, true).await;
    let resumed = starts(&person, "resume").await;
    assert_eq!(resumed, stand(false), "the resume is done and answered");
    said_unread_once(&earlier);
}

// A file under the later name that can't be taken away is what a
// node started again reads, in place of what was just written. So
// the log says that, naming it, at each write that leaves it: the
// words of a record that couldn't be written down would say a node
// started again reads the record as written last, which is untrue
// of one that was written. Why is the kernel's word for taking a
// folder away as a file, which differs by kernel and is not held.
#[tokio::test]
async fn a_later_name_that_cant_be_taken_away_is_said_at_each_write() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_before, earlier) = stopped_before(dir.path()).await;
    let later = earlier.with_file_name(LATER);
    fs::create_dir(&later).expect("a folder where the later would be");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let stopped = starts(&person, "stop").await;
    assert_eq!(stopped, stand(true), "the stop is done and answered");
    let resumed = starts(&person, "resume").await;
    assert_eq!(resumed, stand(false), "the resume is done and answered");
    let stands = format!(
        "the machines skiff's stop of agents' starts reached were written down, but {} beside \
         them couldn't be taken away, so a node started again here reads that in their \
         place: ",
        later.display()
    );
    let said = crate::lines::said();
    let left = said.iter().filter(|line| line.starts_with(&stands));
    assert_eq!(
        left.count(),
        2,
        "the log says at each of the two writes that the later name stands: {said:?}"
    );
    let unwritten = crate::lines::said_holding("couldn't be written down");
    assert!(
        unwritten.is_empty(),
        "a record that was written is said as one that couldn't be: {unwritten:?}"
    );
}
