//! A disk a step can't measure: what the status holds of it, what the
//! desktop is told, and the lines the guard's process says.

use crate::cli::{Machine, write_file};
use crate::daemon::{CALM, Home, wall};
use crate::giving_way_steps::{resting, room};
use crate::surveying::after;
use disk_guard::daemon::Guard;
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Set where a case runs again to say its lines, to the name of the
/// telling it is to make.
const SAYING: &str = "DISK_GUARD_TEST_UNMEASURED_SAYS";

/// A guard of one disk, and the MiB of its 100 a measure finds free:
/// none stands for a disk that can't be measured.
pub(crate) fn watching(home: &Home) -> (Guard, Arc<AtomicU64>) {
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

// How fast a disk filled says nothing of it once no step can measure
// it: a forecast kept would count down on a disk nobody can see.
#[test]
fn a_disk_a_step_cant_measure_is_said_with_no_fill_or_forecast() {
    let (measured, after) = forecasts_about(|guard, start| {
        guard.step(&after(start, 805.0), &CALM).unwrap();
    });
    assert_eq!(
        (told(&measured), told(&after)),
        ([true; 3], [false; 3]),
        "a disk measured filling isn't told with its fill, when it is full and when its \
         next band starts, or is still told with one at a step that can't measure it: \
         {measured} then {after}"
    );
}

/// Whether a status tells its first disk's fill, when it is full and
/// when its next band starts.
fn told(status: &serde_json::Value) -> [bool; 3] {
    let disk = &status["filesystems"][0];
    ["fill_per_hour", "full_at", "forecast"].map(|key| disk[key].is_number())
}

/// The status of a disk that filled for long enough to have a trend
/// to tell, and the one after its measure failed and `unmeasured` ran.
fn forecasts_about(
    unmeasured: impl FnOnce(&mut Guard, f64),
) -> (serde_json::Value, serde_json::Value) {
    forecasts_from(wall(), unmeasured)
}

/// The same, of a disk whose steps began at `start`.
fn forecasts_from(
    start: f64,
    unmeasured: impl FnOnce(&mut Guard, f64),
) -> (serde_json::Value, serde_json::Value) {
    let home = Home::new();
    let (mut guard, free) = watching(&home);
    for (seconds, found) in [(0.0, 25), (400.0, 24), (800.0, 23)] {
        free.store(found, Ordering::Relaxed);
        guard.step(&after(start, seconds), &CALM).unwrap();
    }
    let measured = home.status();
    free.store(0, Ordering::Relaxed);
    unmeasured(&mut guard, start);
    (measured, home.status())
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
    // A step after its pass measures it: the pass's measure is the newer no longer.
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

/// What a guard of one disk does in a case that says its lines: a
/// step at the seconds it comes at, one that writes no status
/// besides, or a beat, each with the MiB its measure finds free, the
/// going of its folder, or its disk's leaving the place it is at.
pub(crate) enum Does {
    Steps(f64, u64),
    Unwritten(f64, u64),
    Beats(u64),
    Goes,
    Leaves,
}

/// What a guard's process says on its standard error of its
/// measures as it does each of `does` in the case `named`, its
/// module among the name: of each line, whether it warns that a
/// measure fails, and what follows the failure's own words. None in
/// the process that does them.
pub(crate) fn said_through(named: &str, does: &[Does]) -> Option<Vec<(bool, String)>> {
    all_said_through(named, does).map(|said| measures_said(&said))
}

/// The threads of the measures of what holds the disks a case's
/// guard began, for the case to see ended.
type Began = Arc<Mutex<Vec<JoinHandle<()>>>>;

/// A starter that keeps each measure's thread for the case, which
/// sees it ended (`ended`) once the step that began it has, so the
/// step after takes the measure in and no later one does. The guard's
/// own thread reads at idle priority, and among a machine's busy
/// tests ends whenever it is given a turn: a case that holds a later
/// step to writing nothing would stand on that turn. The guard is
/// handed a thread that has ended, since all it asks of the thread is
/// whether it has.
fn kept() -> (crate::holders_owed::Starter, Began) {
    let began = Began::default();
    let keeps = Arc::clone(&began);
    let starts: crate::holders_owed::Starter = Arc::new(move |job| {
        let reads = std::thread::Builder::new().spawn(job)?;
        keeps.lock().unwrap().push(reads);
        let over = std::thread::Builder::new().spawn(|| {})?;
        while !over.is_finished() {
            std::thread::yield_now();
        }
        Ok(over)
    });
    (starts, began)
}

/// Sees each measure `began` holds ended.
fn ended(began: &Began) {
    for reads in began.lock().unwrap().drain(..) {
        reads.join().unwrap();
    }
}

/// All a guard's process says on its standard error as it does each
/// of `does` in the case `named`, its module among the name. None in
/// the process that does them.
pub(crate) fn all_said_through(named: &str, does: &[Does]) -> Option<String> {
    if std::env::var(SAYING).is_ok_and(|asked| asked == named) {
        let (home, start) = (Home::new(), wall());
        let (mut guard, free) = watching(&home);
        let (starts, began) = kept();
        guard.measure_started_by(starts);
        let mut beat = guard.beating();
        for does in does {
            match *does {
                Does::Steps(seconds, found) => {
                    free.store(found, Ordering::Relaxed);
                    guard.step(&after(start, seconds), &CALM).unwrap();
                    ended(&began);
                }
                Does::Unwritten(seconds, found) => {
                    free.store(found, Ordering::Relaxed);
                    let before = home.status();
                    guard.step(&after(start, seconds), &CALM).unwrap();
                    ended(&began);
                    assert_eq!(
                        home.status(),
                        before,
                        "the step wrote a status, which the case means it not to"
                    );
                }
                Does::Beats(found) => {
                    free.store(found, Ordering::Relaxed);
                    beat();
                }
                Does::Goes => fs::remove_dir_all(home.root.join("scratch")).unwrap(),
                Does::Leaves => guard.lookup_with(crate::beats_told::elsewhere()),
            }
        }
        return None;
    }
    let said = crate::said_in(named, SAYING, named);
    assert!(
        !said.contains(" ended without a word, "),
        "a measure wasn't seen ended before the step after it, which took it as failed: {said}"
    );
    Some(said)
}

/// Of each line in `said` that tells of a measure: whether it warns
/// that one fails, and what follows the failure's own words.
pub(crate) fn measures_said(said: &str) -> Vec<(bool, String)> {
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
    said.lines()
        .filter(|line| line.starts_with(&fails) || line.contains(" measures again: "))
        .map(told)
        .collect()
}

/// What a guard's process says of its measures as it steps at each
/// of `steps`, the seconds it comes at and the MiB it finds free, in
/// the case `named` here.
fn said_over(named: &str, steps: &[(f64, u64)]) -> Option<Vec<(bool, String)>> {
    let does: Vec<_> = (steps.iter())
        .map(|&(seconds, found)| Does::Steps(seconds, found))
        .collect();
    said_through(&format!("unmeasured::{named}"), &does)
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
    let steps = [(0.0, 0), (5.0, 0), (86_405.0, 0), (86_410.0, 0)];
    let Some(said) = said_over(name, &steps) else {
        return;
    };
    let unheld = "nothing has measured it yet, so the status holds none of it";
    let on = format!("{unheld}, 3 steps unmeasured since ");
    assert!(
        said.len() == 2
            && said[0] == (true, unheld.to_owned())
            && said[1].0
            && said[1].1.starts_with(&on),
        "a disk whose first measure failed wasn't said as held by nothing, as that began \
         and once more a day on: {said:?}"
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
        }, {
            // One that says neither since when nor why says an outage.
            "path": "/build", "band": "filling", "free": 32_212_254_720_u64,
            "total": 107_374_182_400_u64, "unmeasured": {},
        }],
    });
    write_file(&machine.env.status, &status.to_string());
    let (code, out, _) = machine.run("status");
    // Half an hour either way of the two and a half it has lasted.
    let said: Vec<_> = out.split("unmeasured for ").skip(1).collect();
    let why = "m (Input/output error (os error 5))";
    assert!(
        code == 0
            && said.len() == 2
            && said[0].starts_with("2 h ")
            && said[0].contains(why)
            && said[1].starts_with("a time unsaid (?)"),
        "status ended {code} without saying each of its two unmeasured disks as that, \
         the one for how long and why and the other with neither said: {out}"
    );
}

