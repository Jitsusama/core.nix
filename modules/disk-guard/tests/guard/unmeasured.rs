//! A disk a step can't measure: what the status holds of it, what the
//! desktop is told, and the lines the guard's process says.

use crate::cli::{Machine, write_file};
use crate::daemon::{CALM, Home, tick, wall};
use crate::giving_way_steps::{resting, room};
use disk_guard::clock::Tick;
use disk_guard::daemon::Guard;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Set where a case runs again to say its lines, to the name of the
/// telling it is to make.
const SAYING: &str = "DISK_GUARD_TEST_UNMEASURED_SAYS";

/// A guard of one disk, and the MiB of its 100 a measure finds free:
/// none stands for a disk that can't be measured.
fn watching(home: &Home) -> (Guard, Arc<AtomicU64>) {
    // A guard watches the disk of a source whose folder is there.
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let mut guard = home.guard(resting(home));
    let free = Arc::new(AtomicU64::new(10));
    let read = Arc::clone(&free);
    guard.measure_with(Arc::new(move |_| match read.load(Ordering::Relaxed) {
        0 => Err(std::io::Error::other("no room read")),
        free => Ok(room(free)),
    }));
    (guard, free)
}

/// The moment `seconds` after `start`, by both clocks.
fn at(start: f64, seconds: f64) -> Tick {
    Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    }
}

// The status dropped a disk whose measure failed, so every reader saw
// one disk fewer and nothing of why: the bar showed no disk where a
// nearly full one had been. Its band is the newest thing known of it.
#[test]
fn a_disk_a_step_cant_measure_stays_in_the_status_as_it_was_last_measured() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    guard.step(&at(start, 0.0), &CALM).unwrap();
    free.store(0, Ordering::Relaxed);
    // Two steps that can't: the second has no room of the first's to
    // keep, and holds what the first kept.
    guard.step(&at(start, 5.0), &CALM).unwrap();
    guard.step(&at(start, 10.0), &CALM).unwrap();
    let status = home.status();
    let disk = &status["filesystems"][0];
    let says = " can't be measured; it was nearly full, with 10.0 MiB free when last measured.";
    let ends = |said: &serde_json::Value| said.as_str().is_some_and(|said| said.ends_with(says));
    assert_eq!(
        (
            disk["band"].as_str(),
            disk["free"].as_u64(),
            disk["unmeasured"]["since"].as_f64(),
            disk["unmeasured"]["why"].as_str(),
            ends(&disk["says"]) && ends(&status["says"]),
            disk["fill_per_hour"].is_null() && disk["full_at"].is_null()
        ),
        (
            Some("nearly-full"),
            Some(room(10).free),
            Some(start + 5.0),
            Some("no room read"),
            true,
            true
        ),
        "a nearly full disk two steps couldn't measure isn't in the status as it was last \
         measured, said as unmeasured since the first of them and why: {status}"
    );
    free.store(60, Ordering::Relaxed);
    guard.step(&at(start, 15.0), &CALM).unwrap();
    let status = home.status();
    let disk = &status["filesystems"][0];
    assert_eq!(
        (
            disk["band"].as_str(),
            disk["free"].as_u64(),
            disk["unmeasured"].is_null()
        ),
        (Some("healthy"), Some(room(60).free), true),
        "a disk a step measured again is in the status other than as that step found it: \
         {status}"
    );
}

// A pass can clear a disk its step measured before it, and the status
// then says the disk as the pass left it. That is the newest known of
// it at a step that can't measure it: said as the step before its
// pass found it, a disk just cleared read as nearly full for as long
// as no measure of it read.
#[test]
fn a_disk_unmeasured_after_its_pass_stays_as_the_pass_left_it() {
    let (home, start) = (Home::new(), wall());
    let out = home.cold_scratch("one").join("out");
    let mut guard = home.guard(resting(&home));
    let fails = Arc::new(AtomicBool::new(false));
    let failing = Arc::clone(&fails);
    // Nearly full while the cold entry stands, and roomy once it's gone.
    guard.measure_with(Arc::new(move |_| {
        if failing.load(Ordering::Relaxed) {
            return Err(std::io::Error::other("no room read"));
        }
        Ok(room(if out.exists() { 10 } else { 60 }))
    }));
    guard.step(&at(start, 0.0), &CALM).unwrap();
    fails.store(true, Ordering::Relaxed);
    guard.step(&at(start, 5.0), &CALM).unwrap();
    let status = home.status();
    let disk = &status["filesystems"][0];
    assert_eq!(
        (
            status["last"]["end"].as_str(),
            disk["band"].as_str(),
            disk["free"].as_u64(),
            disk["unmeasured"]["since"].as_f64()
        ),
        (
            Some("reached"),
            Some("healthy"),
            Some(room(60).free),
            Some(start + 5.0)
        ),
        "a disk its pass cleared, at a step that couldn't measure it, isn't in the status \
         as the pass left it and said as unmeasured: {status}"
    );
}

