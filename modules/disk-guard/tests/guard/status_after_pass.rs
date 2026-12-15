//! What the status says of a disk once a pass of it ends, and whom a
//! guard then freezes: the disk as the pass's last measure found it,
//! and not as the step measured it before the pass.

use crate::daemon::{CALM, Home, Manager, tick, wall};
use crate::giving_way_steps::{resting, room};
use disk_guard::band::Space;
use disk_guard::clock::Tick;
use disk_guard::daemon::Guard;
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
        let (after_pass, _) = stepped(left, Some(room(14)));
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
    // Critically full ends a mebibyte past where it starts, at 5 of
    // the 100: 5.5 free is nearly full from the band the pass left,
    // and critically full still from the step's before it.
    let within = Space {
        free: room(11).free / 2,
        ..room(11)
    };
    let (after_pass, after_step) = stepped(12, Some(within));
    let body = after_pass["notice"]["body"].as_str();
    assert!(
        body.is_some_and(|body| body.contains("but only 12.0 MiB is free")),
        "what stands to be told of a pass that ended short gives its disk's room other \
         than as the pass left it: {after_pass}"
    );
    // The step after measures the disk itself, and its measure is the
    // one the status then holds, in a band moved from the pass's.
    let disk = &after_step["filesystems"][0];
    assert_eq!(
        (
            after_step["remeasured"].as_bool(),
            disk["free"].as_u64(),
            disk["band"].as_str(),
            after_step["frozen"].as_array().map(Vec::len)
        ),
        (Some(true), Some(within.free), Some("nearly-full"), Some(0)),
        "a step didn't measure the disk after its pass, or its band didn't move from the \
         one the pass left, or a writer was frozen for a disk nearly full: {after_step}"
    );
}

// A step that can't measure the disk has only the band from before
// the pass to judge by: what the pass left is kept until a step
// measures again, so the writer it spared isn't frozen a step later
// on the older word, and the one it didn't spare stays frozen.
#[test]
fn a_writer_a_pass_spared_stays_spared_at_a_step_that_cant_measure_its_disk() {
    let frozen = |left: u64| {
        let (_, unmeasured) = stepped(left, None);
        unmeasured["frozen"].as_array().map(Vec::len)
    };
    assert_eq!(
        (frozen(12), frozen(4)),
        (Some(0), Some(1)),
        "at a step that couldn't measure the disk, a writer is frozen though the pass \
         before left it nearly full, or thawed though that pass left it critically full"
    );
}

// The thaw and the freeze alone judged by what the pass left: to
// everything else the disk stayed in the band of the last step to
// measure it, from before the pass, for as long as none could. Who
// writes is one such reader, sampled while a disk is short: for a
// disk cleared to healthy every process was read at every step of
// the outage, and for one left nearly full they still are.
#[test]
fn a_disk_its_pass_cleared_isnt_short_of_room_still_at_a_step_that_cant_measure_it() {
    let writer = |left: u64| {
        let (_, unmeasured) = stepped(left, None);
        unmeasured["writer"]["pid"].as_u64()
    };
    assert_eq!(
        (writer(60), writer(12)),
        (None, Some(700)),
        "at a step that couldn't measure the disk, who writes is sampled though the \
         pass before left it healthy, or isn't though that pass left it nearly full"
    );
}

// A disk no step can measure is judged as it last stood, and that
// holds for a writer nobody had frozen yet: one that starts to fill
// a disk last known critically full, with nothing left to clear, is
// frozen though no measure reads.
#[test]
fn a_writer_that_starts_filling_a_full_disk_no_step_can_measure_is_frozen() {
    let home = Home::new();
    let found = Arc::new(AtomicU64::new(10));
    let read = Arc::clone(&found);
    let (mut guard, app) = writing(
        &home,
        &Manager::default(),
        Arc::new(move |_| match read.load(Ordering::Relaxed) {
            0 => Err(std::io::Error::other("no room read")),
            step => Ok(room(step)),
        }),
    );
    let start = wall();
    let half_minutes = |i: f64| Tick {
        wall: start + 30.0 * i,
        monotonic: 3600.0 + 30.0 * i,
        ..tick()
    };
    guard.step(&half_minutes(0.0), &CALM).unwrap();
    // Critically full with nothing to clear, and nobody writing yet.
    found.store(4, Ordering::Relaxed);
    guard.step(&half_minutes(1.0), &CALM).unwrap();
    let measured = home.status();
    found.store(0, Ordering::Relaxed);
    home.writer(700, &app, 2 << 30);
    guard.step(&half_minutes(2.0), &CALM).unwrap();
    let told = |status: &serde_json::Value| {
        (
            status["filesystems"][0]["band"].as_str().map(str::to_owned),
            status["filesystems"][0]["unmeasured"].is_object(),
            status["frozen"].as_array().map(Vec::len),
        )
    };
    let full = Some("critically-full".to_owned());
    assert_eq!(
        (told(&measured), told(&home.status())),
        ((full.clone(), false, Some(0)), (full, true, Some(1))),
        "a writer that began to fill a critically full disk, at a step that couldn't \
         measure it, isn't frozen, or was before it wrote: {measured} then {}",
        home.status()
    );
}

