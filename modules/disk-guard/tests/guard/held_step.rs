//! A step held at its own measure of a disk: what the heartbeat's
//! thread does with the status meanwhile, and what the guard says
//! of the disk that holds it.

use crate::daemon::{CALM, Home, wall};
use crate::giving_way_steps::{resting, room};
use crate::surveying::after;
use crate::unmeasured::{held, watching};
use disk_guard::daemon::Guard;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};

/// Set in the process whose lines a case reads, to the case's name.
const SAYING: &str = "DISK_GUARD_TEST_HELD_STEP_SAYS";

type Beat = Box<dyn FnMut() + Send>;

/// How many measures were made by the end of the heartbeat's two
/// beats within the step's own, and the heartbeat the status file
/// said then.
type Within = Arc<Mutex<Option<(u64, Option<f64>)>>>;

/// The heartbeat the status file at `written` says, none where
/// there is no file.
fn heartbeat_of(written: &Path) -> Option<f64> {
    let said = fs::read_to_string(written).ok()?;
    let said: serde_json::Value = serde_json::from_str(&said).ok()?;
    said["heartbeat"].as_f64()
}

/// Has the next measure `guard` makes stay out for two beats of the
/// heartbeat's thread, each made within it: the one order of the
/// two threads in which the step is out at each beat, made on one
/// thread so that no clock decides it.
fn held_for_two_beats(home: &Home, guard: &mut Guard) -> Within {
    let beats: Arc<Mutex<Option<Beat>>> = Arc::default();
    let (made, within) = (Arc::new(AtomicU64::new(0)), Within::default());
    let (out, found, written) = (
        Arc::clone(&beats),
        Arc::clone(&within),
        home.root.join("status.json"),
    );
    guard.measure_with(Arc::new(move |_| {
        made.fetch_add(1, Ordering::Relaxed);
        let beat = out.lock().unwrap().take();
        if let Some(mut beat) = beat {
            beat();
            beat();
            let by_then = (made.load(Ordering::Relaxed), heartbeat_of(&written));
            *found.lock().unwrap() = Some(by_then);
        }
        Ok(room(12))
    }));
    *beats.lock().unwrap() = Some(guard.beats());
    within
}

