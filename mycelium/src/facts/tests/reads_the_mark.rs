//! The tests of how the mark of the person, here or away, is read
//! off its file: when the clock is asked, what is waited for and
//! for how long.

use std::time::{Duration, Instant};

use super::super::{Here, HereMark};

/// The least a reading that waited once may take: the hundred
/// milliseconds of the wait, less a fifth for the tick a file's
/// time is kept to, which may date a file that much before it was
/// written.
const WAITED: Duration = Duration::from_millis(80);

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