/// A guard whose step measured its disk and whose beat then couldn't,
/// with its home, the room a measure finds and when it began.
fn unmeasured_at_a_beat() -> (Home, Guard, Arc<AtomicU64>, f64) {
    let (home, start) = (Home::new(), wall());
    let (mut guard, free) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    free.store(0, Ordering::Relaxed);
    guard.beating()();
    (home, guard, free, start)
}

/// What a status says of its first disk: its free bytes, since when it
/// is unmeasured and why.
pub(crate) fn held(status: &serde_json::Value) -> (Option<u64>, Option<f64>, Option<String>) {
    let disk = &status["filesystems"][0];
    let why = disk["unmeasured"]["why"].as_str().map(str::to_owned);
    (
        disk["free"].as_u64(),
        disk["unmeasured"]["since"].as_f64(),
        why,
    )
}

// A pass runs for up to two hours, and through it only the beats
// write the status. A beat whose measure failed left the disk as it
// stood, so its room read as measured for as long as the pass ran.
#[test]
fn a_beat_that_cant_measure_a_disk_says_it_unmeasured_as_last_measured() {
    let (home, _, _, start) = unmeasured_at_a_beat();
    let (by, status) = (wall(), home.status());
    let (left, since, why) = held(&status);
    let disk = &status["filesystems"][0];
    let says = " can't be measured; it was nearly full, with 10.0 MiB free when last measured.";
    let ends = |said: &serde_json::Value| said.as_str().is_some_and(|said| said.ends_with(says));
    assert_eq!(
        (
            (left, disk["band"].as_str()),
            since.is_some_and(|since| start <= since && since <= by),
            why.as_deref(),
            ends(&disk["says"]) && ends(&status["says"])
        ),
        (
            (Some(room(10).free), Some("nearly-full")),
            true,
            Some("no room read"),
            true
        ),
        "a beat that couldn't measure a disk doesn't say it unmeasured since then, in \
         its sentence and the machine's, with why and the room and band it last had: \
         {status}"
    );
}