/// Steps the guard of `case`, its module named, through a measure
/// two heartbeats long, and asserts the status file went unstamped
/// within it and the disk was named once. A guard that `stepped`
/// before has a status of its own; one that hadn't finds the one
/// the last guard left.
fn held_at_a_step(case: &str, stepped: bool) {
    let (home, start) = (Home::new(), wall());
    let (mut guard, _) = watching(&home);
    let written = home.root.join("status.json");
    if stepped {
        guard.step(&after(start, 0.0), &CALM).unwrap();
    } else {
        fs::write(&written, r#"{"heartbeat": 1.0, "filesystems": []}"#).unwrap();
    }
    let stamped = heartbeat_of(&written);
    let within = held_for_two_beats(&home, &mut guard);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    let within = within.lock().unwrap().take();
    let status = home.status();
    let after_it = (
        held(&status).0,
        status["heartbeat"].as_f64() > stamped && stamped.is_some(),
    );
    assert_eq!(
        (within, after_it),
        (Some((1, stamped)), (Some(room(12).free), true)),
        "the heartbeat's thread stamped the status while the step was out on its own \
         measure, or measured the disk the step was out on; or the step that was \
         held wrote no status of its own with what it read: {status}"
    );
    if std::env::var(SAYING).is_ok_and(|asked| asked == case) {
        return;
    }
    let said = crate::said_in(case, SAYING, case);
    let said: Vec<_> = (said.lines())
        .filter(|line| line.contains(" answered a measure ") || line.contains(" its measure "))
        .collect();
    let warns = disk_guard::WARNING_LEVEL;
    let disk = status["filesystems"][0]["path"]
        .as_str()
        .unwrap_or_default();
    let waits = "; until it does the guard's steps wait on it, and its status goes unstamped";
    assert!(
        said.len() == 2
            && said[0].starts_with(&format!(
                "{warns}disk-guard: {disk} hasn't answered a measure for "
            ))
            && said[0].ends_with(waits)
            && said[1].starts_with(&format!("disk-guard: {disk} answered its measure after ")),
        "two heartbeats made while the step was out on its own measure didn't say \
         once, as a warning, that {disk} hadn't answered and what waits on it, with \
         one line after as it did: {said:?}"
    );
}

// A guard with no pass at work measures each disk itself at every
// step, and waits there for one that won't answer. That measure
// was held as out by nothing: the heartbeat's thread asked the disk
// too and went out after it, or stamped the status all the while,
// and no line said which disk held the guard. The step's own is
// out as a pacer's beat is: the status goes unstamped until the
// desktop calls the guard silent, and the second heartbeat to find
// it so names the disk.
#[test]
fn an_idle_guard_held_at_its_measure_goes_unstamped_and_names_the_disk() {
    let name = "held_step::an_idle_guard_held_at_its_measure_goes_unstamped_and_names_the_disk";
    held_at_a_step(name, true);
}

// A pass measures its own disk as it works, and waits there as a
// step does at its start. Held as out by nothing, a pass a silent
// disk kept at its measure was stamped as at work by the
// heartbeat's thread for as long as the disk was silent.
#[test]
fn a_pass_held_at_a_measure_of_its_disk_goes_unstamped() {
    let home = Home::new();
    let out = home.cold_scratch("one").join("out");
    let mut guard = home.guard(resting(&home));
    let beats: Arc<Mutex<Option<Beat>>> = Arc::default();
    let stamps = Arc::new(Mutex::new(Vec::new()));
    let (within, found, written) = (
        Arc::clone(&beats),
        Arc::clone(&stamps),
        home.root.join("status.json"),
    );
    guard.measure_with(Arc::new(move |_| {
        if out.exists() {
            return Ok(room(10));
        }
        // Once the entry went, each measure of the pass's is out
        // for a heartbeat, which is made within none of its own.
        let beat = within.lock().unwrap().take();
        if let Some(mut beat) = beat {
            let before = heartbeat_of(&written);
            beat();
            let unstamped = before.is_some() && heartbeat_of(&written) == before;
            found.lock().unwrap().push(unstamped);
            *within.lock().unwrap() = Some(beat);
        }
        Ok(room(60))
    }));
    *beats.lock().unwrap() = Some(guard.beats());
    guard.step(&after(wall(), 0.0), &CALM).unwrap();
    let stamps = stamps.lock().unwrap().clone();
    let status = home.status();
    assert!(
        !stamps.is_empty() && stamps.iter().all(|unstamped| *unstamped),
        "a pass made no measure of its disk once its entry went, or the heartbeat's \
         thread stamped the status while one was out, true where it didn't: \
         {stamps:?}, of {status}"
    );
    assert_eq!(
        (status["last"]["end"].as_str(), held(&status).0),
        (Some("reached"), Some(room(60).free)),
        "a pass held at its measures for a heartbeat each didn't end as it would \
         have, with the room it read: {status}"
    );
}

// Until a guard has a status of its own the heartbeat's thread
// stamps the one the last guard left, and finds out only the disks
// a status says. A first step held at its measure was so stamped
// as at work for as long as its disk was silent, and its disk, in
// no status yet, was never named.
#[test]
fn a_first_step_held_at_its_measure_stamps_nothing_and_names_the_disk() {
    let name = "held_step::a_first_step_held_at_its_measure_stamps_nothing_and_names_the_disk";
    held_at_a_step(name, false);
}

/// The thread a case makes the heartbeat's beat on, by its name.
const BEATS: &str = "held-step-heartbeat";

// The step gives up no measure, so where the heartbeat's thread is
// first to a disk that won't answer the step goes out on it after,
// and no beat is left to count the disk out: the guard went silent
// with no line of which disk. The step says so as it goes. The
// heartbeat's beat is made on a thread of its own and held at its
// measure until the step has made its own, by words passed between
// the two: no clock orders them.
#[test]
fn a_step_that_follows_the_heartbeat_out_names_the_disk_as_it_goes() {
    let name = "held_step::a_step_that_follows_the_heartbeat_out_names_the_disk_as_it_goes";
    let (home, start) = (Home::new(), wall());
    let (mut guard, _) = watching(&home);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let (goes, went) = mpsc::channel();
    let (answers, answered) = mpsc::channel::<()>();
    let (out, until) = (Mutex::new(goes.clone()), Mutex::new(answered));
    guard.measure_with(Arc::new(move |_| {
        if std::thread::current().name() == Some(BEATS) {
            // Held until the step is over, and at no measure after.
            out.lock().unwrap().send(true).unwrap();
            until.lock().unwrap().recv().ok();
        }
        Ok(room(12))
    }));
    let mut beat = guard.beats();
    let beating = std::thread::Builder::new()
        .name(BEATS.to_owned())
        .spawn(move || {
            // For a beat that made no measure, or unwound before
            // one, so the case fails and doesn't wait for good.
            let _ended = Ended(goes);
            beat();
        })
        .unwrap();
    let out_first = went.recv().unwrap();
    guard.step(&after(start, 5.0), &CALM).unwrap();
    answers.send(()).unwrap();
    drop(answers);
    beating.join().unwrap();
    let status = home.status();
    assert_eq!(
        (out_first, held(&status).0),
        (true, Some(room(12).free)),
        "the heartbeat's beat measured no disk; or the step that followed it out, \
         or the beat once it was answered, wrote no status with what was read: {status}"
    );
    if std::env::var(SAYING).is_ok_and(|asked| asked == name) {
        return;
    }
    let said = crate::said_in(name, SAYING, name);
    let said: Vec<_> = (said.lines())
        .filter(|line| line.contains(" the heartbeat's measure ") || line.contains(" its measure "))
        .collect();
    let disk = status["filesystems"][0]["path"]
        .as_str()
        .unwrap_or_default();
    // Which of its lines the step says is by how long the
    // heartbeat's measure had been out, which is the machine's to
    // say: each names the disk and what follows if it won't answer.
    let follows = |line: &&str| {
        line.contains(&format!(" {disk}"))
            && line.contains(" the step ")
            && line.ends_with("the guard does nothing, and its status goes unstamped")
    };
    let answers = format!("disk-guard: {disk} answered its measure after ");
    assert!(
        said.first().is_some_and(follows)
            && said.iter().skip(1).all(|line| line.starts_with(&answers))
            && said.len() <= 2,
        "a step that went out on {disk} behind the heartbeat's thread didn't say once \
         that the heartbeat's measure of the disk was out and that the step asks it \
         too, with no line after but the heartbeat's measure answering: {said:?}"
    );
}

/// Says, as the heartbeat's thread ends however it ends, that it
/// is at no measure.
struct Ended(mpsc::Sender<bool>);

impl Drop for Ended {
    fn drop(&mut self) {
        self.0.send(false).ok();
    }
}
