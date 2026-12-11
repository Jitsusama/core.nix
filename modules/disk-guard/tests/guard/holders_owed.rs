//! What a guard owes of a measure of what holds the disks, kept in its
//! memory across the day and its own end, and what it does where the
//! thread of one fails. A measure keeps to its hours, so what the day
//! asked of the night has to outlast both: a disk pressed by day and
//! healthy by night is measured in its hours once all the same, a
//! clear's ask outlasts the guard that heard it and ends on disks that
//! owe nothing, and a thread that won't start, or ends without a word,
//! is said and bounded. `src/holders/owed.rs` holds what is kept as
//! values; here a guard is held to it. Linux only, where a test's
//! guard has a home to measure.

use crate::counting_by_night::{NIGHT, heard_only, until, until_or};
use crate::daemon::{CALM, Home, tick_at, walks};
use crate::holders_by_night::{HALF, began, halves, heard_first, hearing, keeping, stepped};
use disk_guard::clock::{Tick, stamp};
use disk_guard::daemon::Guard;
use disk_guard::hours::Hours;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;

/// A guard of `home` whose disks are healthy and within any budget,
/// which measures what holds them within `hours` alone.
fn healthy(home: &Home, hours: Hours) -> Guard {
    let mut config = crate::unpaced(home.config("0%", "0%"));
    config.holders.hours = Some(hours);
    Guard::new(config, &home.places()).unwrap()
}

/// Since when the guard of `home` keeps a measure as owed, if it does.
fn owed_since(home: &Home) -> Option<f64> {
    home.memory()["holders_owed"]["since"].as_f64()
}

/// Asks the guard of `home` to clear a folder with nothing in it to
/// clear, at `wall`: its pass ends at the next step, and asks for a
/// measure.
fn clear_asked(home: &Home, wall: f64) {
    let empty = home.root.join("scratch/nothing-here");
    fs::create_dir_all(&empty).unwrap();
    disk_guard::clears::ask(&home.root.join("state"), &empty, wall).unwrap();
}

// A disk that fills by day and that the guard's passes bring back to
// healthy before its hours was pressed outside them and not inside, so
// no measure ever began: the day the disk filled said sizes from the
// last night it happened to be pressed through.
#[test]
fn a_disk_pressed_by_day_and_healthy_by_its_hours_is_measured_in_them_once() {
    let home = Home::new();
    let [night, _] = halves();
    let day = NIGHT - HALF;
    let mut pressed = keeping(&home, night);
    stepped(&mut pressed, day);
    assert_eq!(began(&home), None, "a measure began by day");
    assert_eq!(
        owed_since(&home),
        Some(day),
        "a guard of a pressed disk keeps no measure as owed from its first step"
    );
    assert_eq!(
        pressed.status(day + 20.0).holders_owed_since,
        Some(day),
        "its status doesn't say since when the measure is owed"
    );
    // Healthy again by night, as after the passes it filled for: a
    // guard's bands are its config's, so another guard reads the same
    // memory.
    drop(pressed);
    let mut guard = healthy(&home, night);
    until(&mut guard, NIGHT, &|| !walks(&home, "holders").is_empty());
    assert_eq!(
        began(&home),
        Some(NIGHT),
        "the measure the day owed didn't begin in its hours on a disk healthy by then"
    );
    assert_eq!(
        owed_since(&home),
        None,
        "a measure ended whole on healthy disks, and one is owed still"
    );
    stepped(&mut guard, NIGHT + 2.0 * HALF);
    assert_eq!(
        began(&home),
        Some(NIGHT),
        "disks healthy since the last whole measure were measured again the night after"
    );
}

#[test]
fn a_guard_of_disks_never_pressed_owes_no_measure_and_begins_none() {
    let home = Home::new();
    home.cold_scratch("build");
    let [night, _] = halves();
    let mut guard = healthy(&home, night);
    stepped(&mut guard, NIGHT);
    assert_eq!(
        (began(&home), owed_since(&home)),
        (None, None),
        "a guard of healthy disks within budget measured, or owes a measure"
    );
}

// The ask stood for as long as its guard ran, whatever the disks: the
// step a disk first turned filling, days on, a whole measure began by
// day, saying a clear had been asked for.
#[test]
fn a_clear_on_disks_that_owe_no_measure_begins_none_once_a_disk_fills_by_day() {
    let home = Home::new();
    home.cold_scratch("build");
    let [_, day] = halves();
    let mut guard = healthy(&home, day);
    clear_asked(&home, NIGHT);
    stepped(&mut guard, NIGHT);
    assert_eq!(
        began(&home),
        None,
        "a clear on disks that owe no measure began one"
    );
    // Pressed outside its hours, by the guard that reads the same
    // memory.
    drop(guard);
    let mut pressed = keeping(&home, day);
    stepped(&mut pressed, NIGHT + 600.0);
    assert_eq!(
        began(&home),
        None,
        "a clear asked for while the disks owed no measure began one outside its hours \
         once a disk filled"
    );
}