// Beats come every few seconds: the room held is as old as the first
// of them that failed, and why is the last one's, as a step says it.
#[test]
fn a_disk_beats_cant_measure_is_said_since_the_first_and_why_by_the_last() {
    let (home, start) = (Home::new(), wall());
    let (mut guard, _) = watching(&home);
    let failing = Arc::new(AtomicU64::new(0));
    let fails = Arc::clone(&failing);
    guard.measure_with(Arc::new(move |_| match fails.load(Ordering::Relaxed) {
        0 => Ok(room(10)),
        tried => Err(std::io::Error::other(format!("failed at try {tried}"))),
    }));
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let mut said = Vec::new();
    for tried in [1, 2] {
        failing.store(tried, Ordering::Relaxed);
        guard.beating()();
        said.push(held(&home.status()));
    }
    let (first, second) = (&said[0], &said[1]);
    assert_eq!(
        (first.1.is_some(), first.1 == second.1, second.2.as_deref()),
        (true, true, Some("failed at try 2")),
        "a second beat that couldn't measure a disk moved since when it is unmeasured, \
         or kept why the first failed: {said:?}"
    );
}

// A beat's measure that reads is one, whichever beat or step couldn't.
#[test]
fn a_beat_that_measures_a_disk_again_says_it_measured() {
    let (home, guard, free, _) = unmeasured_at_a_beat();
    let unmeasured = held(&home.status()).1.is_some();
    free.store(12, Ordering::Relaxed);
    guard.beating()();
    assert_eq!(
        (unmeasured, held(&home.status())),
        (true, (Some(room(12).free), None, None)),
        "a beat that measured a disk again, after one that said it unmeasured, left it \
         unmeasured, or with its old room: {}",
        home.status()
    );
}