// The thaw judged a frozen writer's disk by the step's own band, and
// at a step that can't measure that is from before the last pass: a
// writer frozen for a disk its pass then cleared stayed frozen for
// as long as no measure read, on a disk the status said had room.
#[test]
fn a_writer_is_thawed_for_a_disk_its_pass_cleared_at_a_step_that_cant_measure_it() {
    let home = Home::new();
    let found = Arc::new(AtomicU64::new(10));
    let (read, out) = (Arc::clone(&found), home.root.join("scratch/two/out"));
    // Critically full until the cold entry has gone, and roomy then.
    let (mut guard, app) = writing(
        &home,
        &Manager::default(),
        Arc::new(move |_| match read.load(Ordering::Relaxed) {
            0 => Err(std::io::Error::other("no room read")),
            3 if !out.exists() => Ok(room(60)),
            step => Ok(room(step)),
        }),
    );
    let start = wall();
    let after = |seconds: f64| Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    };
    guard.step(&after(0.0), &CALM).unwrap();
    // Critically full with nothing to clear, so its writer is frozen.
    found.store(4, Ordering::Relaxed);
    home.writer(700, &app, 2 << 30);
    guard.step(&after(30.0), &CALM).unwrap();
    // Once its rest is over a pass finds a cold entry, and clears the
    // disk after the step's thaw has judged it critically full.
    home.cold_scratch("two");
    found.store(3, Ordering::Relaxed);
    guard.step(&after(2.0 * 86_400.0), &CALM).unwrap();
    let cleared = home.status();
    found.store(0, Ordering::Relaxed);
    guard.step(&after(2.0 * 86_400.0 + 30.0), &CALM).unwrap();
    let told = |status: &serde_json::Value| {
        (
            status["filesystems"][0]["band"].as_str().map(str::to_owned),
            status["frozen"].as_array().map(Vec::len),
        )
    };
    assert_eq!(
        (told(&cleared), told(&home.status())),
        (
            (Some("healthy".to_owned()), Some(1)),
            (Some("healthy".to_owned()), Some(0))
        ),
        "a writer frozen for a disk its pass then cleared isn't frozen still at that \
         step, or isn't thawed at the next, which can't measure the disk: {cleared} then {}",
        home.status()
    );
    // A writer leaves the list let go as thawed already, too: the
    // journal says which, and in what band it was judged.
    let thaws: Vec<_> = (home.journal().iter())
        .filter(|line| line["kind"] == "thaw")
        .map(|line| (line["band"].clone(), line["outcome"].clone()))
        .collect();
    assert_eq!(
        thaws,
        [("healthy".into(), "reclaimed".into())],
        "the writer wasn't thawed once, as its disk healthy: {:?}",
        home.journal()
    );
}

// A disk just watched starts as healthy, which stands for no measure,
// and the thaw took it for one: a guard restarted while a writer was
// frozen, whose first measures of that disk failed, thawed the writer
// onto a disk last known critically full.
#[test]
fn a_restarted_guard_thaws_no_writer_for_a_disk_nothing_has_measured_yet() {
    let home = Home::new();
    let manager = Manager::default();
    let found = Arc::new(AtomicU64::new(10));
    let read = Arc::clone(&found);
    let (mut guard, app) = writing(
        &home,
        &manager,
        Arc::new(move |_| Ok(room(read.load(Ordering::Relaxed)))),
    );
    let start = wall();
    let after = |seconds: f64| Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    };
    guard.step(&after(0.0), &CALM).unwrap();
    found.store(4, Ordering::Relaxed);
    home.writer(700, &app, 2 << 30);
    guard.step(&after(30.0), &CALM).unwrap();
    let frozen = home.status();
    drop(guard);
    let mut again = home.guard(resting(&home));
    again.freeze_with(Box::new(manager.clone()));
    again.measure_with(Arc::new(|_| Err(std::io::Error::other("no room read"))));
    again.step(&after(60.0), &CALM).unwrap();
    let told = |status: &serde_json::Value| status["frozen"].as_array().map(Vec::len);
    let thaws = (home.journal().iter())
        .filter(|line| line["kind"] == "thaw")
        .count();
    assert_eq!(
        (told(&frozen), told(&home.status()), thaws),
        (Some(1), Some(1), 0),
        "a writer wasn't frozen for a critically full disk, or a restarted guard that \
         can't measure that disk thawed it: {frozen} then {}, {:?}",
        home.status(),
        home.journal()
    );
}

/// A guard of one disk measured by `measure`, with `manager` to freeze
/// by, and the scope of the one writer there is on it, which writes
/// nothing yet.
fn writing(
    home: &Home,
    manager: &Manager,
    measure: disk_guard::filesystem::Measure,
) -> (Guard, String) {
    let mut guard = home.guard(resting(home));
    guard.freeze_with(Box::new(manager.clone()));
    guard.measure_with(measure);
    let me = unsafe { libc::geteuid() };
    let app = format!("/user.slice/user-{me}.slice/user@{me}.service/app.slice/app-dd.scope");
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
    (guard, app)
}

/// The status after the step whose pass, clearing all it may of a
/// critically full disk a writer fills, leaves it `left` MiB of 100
/// free, and after the step that follows, which measures `then`, or
/// can't measure where that is none.
fn stepped(left: u64, then: Option<Space>) -> (serde_json::Value, serde_json::Value) {
    let home = Home::new();
    let found = Arc::new(AtomicU64::new(10));
    let (read, out) = (Arc::clone(&found), home.root.join("scratch/one/out"));
    // What a step is to find, until the cold entry has gone: then what
    // its pass left, at the step it went in. None stands for `then`.
    let (mut guard, app) = writing(
        &home,
        &Manager::default(),
        Arc::new(move |_| match read.load(Ordering::Relaxed) {
            0 => then.ok_or_else(|| std::io::Error::other("no room read")),
            3 if !out.exists() => Ok(room(left)),
            step => Ok(room(step)),
        }),
    );
    let start = wall();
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
    found.store(0, Ordering::Relaxed);
    guard.step(&half_minutes(2.0), &CALM).unwrap();
    (after_pass, home.status())
}
