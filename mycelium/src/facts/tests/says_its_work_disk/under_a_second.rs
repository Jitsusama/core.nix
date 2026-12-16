//! How a line of the log says the wait a read of a disk was held
//! to: whole, in the largest unit that says all of it, so a bound
//! under a second is never said as none, as a read is late and as
//! it is found ended.

use std::path::Path;
use std::time::{Duration, Instant};

use super::gives_up::until_freed;
use crate::facts::work_disk::in_time::{Reads, said_wait};

/// What the log knows the disk this file's case reads as.
const DISK: &str = "a disk held to less than a second";

/// How long a read that is to answer is waited for here: far past
/// what a busy machine takes to give one.
const ANSWERS: Duration = Duration::from_secs(30);

// A wait is said in seconds where it is whole seconds, and else in
// the largest smaller unit that says all of it.
#[test]
fn a_wait_is_said_whole_in_the_largest_unit_that_says_all_of_it() {
    let said = [0, 1_000_000_000, 250_000_000, 1_500_000_000, 500_000, 1]
        .map(|nanos| said_wait(Duration::from_nanos(nanos)));

    assert_eq!(
        said,
        ["0 s", "1 s", "250 ms", "1500 ms", "500 µs", "1 ns"],
        "none is said as less than it is, and whole seconds as they were"
    );
}

// A read held past a bound of a millisecond is said as not read
// within a millisecond, and so is its end once it is freed. The
// read answers nothing until the case frees it, so the millisecond
// decides nothing here.
#[test]
fn a_read_not_done_within_a_millisecond_is_said_so_and_not_as_no_wait() {
    let (reads, folder) = (Reads::none(), Path::new("/a/data/home"));
    let (free, wait) = until_freed();
    let read = move || {
        wait();
        0_u8
    };
    let (within, asked) = (Duration::from_millis(1), Instant::now());

    assert_eq!(
        reads.within(DISK, folder, (within, asked), read),
        None,
        "a read that is held isn't done in time"
    );
    free.ended();
    assert_eq!(
        reads.within(DISK, folder, (ANSWERS, asked), || 1),
        Some(1),
        "and is read anew once it has ended"
    );
    let at = folder.display();
    assert_eq!(
        crate::lines::said_holding(DISK),
        [
            format!(
                "{DISK} at {at} wasn't read within 1 ms, so its measure says none of it and \
                 begins no other read until that one ends"
            ),
            format!(
                "the read of {DISK} at {at} that wasn't done within 1 ms has ended, so it is \
                 read anew"
            ),
        ],
        "the bound is said as the millisecond it is, as the read is late and as it ends"
    );
}
