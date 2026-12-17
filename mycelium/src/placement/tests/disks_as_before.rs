//! What a machine's work disk leaves as it was: one that reads under
//! both of its lines lays nothing, one not said lays nothing, and
//! where a machine's disk guard lays a key its words are the ones
//! said.

use super::{DISK_FILLING, DISK_FULL, Machine, machine, needing, place, placed, taints};
use crate::disk::Band;
use crate::facts::WorkDisk;

/// A GiB, in bytes.
const GIB: u64 = 1 << 30;

/// The whys of the taints `machine` carries for its disks.
fn of_its_disks(machine: &Machine) -> Vec<String> {
    taints(machine)
        .into_iter()
        .filter(|taint| [DISK_FILLING, DISK_FULL].contains(&taint.key.as_str()))
        .map(|taint| taint.why)
        .collect()
}

#[test]
fn a_work_disk_under_both_lines_lays_nothing() {
    let mut skiff = machine("skiff", "linux", 30, &[]);
    // A byte short of 63% used, and exactly 150 GiB free.
    for (size, free) in [(1000 * GIB, 370 * GIB + 1), (300 * GIB, 150 * GIB)] {
        skiff.work_disk = Some(WorkDisk { size, free });
        assert_eq!(
            of_its_disks(&skiff),
            Vec::<String>::new(),
            "{free} of {size} bytes free is under both lines"
        );
    }
}

#[test]
fn a_machine_that_says_no_work_disk_is_ranked_as_it_was() {
    let unsaid = machine("kestrel", "linux", 60, &[]);
    assert_eq!(unsaid.work_disk, None, "it says none");
    assert_eq!(of_its_disks(&unsaid), Vec::<String>::new());
    let mut under = machine("tern", "linux", 30, &[]);
    under.work_disk = Some(WorkDisk {
        size: 1000 * GIB,
        free: 900 * GIB,
    });
    assert_eq!(
        placed(&place(&needing(Vec::new()), &[unsaid, under])),
        Some("kestrel"),
        "with more memory free it goes first, though tern says a work disk nearly empty"
    );
}

#[test]
fn a_disk_guards_words_stand_where_it_lays_the_key() {
    let mut skiff = machine("skiff", "linux", 30, &[]);
    skiff.work_disk = Some(WorkDisk {
        size: 1000 * GIB,
        free: 300 * GIB,
    });
    skiff.disk_band = Some(Band::CriticallyFull);
    assert_eq!(
        of_its_disks(&skiff),
        [
            "its disk guard says its disk is critically full",
            "its disk guard says its disk is critically full, so what it starts would fail to \
             write (work that frees it may tolerate disk-full)"
        ],
        "each key is laid once, in the guard's words, whatever its work disk reads"
    );
}