// The ask was the guard's own until the measure began: one asked during
// a writers' hold, or while a measure ran, was lost to a guard started
// again before then, as at a switch during a call.
#[test]
fn a_clears_ask_outlasts_a_guard_ended_before_the_measure_begins() {
    let home = Home::new();
    home.cold_scratch("build");
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    clear_asked(&home, NIGHT);
    // One step: the clear's pass ends at it, and the measure it asks
    // for begins at the next, which this guard never takes.
    let tick = Tick {
        wall: NIGHT,
        ..tick_at(60.0)
    };
    guard.step(&tick, &CALM).unwrap();
    assert_eq!(
        began(&home),
        None,
        "the measure began at the clear's own step"
    );
    drop(guard);
    let mut again = keeping(&home, day);
    let heard = hearing(&mut again);
    stepped(&mut again, NIGHT + 60.0);
    assert_eq!(
        began(&home),
        Some(NIGHT + 60.0),
        "a guard started again before the measure a clear asked for began didn't begin it"
    );
    let begins = format!(
        "begins at {}, a clear having been asked for",
        stamp(NIGHT + 60.0)
    );
    heard_first(&heard, &[&begins]);
    assert_eq!(
        home.memory()["holders_owed"]["asked"].as_bool(),
        None,
        "the measure a clear asked for began, and the ask is kept still"
    );
}

/// What a case hands a guard to start a measure's thread with.
type Starter =
    Arc<dyn Fn(Box<dyn FnOnce() + Send>) -> std::io::Result<JoinHandle<()>> + Send + Sync>;

// A measure begun takes its clear's ask with it, into what the memory
// keeps of the measure: a guard ended while it read, as at a switch,
// left one unfinished, which the guard started again made in its
// hours as one cut short, and not at once as the clear asked.
#[test]
fn a_clears_ask_outlasts_a_guard_ended_while_the_measure_it_began_reads() {
    let home = Home::new();
    home.cold_scratch("build");
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    // Its thread drops the job unrun, and the guard takes no step
    // after the one that began it, so it never finds the thread
    // ended: as a guard ended while its measure read.
    let starts: Starter = Arc::new(|job| {
        drop(job);
        std::thread::Builder::new().spawn(|| {})
    });
    guard.measure_started_by(starts);
    clear_asked(&home, NIGHT);
    // The clear's pass ends at the first step, and the measure it
    // asks for begins at the second.
    for after in [0.0, 5.0] {
        let tick = Tick {
            wall: NIGHT + after,
            ..tick_at(60.0 + after)
        };
        guard.step(&tick, &CALM).unwrap();
    }
    assert_eq!(
        began(&home),
        Some(NIGHT + 5.0),
        "the measure a clear asked for didn't begin the step after the clear's pass"
    );
    drop(guard);
    let mut again = keeping(&home, day);
    let heard = hearing(&mut again);
    stepped(&mut again, NIGHT + 60.0);
    assert_eq!(
        began(&home),
        Some(NIGHT + 60.0),
        "a guard started again while the measure a clear asked for read left it to its hours"
    );
    let begins = format!(
        "begins at {}, a clear having been asked for",
        stamp(NIGHT + 60.0)
    );
    heard_first(&heard, &[&begins]);
}

// The measure under way was handed the clears as of its beginning, so
// it may have sized the folder before the clear took from it: ended
// whole on disks healthy by then, it took the ask with it, and status
// said the old size until a disk was next pressed.
#[test]
fn a_clear_asked_for_while_a_measure_reads_is_measured_once_that_one_ends_whole() {
    let home = Home::new();
    let [night, _] = halves();
    // Pressed by day, so a measure is owed, and healthy by night.
    let mut pressed = keeping(&home, night);
    stepped(&mut pressed, NIGHT - HALF);
    drop(pressed);
    let mut guard = healthy(&home, night);
    let heard = hearing(&mut guard);
    // The first measure's thread waits for the case's word before it
    // reads; one begun after the word is given reads at once.
    let (release, held) = std::sync::mpsc::channel::<()>();
    let held = Arc::new(std::sync::Mutex::new(held));
    let starts: Starter = Arc::new(move |job| {
        let held = Arc::clone(&held);
        std::thread::Builder::new().spawn(move || {
            // Ended, with the sender gone, is the word too.
            held.lock().unwrap().recv().unwrap_or_default();
            job();
        })
    });
    guard.measure_started_by(starts);
    let step = |guard: &mut Guard, after: f64| {
        let tick = Tick {
            wall: NIGHT + after,
            ..tick_at(after)
        };
        guard.step(&tick, &CALM).unwrap();
    };
    step(&mut guard, 0.0);
    assert_eq!(began(&home), Some(NIGHT), "the measure owed didn't begin");
    clear_asked(&home, NIGHT + 5.0);
    step(&mut guard, 5.0);
    drop(release);
    until(&mut guard, NIGHT + 10.0, &|| {
        !walks(&home, "holders").is_empty()
    });
    stepped(&mut guard, NIGHT + 15.0);
    let again = began(&home);
    assert!(
        again.is_some_and(|again| again > NIGHT),
        "a clear asked for while a measure read wasn't measured once that one ended \
         whole on healthy disks: the last began at {again:?}"
    );
    let first = format!("begins at {}, the first in its hours", stamp(NIGHT));
    heard_first(&heard, &[&first]);
    assert!(
        heard
            .lock()
            .unwrap()
            .iter()
            .any(|line| line.contains("a clear having been asked for")),
        "the second measure didn't say a clear asked for it: {:?}",
        heard.lock().unwrap()
    );
}

