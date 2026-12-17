//! What the look of a machine told to empty says of a session where
//! the machine that would take it has a work disk nearly full.
//!
//! A look carries to no machine that says more than seven tenths of
//! its work disk used, so a machine told to empty names no such
//! machine as where a session would go. Each case has skiff, told to
//! empty, look at its one session, S1, which nothing keeps.

use serde_json::json;

use super::{first_look, marked, said_of_one_beside, stays, worker, would_go};
use crate::carry::ease::tests::cell;
use crate::declared::Effect;
use crate::facts::{Machine, WorkDisk};
use crate::placement::CORDONED;

/// A worker that takes work, as [`worker`] makes one, saying a work disk of
/// 500 GiB with `free` GiB of it left to write.
fn with_left(name: &str, cpu: f64, free: u64) -> Machine {
    let mut worker = worker(name, cpu);
    worker.work_disk = Some(WorkDisk {
        size: 500 << 30,
        free: free << 30,
    });
    worker
}

#[test]
fn a_session_stays_where_the_one_machine_to_take_it_has_a_work_disk_nearly_full() {
    assert_eq!(
        said_of_one_beside(with_left("tern", 4.6, 149)),
        stays(
            "s1",
            "\"tern's work disk is more than 70% used, so a session carried there may \
             find no space to write\""
        ),
        "tern has 149 GiB of 500 left, so S1 stays, and why is said of tern by name"
    );
}

#[test]
fn a_session_would_go_to_a_busier_machine_where_the_idlest_has_a_work_disk_nearly_full() {
    let skiff = marked(worker("skiff", 4.6), CORDONED, Effect::PreferNot);
    let realm = [
        skiff,
        with_left("tern", 4.6, 149),
        with_left("osprey", 20.0, 151),
    ];
    assert_eq!(
        first_look(&realm, &[cell("s1")])["empties"],
        json!([would_go("s1", "osprey")]),
        "osprey, busier, has a GiB over three tenths of its work disk left, so S1 would go there"
    );
}
