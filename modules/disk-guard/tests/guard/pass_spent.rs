//! Where a pass says its seconds went beside its takes, and what it took
//! and never measured: the batches it settled, how long settling took,
//! and the listed size of a last batch it ended before measuring. Apart
//! from `pass`'s scenarios so neither file passes 800 lines.

use crate::pass::{FakeDisk, FakeReclaimer, Shared, temps, thresholds};
use disk_guard::band::Band;
use disk_guard::pass::{End, Goal, Learned, Report, pass};
use std::collections::BTreeMap;

const GIB: u64 = 1 << 30;

/// What an upkeep pass over four 1 GiB temp files on `disk` reports,
/// stopped once it has taken `stops_after` where that says.
fn upkeep(disk: FakeDisk, stops_after: Option<usize>) -> Report {
    let disk = std::cell::RefCell::new(disk);
    let mut reclaimer = FakeReclaimer {
        disk: &disk,
        frees: BTreeMap::new(),
        kept: Vec::new(),
        taken: Vec::new(),
        stops_after,
        waits: false,
        held: 0,
    };
    pass(
        &mut Shared(&disk),
        &mut reclaimer,
        &temps(4, GIB),
        &thresholds(),
        Band::Healthy,
        Goal::Upkeep,
        &mut Learned::default(),
    )
}

// On 11 December a healthy laptop's pass took one 682 MB install in 568
// seconds, and its row said the seconds and nothing of where they went:
// a pass that can wait waits out the filesystem's commit for each batch.
#[test]
fn a_pass_says_how_many_batches_it_settled_and_how_long_that_took() {
    let mut disk = FakeDisk::new(50 * GIB);
    // Three seconds a take ends a batch of five seconds at its second.
    disk.each = 3.0;
    disk.settling = 30.0;
    let report = upkeep(disk, None);
    assert_eq!(report.end, End::Exhausted, "the pass didn't run its course");
    assert_eq!(
        (report.batches, report.settled),
        (2, 60.0),
        "four takes in two batches, each settled for 30 s, were said otherwise"
    );
    assert_eq!(
        (report.freed, report.unmeasured),
        (4 * GIB, 0),
        "a pass that measured every batch said some of it went unmeasured"
    );
}

// That pass was stopped as it settled, and its row said it freed
// nothing, though its one action said it reclaimed 682 MB.
#[test]
fn a_pass_that_fails_as_it_settles_says_what_its_batch_took_unmeasured() {
    let mut disk = FakeDisk::new(50 * GIB);
    disk.settling = 20.0;
    disk.unsettled = Some("it was stopped with the guard");
    let report = upkeep(disk, None);
    assert_eq!(
        report.end,
        End::Failed("it was stopped with the guard".to_owned()),
        "a settle that failed didn't end the pass as failed"
    );
    assert_eq!(
        (report.freed, report.unmeasured),
        (0, 4 * GIB),
        "a pass cut as it settled didn't say what its batch had taken"
    );
    assert_eq!(
        (report.batches, report.settled),
        (1, 20.0),
        "the settle that failed wasn't counted, nor its seconds"
    );
}

#[test]
fn a_pass_stopped_between_two_takes_says_what_its_batch_took_unmeasured() {
    let report = upkeep(FakeDisk::new(50 * GIB), Some(2));
    assert_eq!(report.end, End::Stopped, "a stop didn't end the pass");
    assert_eq!(
        (report.freed, report.unmeasured, report.batches),
        (0, 2 * GIB, 0),
        "a pass stopped before it settled didn't say what its batch had taken"
    );
}
