//! A machine is over on its processors only where half its cores are
//! busy: pressure beside idle cores is of runs held to their share.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::{FELT_AT, MEMINFO, SHORT_MEMINFO, psi};
use crate::room::{Limit, felt};

/// Past no limit.
const NONE: [Limit; 0] = [];

/// The kernel's `stat` of a machine of `cores`: the line that sums
/// them, then one of each.
fn stat(cores: u32) -> String {
    let mut stat = "cpu  9 0 9 900 0 0 0 0 0 0\n".to_owned();
    for core in 0..cores {
        writeln!(stat, "cpu{core} 1 0 1 100 0 0 0 0 0 0").expect("written");
    }
    stat.push_str("intr 12345 0 0\nctxt 6789\n");
    stat
}

/// The kernel's `loadavg` where the last minute's load is `minute`.
fn loadavg(minute: &str) -> String {
    format!("{minute} 35.38 50.08 3/2101 912345\n")
}

/// A kernel's files in `procs`: processor pressure 86, memory
/// pressure `memory` beside `meminfo`, and each of `more` by name.
fn kernel(procs: &Path, (memory, meminfo): (f64, &str), more: &[(&str, String)]) {
    fs::create_dir(procs.join("pressure")).expect("its pressure");
    for (name, avg10) in [("cpu", 86.0), ("memory", memory), ("io", 3.0)] {
        fs::write(procs.join("pressure").join(name), psi(avg10)).expect("written");
    }
    fs::write(procs.join("meminfo"), meminfo).expect("written");
    for (name, said) in more {
        fs::write(procs.join(name), said).expect("written");
    }
}

/// What a machine pressed on its processors, with memory to spare,
/// is past where its kernel says `more` beside.
fn past(more: &[(&str, String)]) -> Vec<Limit> {
    let procs = tempfile::tempdir().expect("a folder");
    kernel(procs.path(), (0.0, MEMINFO), more);
    let room = felt(procs.path(), FELT_AT).expect("room felt");
    room.over.expect("a kernel says what it is past")
}

#[test]
fn runs_held_to_their_share_put_no_machine_over_its_processors() {
    // As a worker of 96 cores read: a load of 28 while runs kept to
    // their cores stalled for most of ten seconds.
    let said = [("loadavg", loadavg("27.66")), ("stat", stat(96))];
    assert_eq!(
        past(&said),
        NONE,
        "pressed with seven cores in ten idle is not the machine crowded"
    );
}

#[test]
fn a_pressed_machine_is_over_from_half_its_cores_busy() {
    let at = |minute: &str| past(&[("loadavg", loadavg(minute)), ("stat", stat(96))]);
    assert_eq!(at("47.99"), NONE, "a hundredth under half of 96 cores");
    assert_eq!(at("48.00"), [Limit::Cpu], "at half of 96 cores");
    assert_eq!(at("223.10"), [Limit::Cpu], "more work than cores");
}

#[test]
fn a_machine_that_says_no_load_or_no_cores_is_judged_by_pressure_alone() {
    let sums_only = "cpu  9 0 9 900 0 0 0 0 0 0\nintr 12345 0 0\n".to_owned();
    let untold: [(&str, Vec<(&str, String)>); 5] = [
        ("no load said", vec![("stat", stat(96))]),
        ("no cores said", vec![("loadavg", loadavg("0.20"))]),
        (
            "a load that is no number",
            vec![("loadavg", loadavg("low")), ("stat", stat(96))],
        ),
        (
            "an empty load",
            vec![("loadavg", String::new()), ("stat", stat(96))],
        ),
        (
            "the sum of the cores and none of them",
            vec![("loadavg", loadavg("0.20")), ("stat", sums_only)],
        ),
    ];
    for (which, said) in untold {
        assert_eq!(past(&said), [Limit::Cpu], "{which}");
    }
}

#[test]
fn idle_cores_leave_a_machine_short_of_memory_over_it() {
    let procs = tempfile::tempdir().expect("a folder");
    let said = [("loadavg", loadavg("27.66")), ("stat", stat(96))];
    kernel(procs.path(), (12.0, SHORT_MEMINFO), &said);
    let room = felt(procs.path(), FELT_AT).expect("room felt");
    assert_eq!(
        room.over,
        Some(vec![Limit::Memory]),
        "its memory is short whatever its cores do"
    );
}
