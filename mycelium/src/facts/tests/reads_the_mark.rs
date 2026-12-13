//! The tests of how the mark of the person, here or away, is read
//! off its file: when the clock is asked, what is waited for and
//! for how long.

use std::path::Path;
use std::time::{Duration, Instant};

use super::super::{Here, HereMark};

/// The least a reading that waited once may take: the hundred
/// milliseconds of the wait, less a fifth for the tick a file's
/// time is kept to, which may date a file that much before it was
/// written.
const WAITED: Duration = Duration::from_millis(80);

/// When `file` was last written, in milliseconds since 1970, as
/// the reading of a mark has it.
fn written(file: &Path) -> i64 {
    let facts = std::fs::metadata(file).expect("the file's facts");
    let written = facts.modified().expect("when it was written");
    jiff::Timestamp::try_from(written)
        .expect("a time it can say")
        .as_millisecond()
}

// The reading as a node asks it, by its machine's own clock and
// with the wait it hands itself, across that wait once: a file
// emptied now and left empty is read once more a hundred
// milliseconds on, and holds no word then. Nothing here turns on
// how busy its machine is: where the reading is so late that its
// clock finds the file emptied long since and waits for nothing,
// that long has passed all the same.
#[test]
fn a_mark_emptied_now_and_left_empty_is_waited_for_once_by_the_machines_own_clock() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("here-or-away");
    let began = Instant::now();
    std::fs::write(&file, "").expect("the desktop empties its file");
    let read = HereMark::read(&file);
    let took = began.elapsed();
    assert!(
        read.is_none(),
        "a file still empty once it was waited for holds no word: {read:?}"
    );
    assert!(
        took >= WAITED,
        "the reading took {took:?}, and one that waited for the word takes {WAITED:?} at the least"
    );
}

// The clock is asked of a file that read empty and of no other: a
// machine whose mark holds its word, or holds what is no word, is
// said with no clock read and nothing waited for.
#[test]
fn the_clock_is_asked_of_no_mark_but_one_that_read_empty() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("here-or-away");
    let held = [
        ("here\n", Some(Here::Here)),
        ("away", Some(Here::Away)),
        ("elsewhere", None),
    ];
    for (word, wanted) in held {
        std::fs::write(&file, word).expect("the desktop writes its file");
        let mut asked = false;
        let mut waited = false;
        let read = HereMark::read_by(
            &file,
            || {
                asked = true;
                0
            },
            || waited = true,
        );
        assert_eq!(
            read.map(|mark| mark.mark),
            wanted,
            "what a file holding {word:?} is read as"
        );
        assert!(!asked, "no clock is asked of a file holding {word:?}");
        assert!(!waited, "nothing is waited for a file holding {word:?}");
    }
}

// The owner's seat, 10 December 2026 (eb50ded9): a desktop that
// empties the file and then writes its word leaves it empty for
// a moment, and a node that read it then said no mark, which a
// room reads as «here». The desktop's write is what the reading
// is handed to do while it waits, and the clock it reads is the
// case's own, a hundred milliseconds after the file was emptied,
// so nothing here turns on how busy its machine is.
#[test]
fn a_mark_met_empty_as_it_is_written_is_read_once_more() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("here-or-away");
    std::fs::write(&file, "").expect("the desktop empties its file");
    let emptied = written(&file);
    let read = HereMark::read_by(
        &file,
        || emptied + 100,
        || std::fs::write(&file, "away\n").expect("and writes its word"),
    );
    assert_eq!(
        read.map(|mark| mark.mark),
        Some(Here::Away),
        "the word written a moment after the file was met empty"
    );
}

// A file left empty longer than that holds no word. It is read
// once and nothing is waited for, so a machine whose desktop
// marks nothing costs its node no wait each time it says itself.
#[test]
fn a_mark_left_empty_longer_than_that_is_read_once_with_nothing_waited() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("here-or-away");
    std::fs::write(&file, "").expect("a file left empty");
    let emptied = written(&file);
    let mut waited = false;
    let read = HereMark::read_by(&file, || emptied + 101, || waited = true);
    assert!(read.is_none(), "a file left empty holds no word");
    assert!(
        !waited,
        "nothing is waited for a millisecond past the hundred"
    );
}

// A pipe laid where the mark is read would hold whoever opens
// it to read, which is the node as it says its machine: it is
// no plain file, so it is no mark and nobody waits on it.
#[test]
fn a_pipe_laid_where_the_mark_is_read_is_no_mark_and_holds_nobody() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("here-or-away");
    let made = std::process::Command::new("mkfifo")
        .arg(&file)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a pipe is laid at {}", file.display());
    assert!(
        HereMark::read(&file).is_none(),
        "a pipe holds no word, and the read of it comes back"
    );
}
