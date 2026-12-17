//! A load at a machine's cores, beside what its kernel says stalled.
//!
//! Each case reads skiff as its kernel's files say it: 96 cores, most
//! of its memory free, a load of the last minute past its cores, and
//! the share of that minute its work stalled as the case names. Two
//! are figures a worker of 96 cores read: 153.01 in its load with
//! seven tasks running, the rest asleep on a disk, some work waiting
//! for a processor through 8.26 percent of the minute; and 221.92 in
//! its load with its sessions' memory spent, some work waiting for a
//! processor through 69.27 percent of it. No case waits: each look
//! is handed its time.

use std::fs;

use super::super::super::{ago, carried_to, felt_here, now, realm};
use super::super::tern;
use super::kept;
use crate::facts::Machine;
use crate::room::{Limit, felt};

/// A pressure file where some work stalled `ten` percent of the last
/// ten seconds and `some` of the last minute, and all of it at once
/// `full` of that minute.
fn pressed(ten: f64, some: f64, full: f64) -> String {
    format!(
        "some avg10={ten:.2} avg60={some:.2} avg300=0.00 total=912345\n\
         full avg10=0.00 avg60={full:.2} avg300=0.00 total=0\n"
    )
}

/// A pressure file that says `ten` percent of the last ten seconds
/// had some work stalled, and nothing of the last minute.
fn no_minute(ten: f64) -> String {
    format!("some avg10={ten:.2}\nfull avg10=0.00\n")
}

/// A stand-in for the `/proc` of skiff, of 96 cores, where its
/// kernel says the last minute's load `minute` and each pressure
/// `pressures` names as it has it there.
fn kernel(minute: &str, pressures: &[(&str, String)]) -> tempfile::TempDir {
    let procs = super::kernel(64.1, minute, 96);
    for (name, said) in pressures {
        fs::write(procs.path().join("pressure").join(name), said).expect("kept");
    }
    procs
}

/// What skiff is past, and whether its node judges its processors
/// saturated, where its kernel says the load `minute` and each of
/// `pressures`.
fn read(minute: &str, pressures: &[(&str, String)]) -> (Vec<Limit>, Option<bool>) {
    let procs = kernel(minute, pressures);
    let room = felt(procs.path(), &now().to_string()).expect("room felt");
    (room.over.expect("what it is past"), room.saturated)
}

/// What skiff is past, and whether its processors are saturated
/// ([`read`]), where its kernel says the load `minute` and that,
/// of the last minute, some work waited `cpu` percent of it for a
/// processor and all its work at once `memory` percent of it for
/// memory.
fn past(minute: &str, cpu: f64, memory: f64) -> (Vec<Limit>, Option<bool>) {
    let pressures = [
        ("cpu", pressed(64.1, cpu, 0.0)),
        ("memory", pressed(4.79, memory, memory)),
    ];
    read(minute, &pressures)
}

/// Skiff's realm as its node holds it at a look whose kernel says
/// the last minute's load `minute` and no minute of its stalls,
/// beside tern with space.
fn untold(minute: &str) -> Vec<Machine> {
    let pressures = [("cpu", no_minute(64.1)), ("memory", no_minute(4.79))];
    let procs = kernel(minute, &pressures);
    let felt = felt(procs.path(), &now().to_string());
    felt_here(vec![realm().swap_remove(0), tern()], "skiff", felt)
}

/// Over its processors, its node judging them saturated.
fn saturated() -> (Vec<Limit>, Option<bool>) {
    (vec![Limit::Cpu], Some(true))
}

/// Past no limit, its node judging nothing of its processors.
fn within() -> (Vec<Limit>, Option<bool>) {
    (Vec::new(), None)
}

#[test]
fn tasks_asleep_off_the_processors_put_no_machine_over_them() {
    let pressures = [
        ("cpu", pressed(2.21, 8.26, 0.0)),
        ("memory", pressed(0.0, 0.0, 0.0)),
        ("io", pressed(10.06, 9.58, 8.30)),
    ];
    assert_eq!(
        read("153.01", &pressures),
        within(),
        "a load of tasks that want no core, with hardly any work stalled, crowds no machine"
    );
}

#[test]
fn a_load_at_the_cores_is_over_them_from_half_a_minute_of_work_waiting_for_a_processor() {
    assert_eq!(
        past("221.92", 49.99, 0.0),
        within(),
        "a hundredth under half the minute with some work waiting for a processor"
    );
    assert_eq!(
        past("221.92", 50.0, 0.0),
        saturated(),
        "half the minute with some work waiting for a processor"
    );
    assert_eq!(
        past("221.92", 69.27, 0.0),
        saturated(),
        "as the worker whose sessions' memory was spent read"
    );
}

#[test]
fn a_load_at_the_cores_is_over_them_from_half_a_minute_of_all_work_stalled_for_memory() {
    assert_eq!(
        past("221.92", 8.26, 49.99),
        within(),
        "a hundredth under half the minute with all its work stalled for memory"
    );
    assert_eq!(
        past("221.92", 8.26, 50.0),
        saturated(),
        "half the minute with all its work stalled for memory"
    );
}

#[test]
fn a_kernel_that_says_no_minute_of_its_stalls_is_judged_by_its_load_and_its_line_says_so() {
    let half_said = [
        ("cpu", pressed(2.21, 8.26, 0.0)),
        ("memory", no_minute(4.79)),
    ];
    assert_eq!(
        read("221.92", &half_said),
        saturated(),
        "one stall said under half the minute and the other unsaid is judged by its load too"
    );
    let kept = kept(&[(untold("221.92"), 1), (untold("200.71"), 0)]);
    assert_eq!(
        carried_to(&kept),
        [("s1", "tern")],
        "a load at its cores with its stalls unsaid is over them still: {kept:?}"
    );
    let why = kept.last().and_then(|line| line["why"].as_str());
    assert_eq!(
        why,
        Some(
            format!(
                "skiff over at load 0.64 since {} with more work than cores by its load alone \
                 while tern has room",
                ago(1)
            )
            .as_str()
        ),
        "its line says it was judged by its load alone: {kept:?}"
    );
}