// One read that fails among beats that measure is no rare thing, and
// a beat has no fill to work a forecast out from: with what the
// failed beat dropped gone for good, a filling disk had no time
// until full for the rest of a pass of two hours.
#[test]
fn a_beat_that_measures_again_says_the_fill_a_failed_beat_set_aside() {
    let (measured, after) = forecasts_about(|guard, _| {
        guard.beating()();
        guard.measure_with(Arc::new(|_| Ok(room(23))));
        guard.beating()();
    });
    // What is left until the next band only counts down: said as the
    // moment it was set aside by, it would be years.
    let left = |status: &serde_json::Value| status["filesystems"][0]["forecast"].as_f64();
    assert_eq!(
        (told(&after), fills(&after), left(&after) <= left(&measured)),
        ([true; 3], fills(&measured), true),
        "a beat that measured a disk again, after one that couldn't, doesn't tell the \
         fill, when it is full and when its next band starts as before: {measured} \
         then {after}"
    );
}

/// A disk's fill an hour and when it is full, as a status tells them.
fn fills(status: &serde_json::Value) -> (serde_json::Value, serde_json::Value) {
    let disk = &status["filesystems"][0];
    (disk["fill_per_hour"].clone(), disk["full_at"].clone())
}

// A step's write is what the next beat starts from: one between the
// beat that failed and the beat that measures, as a pass being told
// makes, took what was set aside with it.
#[test]
fn a_step_that_writes_between_two_beats_keeps_the_fill_a_failed_beat_set_aside() {
    let (measured, after) = forecasts_about(|guard, start| {
        guard.beating()();
        guard.step(&after(start, 805.0), &CALM).unwrap();
        guard.measure_with(Arc::new(|_| Ok(room(23))));
        guard.beating()();
    });
    assert_eq!(
        (told(&after), fills(&after)),
        ([true; 3], fills(&measured)),
        "a beat that measured a disk again doesn't tell its fill and forecasts as \
         before, where a step that couldn't measure either wrote since the beat that \
         couldn't: {measured} then {after}"
    );
}

// A step's measure fails once too, and the pass it then runs on
// another disk keeps the next step hours away: with nothing set
// aside at its write, no beat that measured the disk since had a
// fill to say until that pass ended.
#[test]
fn a_beat_that_measures_again_says_the_fill_a_failed_step_set_aside() {
    let (measured, after) = forecasts_about(|guard, start| {
        guard.step(&after(start, 4400.0), &CALM).unwrap();
        guard.measure_with(Arc::new(|_| Ok(room(23))));
        guard.beating()();
    });
    // The last step that read comes 800 seconds ahead of the beat's
    // own clock and the one that couldn't an hour after it, and what
    // is left until the next band is counted from the read: more
    // than the read said by up to those 800 seconds, and not by the
    // hour to the step that couldn't.
    let left = |status: &serde_json::Value| status["filesystems"][0]["forecast"].as_f64();
    let ahead = left(&measured).map(|left| left + 800.0);
    let counted = left(&measured) < left(&after) && left(&after) <= ahead;
    assert_eq!(
        (told(&after), fills(&after), counted),
        ([true; 3], fills(&measured), true),
        "a beat that measured a disk again, after a step that couldn't, doesn't tell \
         its fill and when it is full as the last step to measure it did, or counts \
         what is left until its next band from the step that couldn't: {measured} \
         then {after}"
    );
}

// The two hours a step's fill set aside is said again for run from
// the first of its measures to fail. A pass keeps the step before
// it hours back: run from that step's read, one failed measure
// after a long pass left the disk no fill through the pass after
// it. Steps that fail for longer than the two hours do drop it.
#[test]
fn a_steps_fill_set_aside_is_said_for_two_hours_from_its_first_failure() {
    let said = |failed: &'static [f64]| {
        let (measured, after) = forecasts_from(wall() - 12_000.0, |guard, start| {
            for seconds in failed {
                guard.step(&after(start, *seconds), &CALM).unwrap();
            }
            guard.measure_with(Arc::new(|_| Ok(room(23))));
            guard.beating()();
        });
        let fill = after["filesystems"][0]["fill_per_hour"].clone();
        (fill.is_number(), fill == fills(&measured).0)
    };
    assert_eq!(
        (said(&[12_000.0]), said(&[3000.0, 12_000.0])),
        ((true, true), (false, false)),
        "a beat that measured a disk again doesn't say the fill of three hours back \
         after one step that couldn't measure it, or says it after steps that \
         couldn't for more than two hours"
    );
}

