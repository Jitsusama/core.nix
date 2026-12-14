//! A disk a step can't measure: what the status holds of it, what the
//! desktop is told, and the lines the guard's process says.

use crate::cli::{Machine, write_file};
use crate::daemon::{CALM, Home, wall};
use crate::giving_way_steps::{resting, room};
use crate::surveying::after;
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

// The status dropped a disk whose measure failed, so every reader saw
// one disk fewer and nothing of why: the bar showed no disk where a
// nearly full one had been. Its band is the newest thing known of it.
#[test]
fn a_disk_a_step_cant_measure_stays_in_the_status_as_it_was_last_measured() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    free.store(0, Ordering::Relaxed);
    // Two steps that can't: the second has no room of the first's to
    // keep, and holds what the first kept.
    guard.step(&after(start, 5.0), &CALM).unwrap();
    guard.step(&after(start, 10.0), &CALM).unwrap();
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
            ends(&disk["says"]) && ends(&status["says"])
        ),
        (
            Some("nearly-full"),
            Some(room(10).free),
            Some(start + 5.0),
            Some("no room read"),
            true
        ),
        "a nearly full disk two steps couldn't measure isn't in the status as it was last \
         measured, said as unmeasured since the first of them and why: {status}"
    );
    free.store(60, Ordering::Relaxed);
    guard.step(&after(start, 15.0), &CALM).unwrap();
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

// The status's reason was the journal's, said as an outage begins
// and a day on, so beside a date a moment old it could give a cause
// from hours back that the measure no longer failed by.
#[test]
fn an_unmeasured_disk_says_why_its_last_measure_failed() {
    let (home, start) = (Home::new(), wall());
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let mut guard = home.guard(resting(&home));
    let found = Arc::new(AtomicU64::new(10));
    let read = Arc::clone(&found);
    guard.measure_with(Arc::new(move |_| match read.load(Ordering::Relaxed) {
        free @ 1..=100 => Ok(room(free)),
        other => Err(std::io::Error::other(format!("failure {other}"))),
    }));
    guard.step(&after(start, 0.0), &CALM).unwrap();
    found.store(101, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    found.store(102, Ordering::Relaxed);
    guard.step(&after(start, 10.0), &CALM).unwrap();
    let said = home.status()["filesystems"][0]["unmeasured"].clone();
    assert_eq!(
        (said["since"].as_f64(), said["why"].as_str()),
        (Some(start + 5.0), Some("failure 102")),
        "an unmeasured disk isn't dated by its first failed measure, or gives another \
         reason than its last one's: {}",
        home.status()
    );
}

// A failing device fails the lookup of a folder as readily as its
// measure, and the guard watched only the disks whose folders it
// could look up at the step: such a disk left the status with what
// was held of it, and its warning was said again each time it came
// back. A folder that isn't there lies on no disk, and its disk is
// watched no longer.
#[test]
fn a_disk_whose_folder_cant_be_looked_up_stays_watched_as_it_was() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    // A link to itself is there and leads nowhere: looking it up
    // fails, and not as a folder that is gone.
    let scratch = home.root.join("scratch");
    fs::remove_dir(&scratch).unwrap();
    std::os::unix::fs::symlink(&scratch, &scratch).unwrap();
    free.store(0, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    guard.step(&after(start, 10.0), &CALM).unwrap();
    let held = home.status();
    fs::remove_file(&scratch).unwrap();
    guard.step(&after(start, 15.0), &CALM).unwrap();
    let told = |status: &serde_json::Value| {
        let disk = &status["filesystems"][0];
        (
            status["filesystems"].as_array().map(Vec::len),
            disk["free"].as_u64(),
            disk["unmeasured"]["since"].as_f64(),
        )
    };
    assert_eq!(
        (told(&held), told(&home.status())),
        (
            (Some(1), Some(room(10).free), Some(start + 5.0)),
            (Some(0), None, None)
        ),
        "a disk whose folder couldn't be looked up isn't held as last measured, or one \
         whose folder is gone is watched still: {held} then {}",
        home.status()
    );
}

// How fast a disk filled says nothing of it once no step can measure
// it: a forecast kept would count down on a disk nobody can see.
#[test]
fn a_disk_a_step_cant_measure_is_said_with_no_fill_or_forecast() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    // Filling for long enough to have a trend to tell.
    for (seconds, found) in [(0.0, 25), (400.0, 24), (800.0, 23)] {
        free.store(found, Ordering::Relaxed);
        guard.step(&after(start, seconds), &CALM).unwrap();
    }
    let told = |status: &serde_json::Value| {
        let disk = &status["filesystems"][0];
        ["fill_per_hour", "full_at", "forecast"].map(|key| disk[key].is_number())
    };
    let measured = home.status();
    free.store(0, Ordering::Relaxed);
    guard.step(&after(start, 805.0), &CALM).unwrap();
    assert_eq!(
        (told(&measured), told(&home.status())),
        ([true; 3], [false; 3]),
        "a disk measured filling isn't told with its fill, when it is full and when its \
         next band starts, or is still told with one at a step that can't measure it: \
         {measured} then {}",
        home.status()
    );
}

