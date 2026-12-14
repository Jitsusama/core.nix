//! What a guard holds of a disk once a pass of it ends: the disk as
//! the pass's last measure found it, and not as the step measured it
//! before the pass.

use crate::daemon::{CALM, Home, Manager, tick, wall};
use crate::giving_way_steps::{resting, room};
use disk_guard::clock::Tick;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

// A step measures its disk before any pass of it. Held as the step
// found it, a disk whose pass had just cleared it was said, until the
// next step, to have the room it had before: «free now» in the notice
// of the room made was the figure from before anything was cleared.
#[test]
fn a_pass_that_made_room_leaves_its_disk_in_the_status_as_it_last_measured_it() {
    let home = Home::new();
    let out = home.cold_scratch("one").join("out");
    let mut guard = home.guard(resting(&home));
    // Nearly full while the cold entry stands, and roomy once it's gone.
    guard.measure_with(Arc::new(move |_| {
        Ok(room(if out.exists() { 10 } else { 60 }))
    }));
    guard.step(&tick(), &CALM).unwrap();
    let status = home.status();
    let disk = &status["filesystems"][0];
    assert_eq!(
        (
            status["last"]["end"].as_str(),
            status["last"]["measured"].as_str(),
            disk["band"].as_str(),
            disk["free"].as_u64(),
            status["remeasured"].is_null()
        ),
        (
            Some("reached"),
            Some("nearly-full"),
            Some("healthy"),
            Some(room(60).free),
            true
        ),
        "a pass didn't make room on a nearly full disk, or the status holds the disk as the \
         step measured it before the pass: {status}"
    );
}

// A writer is frozen for a critically full disk whose last pass found
// nothing left. By the step's measure from before the pass, the writer
// was frozen at the very step whose pass had brought its disk out of
// critically full.
#[test]
fn no_writer_is_frozen_for_a_disk_the_steps_own_pass_brought_out_of_critically_full() {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(resting(&home));
    guard.freeze_with(Box::new(manager));
    let short = Arc::new(AtomicBool::new(false));
    let (read, out) = (Arc::clone(&short), home.root.join("scratch/one/out"));
    // Nearly full until it's said short, then critically full while
    // the cold entry stands and nearly full once it's gone.
    guard.measure_with(Arc::new(move |_| {
        let free = match (read.load(Ordering::Relaxed), out.exists()) {
            (false, _) => 10,
            (true, true) => 3,
            (true, false) => 12,
        };
        Ok(room(free))
    }));
    let me = unsafe { libc::geteuid() };
    let app = format!("/user.slice/user-{me}.slice/user@{me}.service/app.slice/app-dd.scope");
    let start = wall();
    // A guard watches the disk of a source whose folder is there.
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    home.writer(700, &app, 0);
    // What a pass reads of each before it takes a thing: where it
    // sits, what it holds open and what it maps. Unread, either would
    // keep the entry.
    let proc = home.root.join("proc");
    fs::create_dir_all(proc.join("701/fd")).unwrap();
    for pid in [700, 701] {
        crate::procs::link(&proc, &format!("{pid}/cwd"), "/");
        crate::procs::text(&proc, &format!("{pid}/maps"), "");
    }
    let first = Tick {
        wall: start,
        ..tick()
    };
    // Its pass finds nothing to take, and who writes is read.
    guard.step(&first, &CALM).unwrap();
    // Half a minute on it has written two gigabytes and the disk is
    // critically full, which ends the first pass's rest, with one
    // cold entry for the step's pass.
    home.cold_scratch("one");
    short.store(true, Ordering::Relaxed);
    home.writer(700, &app, 2 << 30);
    let later = Tick {
        wall: start + 30.0,
        monotonic: 3630.0,
        ..tick()
    };
    guard.step(&later, &CALM).unwrap();
    let status = home.status();
    let disk = &status["filesystems"][0];
    assert_eq!(
        (
            status["last"]["end"].as_str(),
            status["last"]["band"].as_str(),
            disk["band"].as_str(),
            disk["free"].as_u64(),
            status["frozen"].as_array().map(Vec::len)
        ),
        (
            Some("exhausted"),
            Some("critically-full"),
            Some("nearly-full"),
            Some(room(12).free),
            Some(0)
        ),
        "a pass on a critically full disk didn't end short with the disk nearly full, or \
         its writer was frozen by the step's measure from before the pass: {status}"
    );
    // The step after measures the disk nearly full itself, and freezes
    // nobody either.
    home.writer(700, &app, 4 << 30);
    let last = Tick {
        wall: start + 60.0,
        monotonic: 3660.0,
        ..tick()
    };
    guard.step(&last, &CALM).unwrap();
    let status = home.status();
    assert_eq!(
        (
            status["remeasured"].as_bool(),
            status["frozen"].as_array().map(Vec::len)
        ),
        (Some(true), Some(0)),
        "a step didn't measure the disk after its pass, or froze a writer for a disk \
         nearly full: {status}"
    );
}