// The fill set aside is one disk's: said of whatever answers at the
// path, it is a forecast of something nobody measured.
#[test]
fn a_fill_set_aside_isnt_said_of_another_disk() {
    let (_, another) = forecasts_about(|guard, _| {
        guard.beating()();
        let twice = disk_guard::band::Space {
            total: 2 * room(23).total,
            ..room(23)
        };
        guard.measure_with(Arc::new(move |_| Ok(twice)));
        guard.beating()();
    });
    assert_eq!(
        (
            told(&another),
            another["filesystems"][0]["unmeasured"].is_null()
        ),
        ([false; 3], true),
        "a beat that measured again left the disk unmeasured, or said the fill set \
         aside of a disk twice the size: {another}"
    );
}

/// A guard whose steps measured its disk from `start` and whose beat
/// then couldn't, with its home and the room a measure finds. A beat
/// reads the clock itself, so a `start` an hour ahead tells a step's
/// time from a beat's in what the status says.
fn stepped_then_unmeasured_at_a_beat(start: f64) -> (Home, Guard, Arc<AtomicU64>) {
    let home = Home::new();
    let (mut guard, free) = watching(&home);
    // Twice, so the step after the beat finds nothing new to write
    // but what the beat said.
    guard.step(&after(start, 0.0), &CALM).unwrap();
    guard.step(&after(start, 5.0), &CALM).unwrap();
    free.store(0, Ordering::Relaxed);
    guard.beating()();
    (home, guard, free)
}

// A step writes what is news beside its own last write, and a beat's
// word is in the file alone: a step that measured the disk as it had
// before left it said unmeasured until the next beat, half a minute.
#[test]
fn a_step_that_measures_a_disk_a_beat_couldnt_says_it_measured_at_once() {
    let start = wall() + 3600.0;
    let (home, mut guard, free) = stepped_then_unmeasured_at_a_beat(start);
    let unmeasured = held(&home.status()).1.is_some();
    free.store(10, Ordering::Relaxed);
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        (unmeasured, held(&home.status())),
        (true, (Some(room(10).free), None, None)),
        "a step that measured a disk, after a beat that said it unmeasured, left it \
         said unmeasured: {}",
        home.status()
    );
}

// The beat and the step each find the same failure: dated by the
// step's own first, the outage read as newer than the room beside it.
#[test]
fn a_step_that_cant_measure_a_disk_a_beat_couldnt_keeps_since_when() {
    let start = wall() + 3600.0;
    let (home, mut guard, _) = stepped_then_unmeasured_at_a_beat(start);
    let beat = held(&home.status()).1;
    guard.measure_with(Arc::new(|_| {
        Err(std::io::Error::other("no room at a step"))
    }));
    guard.step(&after(start, 10.0), &CALM).unwrap();
    let (_, stepped, why) = held(&home.status());
    assert_eq!(
        (
            beat.is_some_and(|since| since < start),
            stepped,
            why.as_deref()
        ),
        (true, beat, Some("no room at a step")),
        "a step that couldn't measure a disk a beat had said unmeasured moved since \
         when it is, or didn't say why its own measure failed: {}",
        home.status()
    );
}

// What a beat can't measure fills as nobody knows: its trend and its
// forecasts go at the beat, as they do at a step.
#[test]
fn a_disk_a_beat_cant_measure_is_said_with_no_fill_or_forecast() {
    let (measured, after) = forecasts_about(|guard, _| guard.beating()());
    assert_eq!(
        (told(&measured), told(&after)),
        ([true; 3], [false; 3]),
        "a disk measured filling isn't told with its fill and forecasts, or is still \
         told with one after a beat that couldn't measure it: {measured} then {after}"
    );
}
