//! That a machine's measure waits for its work disk as long as
//! its sources say: a second on a machine, and half a minute for
//! one measured from nowhere, as a test's is, so no case that
//! measures one is judged by a busy builder's second.

use std::sync::Arc;
use std::time::Duration;

use super::in_time::held;
use super::{apart_from, record_in};
use crate::facts::work_disk::WITHIN;
use crate::facts::{Sources, WorkDisk};

/// What the log knows the disk a measure reads as.
const DISK: &str = "this machine's work disk";

// The wait its sources say is the one a measure's read is held
// to: a read that answers nothing until its case frees it is said
// as not read within that wait, so the wait itself decides
// nothing here.
#[test]
fn a_measure_waits_for_its_work_disk_as_long_as_its_sources_say() {
    let shared = tempfile::tempdir().expect("a folder");
    let sources = Sources {
        home: apart_from(shared.path()).to_owned(),
        found_queue: Some(record_in(shared.path())),
        reads_within: Duration::from_millis(3),
        ..Sources::nowhere()
    };
    let (free, open) = held(&Arc::default());

    assert_eq!(
        WorkDisk::read_by(&sources, open),
        None,
        "a disk that answers nothing until it is freed is none said"
    );
    assert_eq!(
        crate::lines::said_holding(DISK),
        [format!(
            "{DISK} at {} wasn't read within 3 ms, so its measure says none of it and \
             begins no other read until that one ends",
            shared.path().display()
        )],
        "and the log is told the wait its sources said, never a machine's own second"
    );
    drop(free);
}

// A machine's own sources say a second, and those of one measured
// from nowhere half a minute.
#[test]
fn a_machine_waits_a_second_and_one_measured_from_nowhere_half_a_minute() {
    let waits = [Sources::here(), Sources::nowhere()].map(|sources| sources.reads_within);

    assert_eq!(
        waits,
        [WITHIN, Duration::from_secs(30)],
        "a second on a machine, and far past what a busy builder takes in a test"
    );
}