// A thread is refused at a limit on tasks, a state that lasts: tried
// at every step, the guard said that a measure began, then that it
// couldn't, and saved its memory, every few seconds for the rest of
// the night; kept as begun, it stood for its hours' one measure and
// the night went by with none.
#[test]
fn a_measure_whose_thread_wont_start_is_said_once_kept_as_owed_and_tried_a_minute_on() {
    let home = Home::new();
    let [night, _] = halves();
    let mut guard = keeping(&home, night);
    let heard = hearing(&mut guard);
    let (refused, tries) = (
        Arc::new(AtomicBool::new(true)),
        Arc::new(AtomicUsize::new(0)),
    );
    let (wont, count) = (Arc::clone(&refused), Arc::clone(&tries));
    let starts: Starter = Arc::new(move |job| {
        count.fetch_add(1, Ordering::Relaxed);
        if wont.load(Ordering::Relaxed) {
            return Err(std::io::Error::from_raw_os_error(libc::EAGAIN));
        }
        std::thread::Builder::new().spawn(job)
    });
    guard.measure_started_by(starts);
    // Five steps, twenty seconds: one try.
    stepped(&mut guard, NIGHT);
    heard_only(
        &heard,
        &["couldn't begin, and is tried again 60 s on at the soonest: "],
    );
    assert_eq!(
        (
            tries.load(Ordering::Relaxed),
            began(&home),
            owed_since(&home)
        ),
        (1, None, Some(NIGHT)),
        "a thread that wouldn't start was tried at each step, or kept as a measure \
         begun, or the measure is owed no more"
    );
    refused.store(false, Ordering::Relaxed);
    stepped(&mut guard, NIGHT + 60.0);
    assert_eq!(
        began(&home),
        Some(NIGHT + 60.0),
        "the measure wasn't tried again a minute on, in the same hours"
    );
    let begins = format!("begins at {}, the first in its hours", stamp(NIGHT + 60.0));
    heard_first(&heard, &["couldn't begin", &begins]);
}

// A thread that panicked gave no line, so the log saw a measure begin
// and never end; made again at once, whatever felled it would again,
// at gigabytes a try.
#[test]
fn a_measure_whose_thread_ends_without_a_word_is_said_and_waits_for_its_hours() {
    let home = Home::new();
    let [night, _] = halves();
    let mut guard = keeping(&home, night);
    let heard = hearing(&mut guard);
    // It drops the job unrun, as a thread that failed before it kept
    // anything.
    let starts: Starter = Arc::new(|job| {
        drop(job);
        std::thread::Builder::new().spawn(|| {})
    });
    guard.measure_started_by(starts);
    let said = || heard.lock().unwrap().len() >= 2;
    until_or(&mut guard, NIGHT, &said, &|| {
        format!("the guard said only {:?}", heard.lock().unwrap())
    });
    let at = stamp(NIGHT);
    let unheard = format!(
        "begun at {at} ended without a word, its thread having failed: what the last whole \
         one sized stands, and the next begins when its hours, {night}, next begin, or as a \
         clear is asked for"
    );
    // Nothing whole to stand yet, it says that too, once.
    let waits = "hasn't been measured whole yet and is next in its hours";
    heard_only(&heard, &[&format!("begins at {at}, "), &unheard, waits]);
    assert!(
        walks(&home, "holders").is_empty(),
        "a measure that gave nothing journalled a walk"
    );
    stepped(&mut guard, NIGHT + 600.0);
    assert_eq!(
        began(&home),
        Some(NIGHT),
        "a measure whose thread failed was made again in the same hours"
    );
    assert_eq!(
        owed_since(&home),
        Some(NIGHT),
        "a measure that never ended whole is owed no more"
    );
}
