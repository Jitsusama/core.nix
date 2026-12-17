//! A machine with more work than cores: what its looks keep.
//!
//! Each case looks for skiff as its kernel's files say it: 96 cores,
//! most of its memory free and hardly stalled for it, its processors
//! pressed under the line at which pressure says over, and the load
//! of the last minute the case names. Its one session is parked, and
//! tern beside it has space. The loads are those a worker of 96 cores
//! read through a stall in which it eased nothing: 51.34 before it,
//! then 221.92 and 200.71. No case waits: each look is handed its
//! time.

use std::fmt::Write as _;
use std::fs;

use serde_json::Value;

use super::super::{ago, carried_to, felt_here, now, realm};
use super::{BY_PRESSURE, NO_SPACE, lines, tern, why};
use crate::facts::Machine;
use crate::room::{Limit, felt};

mod stalls;

/// A kernel's word that some work stalled `some` percent of the last
/// ten seconds, and all of it at once at no time.
fn stalled(some: f64) -> String {
    format!(
        "some avg10={some:.2} avg60=69.27 avg300=31.02 total=912345\n\
         full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n"
    )
}

/// A stand-in for the `/proc` of skiff where its kernel says
/// processor pressure `pressed`, the last minute's load `minute`
/// and `cores` cores.
fn kernel(pressed: f64, minute: &str, cores: u32) -> tempfile::TempDir {
    let procs = tempfile::tempdir().expect("a stand-in for /proc");
    let said = |name: &str, text: &str| fs::write(procs.path().join(name), text).expect("kept");
    fs::create_dir(procs.path().join("pressure")).expect("its pressure");
    said("pressure/cpu", &stalled(pressed));
    said("pressure/memory", &stalled(4.79));
    said("pressure/io", &stalled(7.11));
    said(
        "meminfo",
        "MemTotal: 395000000 kB\nMemAvailable: 226000000 kB\n",
    );
    said("loadavg", &format!("{minute} 135.02 74.17 5/2101 912345\n"));
    let mut stat = "cpu  96 0 96 9600 0 0 0 0 0 0\n".to_owned();
    for core in 0..cores {
        writeln!(stat, "cpu{core} 1 0 1 100 0 0 0 0 0 0").expect("written");
    }
    said("stat", &stat);
    procs
}

/// Skiff's realm as its node holds it at a look whose kernel says
/// the last minute's load `minute`, its pressure under the line,
/// beside `tern`.
fn realm_at(minute: &str, tern: Machine) -> Vec<Machine> {
    let skiff = realm().swap_remove(0);
    let procs = kernel(64.1, minute, 96);
    let felt = felt(procs.path(), &now().to_string());
    felt_here(vec![skiff, tern], "skiff", felt)
}

/// Each line skiff's node keeps of a look at each realm, the minutes
/// ago beside it, oldest first.
fn kept(looks: &[(Vec<Machine>, i64)]) -> Vec<Value> {
    let looks: Vec<(&[Machine], i64)> = looks
        .iter()
        .map(|(realm, mins)| (&realm[..], *mins))
        .collect();
    lines(&looks)
}

/// Why skiff carries nothing at its first look with more work than
/// cores, `mins` ago.
fn one_look(mins: i64) -> String {
    format!(
        "skiff has been over only since {}, not 10 minutes; and it has had more work than \
         cores for 1 look, not 2 on end",
        ago(mins)
    )
}

#[test]
fn a_machine_judges_its_processors_saturated_from_a_load_at_its_cores() {
    let past = |pressed: f64, minute: &str, cores: u32| {
        let procs = kernel(pressed, minute, cores);
        let room = felt(procs.path(), &now().to_string()).expect("room felt");
        (room.over.expect("what it is past"), room.saturated)
    };
    assert_eq!(
        past(64.1, "95.99", 96),
        (Vec::new(), None),
        "a hundredth under its 96 cores, its pressure under the line"
    );
    assert_eq!(
        past(64.1, "96.00", 96),
        (vec![Limit::Cpu], Some(true)),
        "as much work as cores is over them, whatever its pressure"
    );
    assert_eq!(
        past(86.0, "221.92", 96),
        (vec![Limit::Cpu], Some(true)),
        "pressed past the line too, it is over its processors once"
    );
    assert_eq!(
        past(64.1, "221.92", 0),
        (Vec::new(), None),
        "a kernel that names none of its cores is judged by its pressure alone"
    );
}

#[test]
fn a_machine_with_more_work_than_cores_carries_a_session_at_its_second_look_on_end() {
    let kept = kept(&[
        (realm_at("51.34", tern()), 18),
        (realm_at("221.92", tern()), 6),
        (realm_at("200.71", tern()), 0),
    ]);
    let whys: Vec<&str> = kept
        .iter()
        .filter_map(|line| line["why"].as_str())
        .collect();
    assert_eq!(
        whys,
        [
            BY_PRESSURE,
            one_look(6).as_str(),
            format!(
                "skiff over at load 0.64 since {} with more work than cores while tern has room",
                ago(6)
            )
            .as_str()
        ],
        "half its cores busy says nothing over, the first look past them waits: {kept:?}"
    );
    assert_eq!(
        carried_to(&kept),
        [("s1", "tern")],
        "the second look on end carries its parked session, minutes before pressure would"
    );
}

#[test]
fn a_look_with_less_work_than_cores_starts_the_count_of_looks_again() {
    let kept = kept(&[
        (realm_at("221.92", tern()), 2),
        (realm_at("51.34", tern()), 1),
        (realm_at("200.71", tern()), 0),
    ]);
    assert_eq!(
        (carried_to(&kept), why(&kept)),
        (Vec::new(), one_look(2).as_str()),
        "two looks past its cores with one under between them are no two on end: {kept:?}"
    );
}

#[test]
fn no_session_goes_for_more_work_than_cores_to_a_machine_without_space() {
    let mut silent = tern();
    silent.room.as_mut().expect("a room").in_hand = None;
    let kept = kept(&[
        (realm_at("221.92", silent.clone()), 1),
        (realm_at("200.71", silent), 0),
    ]);
    assert_eq!(
        (carried_to(&kept), why(&kept)),
        (Vec::new(), NO_SPACE),
        "a machine that doesn't say what is taken of its cores has no space: {kept:?}"
    );
}
