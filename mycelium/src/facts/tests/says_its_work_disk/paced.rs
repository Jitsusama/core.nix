//! The tests of how often the log is told that a read of a disk
//! wasn't done in time: of one folder once in ten minutes, those
//! between counted and their ends untold. The time a read is asked
//! at is made by each case, so none waits ten minutes; a read that
//! is held is waited for not at all, and is held until its case
//! frees it; one that half a minute frees of nothing gives up and
//! fails its case by name.

use std::path::Path;
use std::time::{Duration, Instant};

use super::gives_up::{Frees, until_freed};
use crate::facts::work_disk::in_time::Reads;

/// What the log knows the disk these cases read as.
const DISK: &str = "a disk the cases of the pace read";

/// How long a read that is held is waited for here: not at all,
/// since it answers nothing until its case frees it.
const NO_WAIT: Duration = Duration::ZERO;

/// How long a read that is to answer is waited for here: far past
/// what a busy machine takes to give one.
const ANSWERS: Duration = Duration::from_secs(30);

/// A read that answers only once what it gives beside is dropped,
/// as a case does when it ends and as it fails, and that gives up
/// aloud where half a minute frees it of nothing ([`until_freed`]).
fn held() -> (Frees, impl FnOnce() -> u8 + Send + 'static) {
    let (free, wait) = until_freed();
    let read = move || {
        wait();
        0
    };
    (free, read)
}

/// What the log is told as a read of `folder` isn't done in time,
/// `untold` more having gone untold since it was last told so.
fn out(folder: &Path, untold: u64) -> String {
    let untold = match untold {
        0 => String::new(),
        untold => format!(
            "; reads of it that weren't done in time since the log was last told of one, and \
             went untold: {untold}"
        ),
    };
    format!(
        "{DISK} at {} wasn't read within 0 s, so its measure says none of it and begins no \
         other read until that one ends{untold}",
        folder.display()
    )
}

/// What the log is told once that read is found ended.
fn ended(folder: &Path) -> String {
    format!(
        "the read of {DISK} at {} that wasn't done within 0 s has ended, so it is read anew",
        folder.display()
    )
}

/// A read of `folder` asked `after` the case began that isn't done
/// in time, then freed, and found ended by a read that answers:
/// that one is asked again for as long as [`ANSWERS`], this thread
/// yielding between, since the freed read ends on a thread of its
/// own, a moment after it is freed.
fn late(reads: &Reads<u8>, folder: &Path, began: Instant, after: u64) {
    let asked = began + Duration::from_secs(after);
    let (free, read) = held();
    assert_eq!(
        reads.within(DISK, folder, (NO_WAIT, asked), read),
        None,
        "a read that is held isn't done in time, {after} s on"
    );
    drop(free);
    let until = Instant::now() + ANSWERS;
    let anew = std::iter::repeat_with(|| {
        std::thread::yield_now();
        reads.within(DISK, folder, (ANSWERS, asked), || 1)
    })
    .take_while(|_| Instant::now() < until)
    .flatten()
    .next();
    assert_eq!(anew, Some(1), "and is read anew once it has ended");
}

// A read that isn't done in time sooner than ten minutes after the
// log was told of one of its folder is untold, and so is its end.
#[test]
fn a_read_late_sooner_than_ten_minutes_after_one_told_is_untold_and_so_is_its_end() {
    let (reads, folder) = (Reads::none(), Path::new("/a/data/home"));
    let began = Instant::now();

    late(&reads, folder, began, 0);
    late(&reads, folder, began, 599);

    assert_eq!(
        crate::lines::said_holding(DISK),
        [out(folder, 0), ended(folder)],
        "the first is told with its end, and the one a second short of ten minutes on isn't"
    );
}

// Ten minutes after the log was told, the next read that isn't
// done in time is told with how many went untold between, and its
// end is told; the ten minutes are counted anew from that line,
// and so is how many go untold.
#[test]
fn a_read_late_ten_minutes_after_one_told_is_told_with_those_untold_counted() {
    let (reads, folder) = (Reads::none(), Path::new("/a/data/home"));
    let began = Instant::now();

    for after in [0, 60, 120, 600, 1199, 1200, 1800] {
        late(&reads, folder, began, after);
    }

    assert_eq!(
        crate::lines::said_holding(DISK),
        [
            out(folder, 0),
            ended(folder),
            out(folder, 2),
            ended(folder),
            out(folder, 1),
            ended(folder),
            out(folder, 0),
            ended(folder),
        ],
        "told at the first, at ten minutes with the two between, at ten minutes from that \
         with the one between, and at ten more with none"
    );
}

// Each folder's lines are held to their own ten minutes: a read of
// another folder that isn't done in time is told at once, and a
// read of the first is untold all the same.
#[test]
fn one_folders_lines_are_held_apart_from_anothers() {
    let reads = Reads::none();
    let (first, other) = (Path::new("/a/data/home"), Path::new("/another/data/home"));
    let began = Instant::now();

    late(&reads, first, began, 0);
    late(&reads, other, began, 1);
    late(&reads, first, began, 2);

    assert_eq!(
        crate::lines::said_holding(DISK),
        [out(first, 0), ended(first), out(other, 0), ended(other)],
        "each folder's first is told with its end, and the first folder's second isn't"
    );
}
