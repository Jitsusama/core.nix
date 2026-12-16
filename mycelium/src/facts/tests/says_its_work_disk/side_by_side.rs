//! The tests of what measures made at once of one folder cost one
//! another: nothing. The list of reads that are out is held to
//! look and to note, never while a read is waited for, so a measure
//! that waits holds no other. A read that is held is held until its
//! case frees it, by no clock, and gives up aloud where half a
//! minute frees it of nothing; one that is to answer is waited for
//! half a minute, so a busy machine reds no case.

use std::path::Path;
use std::sync::mpsc;
use std::time::Instant;

use super::paced::{ANSWERS, DISK, NO_WAIT, ended, held, out};
use crate::facts::work_disk::in_time::Reads;

// A measure that waits for its read holds no measure made beside
// it: one made of the same folder while the first waits reads the
// disk and is answered, and the first is answered once its read is
// freed. Were the list held through the wait, the second stood
// behind the first until its held read gave up, which fails this
// case by name: the first waits twice the half minute a held read
// gives up after, so a read that isn't freed ends before its
// measure's wait does.
#[test]
fn a_measure_that_waits_for_its_read_holds_no_measure_made_beside_it() {
    static READS: Reads<u8> = Reads::none();
    let folder = Path::new("/a/data/beside");
    let (free, read) = held();
    let (begins, begun) = mpsc::channel();
    let waits = std::thread::spawn(move || {
        let read = move || {
            let _ = begins.send(());
            read()
        };
        READS.within(DISK, folder, (ANSWERS * 2, Instant::now()), read)
    });
    assert_eq!(
        begun.recv_timeout(ANSWERS),
        Ok(()),
        "the first measure's read begins"
    );
    assert_eq!(
        READS.within(DISK, folder, (ANSWERS, Instant::now()), || 1),
        Some(1),
        "a measure made beside one that waits reads the disk and is answered"
    );
    free.ended();
    assert_eq!(
        waits.join().ok().flatten(),
        Some(0),
        "and the first is answered once its read is freed"
    );
}

// Of two reads of one folder that aren't done in time at once, the
// first noted is the one out: the log is told once, the second is
// let go, and its end changes nothing; the disk is read anew once
// the first has ended.
#[test]
fn of_two_reads_late_at_once_the_first_is_the_one_out_and_the_log_is_told_once() {
    let (reads, folder) = (Reads::<u8>::none(), Path::new("/a/data/at-once"));
    let asked = (NO_WAIT, Instant::now());
    let (first, second) = (mpsc::channel(), mpsc::channel());
    reads.note_out(DISK, folder, asked, first.1);
    reads.note_out(DISK, folder, asked, second.1);
    drop(second.0);
    assert_eq!(
        reads.within(DISK, folder, (ANSWERS, asked.1), || 1),
        None,
        "the first read noted is out still, though the second has ended"
    );
    drop(first.0);
    assert_eq!(
        reads.within(DISK, folder, (ANSWERS, asked.1), || 1),
        Some(1),
        "and the disk is read anew once the first has ended"
    );
    assert_eq!(
        crate::lines::said_holding(DISK),
        [out(folder, 0), ended(folder)],
        "the log is told of one read out and of its end, and nothing of the second"
    );
}
