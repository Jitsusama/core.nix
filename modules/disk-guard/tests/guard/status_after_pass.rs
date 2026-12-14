//! What the status says of a disk once a pass of it ends, and whom a
//! guard then freezes: the disk as the pass's last measure found it,
//! and not as the step measured it before the pass.

use crate::daemon::{CALM, Home, Manager, tick, wall};
use crate::giving_way_steps::{resting, room};
use disk_guard::clock::Tick;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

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
// critically full, and the notice gave the room from before the pass.
// The same writer on the same disk is frozen where the pass leaves the
// disk critically full, so it is the pass's measure that spares it.
#[test]
fn no_writer_is_frozen_for_a_disk_the_steps_own_pass_brought_out_of_critically_full() {
    let told = |left: u64| {
        let (after_pass, _) = stepped(left);
        let disk = &after_pass["filesystems"][0];
        (
            after_pass["last"]["end"].as_str().map(str::to_owned),
            disk["band"].as_str().map(str::to_owned),
            disk["free"].as_u64(),
            after_pass["frozen"].as_array().map(Vec::len),
        )
    };
    let as_left = |band: &str, left: u64, frozen: usize| {
        let ended = Some("exhausted".to_owned());
        (
            ended,
            Some(band.to_owned()),
            Some(room(left).free),
            Some(frozen),
        )
    };
    assert_eq!(
        (told(4), told(12)),
        (
            as_left("critically-full", 4, 1),
            as_left("nearly-full", 12, 0)
        ),
        "a pass that ended short didn't leave its disk in the status as it last measured \
         it, with its writer frozen where that is critically full and not where it is \
         nearly full"
    );
    let (after_pass, after_step) = stepped(12);
    let body = after_pass["notice"]["body"].as_str();
    assert!(
        body.is_some_and(|body| body.contains("but only 12.0 MiB is free")),
        "what stands to be told of a pass that ended short gives its disk's room other \
         than as the pass left it: {after_pass}"
    );
    // The step after measures the disk itself, and its measure is the
    // one the status then holds.
    assert_eq!(
        (
            after_step["remeasured"].as_bool(),
            after_step["filesystems"][0]["free"].as_u64(),
            after_step["frozen"].as_array().map(Vec::len)
        ),
        (Some(true), Some(room(14).free), Some(0)),
        "a step didn't measure the disk after its pass, or froze a writer for a disk \
         nearly full: {after_step}"
    );
}

/// The status after the step whose pass, clearing all it may of a
/// critically full disk a writer fills, leaves it `left` MiB of 100
/// free, and after the step that follows, which measures 14.
fn stepped(left: u64) -> (serde_json::Value, serde_json::Value) {
    let home = Home::new();
    let manager = Manager::default();
    let mut guard = home.guard(resting(&home));
    guard.freeze_with(Box::new(manager));
    let found = Arc::new(AtomicU64::new(10));
    let (read, out) = (Arc::clone(&found), home.root.join("scratch/one/out"));
    // What a step is to find, until the cold entry has gone: then what
    // its pass left, at the step it went in.
    guard.measure_with(Arc::new(move |_| {
        let step = read.load(Ordering::Relaxed);
        Ok(room(if step == 3 && !out.exists() {
            left
        } else {
            step
        }))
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
    let half_minutes = |i: f64| Tick {
        wall: start + 30.0 * i,
        monotonic: 3600.0 + 30.0 * i,
        ..tick()
    };
    // Its pass finds nothing to take, and who writes is read.
    guard.step(&half_minutes(0.0), &CALM).unwrap();
    // Half a minute on it has written two gigabytes and the disk is
    // critically full, which ends the first pass's rest, with one
    // cold entry for the step's pass.
    home.cold_scratch("one");
    found.store(3, Ordering::Relaxed);
    home.writer(700, &app, 2 << 30);
    guard.step(&half_minutes(1.0), &CALM).unwrap();
    let after_pass = home.status();
    home.writer(700, &app, 4 << 30);
    found.store(14, Ordering::Relaxed);
    guard.step(&half_minutes(2.0), &CALM).unwrap();
    (after_pass, home.status())
}