// A disk the status held none of read as healthy to what tells the
// desktop: one failed measure took a full disk's notice down, and the
// measure after put a fresh one up.
#[test]
fn a_full_disks_notice_stands_while_no_step_can_measure_it() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    free.store(3, Ordering::Relaxed);
    guard.step(&at(start, 0.0), &CALM).unwrap();
    // A step measures it after its pass: the pass's own measure is
    // the newer no longer.
    guard.step(&at(start, 5.0), &CALM).unwrap();
    let told = home.status()["notice"].clone();
    assert!(
        told["urgency"] == "critical" && home.status()["remeasured"] == true,
        "a critically full disk with nothing to clear, measured since its pass, isn't told \
         as critical: {}",
        home.status()
    );
    free.store(0, Ordering::Relaxed);
    guard.step(&at(start, 10.0), &CALM).unwrap();
    let blind = home.status()["notice"].clone();
    free.store(3, Ordering::Relaxed);
    guard.step(&at(start, 15.0), &CALM).unwrap();
    assert_eq!(
        (&blind, &home.status()["notice"]),
        (&told, &told),
        "a critically full disk's notice didn't stand through a step that couldn't measure \
         it and the step that measured it again"
    );
}

// Steps come five seconds apart, and the journal is what somebody
// reads when a disk has gone wrong: a measure that fails is said as
// it begins and not at every step, a read between two failures ends
// nothing, and its end is said once it has measured on for a minute.
#[test]
fn a_measure_that_fails_is_said_as_it_begins_and_once_it_measures_again() {
    let name = "unmeasured::a_measure_that_fails_is_said_as_it_begins_and_once_it_measures_again";
    if std::env::var(SAYING).is_ok_and(|asked| asked == "flaps") {
        let (home, start) = (Home::new(), wall());
        let (mut guard, free) = watching(&home);
        let steps = [10, 0, 0, 0, 10, 0, 10, 10, 10];
        for (i, found) in (0_u32..).zip(steps) {
            free.store(found, Ordering::Relaxed);
            guard.step(&at(start, 30.0 * f64::from(i)), &CALM).unwrap();
        }
        return;
    }
    let said = crate::quests_unread::said_in(name, SAYING, "flaps");
    let fails = format!("{}disk-guard: measuring ", disk_guard::WARNING_LEVEL);
    let held = ": no room read; it is held in the band it was last measured in";
    let again = " measures again: 4 steps went unread, the first at ";
    let count = |holds: &dyn Fn(&&str) -> bool| said.lines().filter(holds).count();
    assert_eq!(
        (
            count(&|line| line.starts_with(&fails) && line.ends_with(held)),
            count(&|line| line.starts_with(&fails)),
            count(&|line| line.contains(again))
        ),
        (1, 1, 1),
        "four measures that failed, with one that read among them, weren't said once as \
         they began and once when the disk had measured on for a minute: {said}"
    );
}

// The command line's row gave a disk's band and room alone: of a disk
// no step can measure both are old, and nothing there said so.
#[test]
fn status_says_a_disk_is_unmeasured_for_how_long_and_why() {
    let machine = Machine::new();
    let now = wall();
    let status = serde_json::json!({
        "version": 2,
        "heartbeat": now - 5.0,
        "filesystems": [{
            "path": "/home", "band": "nearly-full", "free": 16_106_127_360_u64,
            "total": 107_374_182_400_u64,
            "unmeasured": { "since": now - 7205.0, "why": "Input/output error (os error 5)" },
        }],
    });
    write_file(&machine.env.status, &status.to_string());
    let (code, out, _) = machine.run("status");
    let said = "unmeasured for 2 h (Input/output error (os error 5))";
    assert!(
        code == 0 && out.contains(said),
        "status ended {code} without saying its disk is unmeasured, for how long and why: {out}"
    );
}
