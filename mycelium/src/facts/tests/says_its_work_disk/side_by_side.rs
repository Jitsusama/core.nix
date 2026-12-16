//! The tests of what measures made at once of one folder cost one
//! another: nothing. The list of reads that are out is held to
//! look, to note and to tell, never while a read is waited for, so
//! a measure that waits holds no other, and every read late among
//! them is out until it ends. A read that is held is held until its
//! case frees it, by no clock, and gives up aloud where half a
//! minute frees it of nothing; one that is to answer is waited for
//! half a minute, so a busy machine reds no case.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Instant;

use super::paced::{ANSWERS, DISK, NO_WAIT, ended, held, late, out};
use crate::facts::work_disk::in_time::Reads;

/// Says, as it is dropped, that the read it was made in has ended,
/// however that read ended.
struct Ends(Arc<AtomicBool>);

impl Drop for Ends {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

// A measure that waits for its read holds no measure made beside
// it: one made of the same folder reads the disk and is answered
// while the first's read is held still, and the first is answered
// once its read is freed. Were the list held through the wait, the
// second stood behind the first until its held read gave up: the
// first waits twice the half minute a held read gives up after, so
// the second then reads after the first's read has ended, which it
// says.
#[test]
fn a_measure_that_waits_for_its_read_holds_no_measure_made_beside_it() {
    static READS: Reads<u8> = Reads::none();
    let folder = Path::new("/a/data/beside");
    let (free, read) = held();
    let (begins, begun) = mpsc::channel();
    let ended_first = Arc::new(AtomicBool::new(false));
    let ends = Ends(Arc::clone(&ended_first));
    let waits = std::thread::spawn(move || {
        let read = move || {
            drop(begins.send(()));
            let answer = read();
            drop(ends);
            answer
        };
        READS.within(DISK, folder, (ANSWERS * 2, Instant::now()), read)
    });
    assert_eq!(
        begun.recv_timeout(ANSWERS),
        Ok(()),
        "the first measure's read begins"
    );
    let beside = move || u8::from(ended_first.load(Ordering::SeqCst)) + 1;
    assert_eq!(
        READS.within(DISK, folder, (ANSWERS, Instant::now()), beside),
        Some(1),
        "a measure made beside one that waits reads the disk while the first's read is held \
         still (1), not once that read has ended (2)"
    );
    free.ended();
    assert_eq!(
        waits.join().ok().flatten(),
        Some(0),
        "and the first is answered once its read is freed"
    );
}

// Of two reads of one folder that aren't done in time at once, both
// are out until each has ended, whichever ends first: no read is
// begun while the second is out, though the first noted has ended.
// The log is told of one outage and of its end once both have
// ended, and the second is counted with those untold, which the
// next line told of the folder says.
#[test]
fn of_two_reads_late_at_once_both_are_out_and_the_log_is_told_of_one_outage() {
    let (reads, folder) = (Reads::<u8>::none(), Path::new("/a/data/at-once"));
    let asked = (NO_WAIT, Instant::now());
    let (first, second) = (mpsc::channel(), mpsc::channel());
    reads.note_out(DISK, folder, asked, first.1);
    reads.note_out(DISK, folder, asked, second.1);
    drop(first.0);
    assert_eq!(
        reads.within(DISK, folder, (ANSWERS, asked.1), || 1),
        None,
        "the read late beside the first is out still, though the first has ended"
    );
    drop(second.0);
    assert_eq!(
        reads.within(DISK, folder, (ANSWERS, asked.1), || 1),
        Some(1),
        "and the disk is read anew once both have ended"
    );
    late(&reads, folder, asked.1, 600);
    assert_eq!(
        crate::lines::said_holding(DISK),
        [out(folder, 0), ended(folder), out(folder, 1), ended(folder)],
        "the log is told of one outage and its end, and ten minutes on of the second read \
         as one that went untold"
    );
}