// A measure can fail at one step and read at the next. The room the
// status holds is as old as the first failure since the last measure
// that read, and not as the first of them all: said by that, a room
// measured five seconds back read as hours old.
#[test]
fn a_disk_unmeasured_again_is_said_since_the_first_failure_after_its_last_measure() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    for (seconds, found) in [(0.0, 10), (5.0, 0), (10.0, 12), (15.0, 0), (20.0, 0)] {
        free.store(found, Ordering::Relaxed);
        guard.step(&after(start, seconds), &CALM).unwrap();
    }
    let status = home.status();
    let disk = &status["filesystems"][0];
    assert_eq!(
        (disk["free"].as_u64(), disk["unmeasured"]["since"].as_f64()),
        (Some(room(12).free), Some(start + 15.0)),
        "a disk measured between two failures isn't held as that measure found it, said \
         as unmeasured since the first failure after it: {status}"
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
    guard.step(&after(start, 0.0), &CALM).unwrap();
    fails.store(true, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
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
    guard.step(&after(start, 0.0), &CALM).unwrap();
    // A step measures it after its pass: the pass's own measure is
    // the newer no longer.
    guard.step(&after(start, 5.0), &CALM).unwrap();
    let told = home.status()["notice"].clone();
    assert!(
        told["urgency"] == "critical" && home.status()["remeasured"] == true,
        "a critically full disk with nothing to clear, measured since its pass, isn't told \
         as critical: {}",
        home.status()
    );
    free.store(0, Ordering::Relaxed);
    guard.step(&after(start, 10.0), &CALM).unwrap();
    let blind = home.status()["notice"].clone();
    free.store(3, Ordering::Relaxed);
    guard.step(&after(start, 15.0), &CALM).unwrap();
    assert_eq!(
        (&blind, &home.status()["notice"]),
        (&told, &told),
        "a critically full disk's notice didn't stand through a step that couldn't measure \
         it and the step that measured it again"
    );
}

/// What a guard's process says on its standard error as it steps at
/// each of `steps`, the seconds it comes at and the MiB it finds
/// free, in the case `named`: of each line, whether it warns that a
/// measure fails, and what follows the failure's own words. None in
/// the process that does the stepping.
fn said_over(named: &str, steps: &[(f64, u64)]) -> Option<Vec<(bool, String)>> {
    if std::env::var(SAYING).is_ok_and(|asked| asked == named) {
        let (home, start) = (Home::new(), wall());
        let (mut guard, free) = watching(&home);
        for &(seconds, found) in steps {
            free.store(found, Ordering::Relaxed);
            guard.step(&after(start, seconds), &CALM).unwrap();
        }
        return None;
    }
    let said = crate::quests_unread::said_in(&format!("unmeasured::{named}"), SAYING, named);
    let fails = format!("{}disk-guard: measuring ", disk_guard::WARNING_LEVEL);
    let after = |line: &str| {
        line.split_once(": no room read; ")
            .map(|(_, after)| after.to_owned())
    };
    let told = |line: &str| {
        (
            line.starts_with(&fails),
            after(line).unwrap_or(line.to_owned()),
        )
    };
    Some(
        said.lines()
            .filter(|line| line.starts_with(&fails) || line.contains(" measures again: "))
            .map(told)
            .collect(),
    )
}

// Steps come five seconds apart, and the journal is what somebody
// reads when a disk has gone wrong: a measure that fails is said as
// it begins and not at every step, a read between two failures ends
// nothing, and its end is said once it has measured on for a minute.
#[test]
fn a_measure_that_fails_is_said_as_it_begins_and_once_it_measures_again() {
    let name = "a_measure_that_fails_is_said_as_it_begins_and_once_it_measures_again";
    let found = [10, 0, 0, 0, 10, 0, 10, 10, 10];
    let half_minutes = (0_u32..).map(|i| 30.0 * f64::from(i));
    let steps: Vec<_> = half_minutes.zip(found).collect();
    let Some(said) = said_over(name, &steps) else {
        return;
    };
    let again = " measures again: 4 steps went unread, the first at ";
    assert!(
        said.len() == 2
            && said[0] == (true, "it is held as last measured".to_owned())
            && !said[1].0
            && said[1].1.contains(again),
        "four measures that failed, with one that read among them, weren't said once as \
         they began and once when the disk had measured on for a minute: {said:?}"
    );
}

// Said the once, the line is weeks back in the journal while a disk
// goes on unmeasured: it is said again a day on, with how long it has
// been.
#[test]
fn a_measure_that_goes_on_failing_is_said_again_a_day_on() {
    let name = "a_measure_that_goes_on_failing_is_said_again_a_day_on";
    let steps = [(0.0, 10), (5.0, 0), (10.0, 0), (86_410.0, 0), (86_415.0, 0)];
    let Some(said) = said_over(name, &steps) else {
        return;
    };
    let on = "it is held as last measured, 3 steps unmeasured since ";
    assert!(
        said.len() == 2
            && said[0] == (true, "it is held as last measured".to_owned())
            && said[1].0
            && said[1].1.starts_with(on),
        "a measure failing for a day wasn't said as it began and once more a day on, with \
         the steps it had failed at: {said:?}"
    );
}

// A guard just started has measured nothing, so it holds a disk its
// first measure fails on as nothing: the line said the disk was held
// in its last band as the status dropped it.
#[test]
fn a_disk_nothing_has_measured_is_in_no_status_and_its_line_says_so() {
    let name = "a_disk_nothing_has_measured_is_in_no_status_and_its_line_says_so";
    let Some(said) = said_over(name, &[(0.0, 0), (5.0, 0)]) else {
        return;
    };
    let unheld = "nothing has measured it yet, so the status holds none of it";
    assert_eq!(
        said,
        [(true, unheld.to_owned())],
        "a disk whose first measure failed wasn't said once, as held by nothing"
    );
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    free.store(0, Ordering::Relaxed);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let status = home.status();
    assert_eq!(
        status["filesystems"].as_array().map(Vec::len),
        Some(0),
        "a disk nothing has measured is in the status with a room nobody found: {status}"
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
            "unmeasured": { "since": now - 9000.0, "why": "Input/output error (os error 5)" },
        }, {
            // A writer that says a measured disk's as null says no outage.
            "path": "/data", "band": "healthy", "free": 64_424_509_440_u64,
            "total": 107_374_182_400_u64, "unmeasured": null,
        }],
    });
    write_file(&machine.env.status, &status.to_string());
    let (code, out, _) = machine.run("status");
    // Half an hour either way of the two and a half it has lasted.
    let said: Vec<_> = out.split("unmeasured for ").skip(1).collect();
    let why = "m (Input/output error (os error 5))";
    assert!(
        code == 0 && said.len() == 1 && said[0].starts_with("2 h ") && said[0].contains(why),
        "status ended {code} without saying its one unmeasured disk as that, for how long \
         and why: {out}"
    );
}
