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

use crate::cli::Machine;
use crate::counting_by_night::{NIGHT, heard_only, until, until_or};
use crate::daemon::{CALM, Home, tick_at, walks};
use crate::holders_by_night::{HALF, began, halves, heard_first, hearing, keeping, stepped};
use disk_guard::cli::{Env, owed_at_a_glance};
use disk_guard::clock::{Tick, stamp};
use disk_guard::daemon::Guard;
use disk_guard::hours::Hours;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;

/// A guard of `home` whose disks are healthy and within any budget,
/// which measures what holds them within `hours` alone.
pub(crate) fn healthy(home: &Home, hours: Hours) -> Guard {
    let mut config = crate::unpaced(home.config("0%", "0%"));
    config.holders.hours = Some(hours);
    Guard::new(config, &home.places()).unwrap()
}

/// Since when the guard of `home` keeps a measure as owed, if it does.
pub(crate) fn owed_since(home: &Home) -> Option<f64> {
    home.memory()["holders_owed"]["since"].as_f64()
}

/// Asks the guard of `home` to clear a folder with nothing in it to
/// clear, at `wall`: its pass ends at the next step, and asks for a
/// measure.
pub(crate) fn clear_asked(home: &Home, wall: f64) {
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
    // The account's glance takes the one figure from the memory the
    // guard itself saved.
    let env = Env {
        boot: None,
        state: home.root.join("state"),
        ..Machine::new().env
    };
    assert_eq!(
        owed_at_a_glance(&env),
        Some(day),
        "a glance at the memory a guard saved doesn't say since when it owes a measure"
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
    step_at(&mut guard, NIGHT).unwrap();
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
pub(crate) type Starter =
    Arc<dyn Fn(Box<dyn FnOnce() + Send>) -> std::io::Result<JoinHandle<()>> + Send + Sync>;

/// A day, in seconds.
pub(crate) const DAY: f64 = 2.0 * HALF;

/// A starter whose threads wait for the case's word before they read,
/// which dropping the sender it comes with gives: one begun after the
/// word reads at once.
pub(crate) fn held() -> (Starter, std::sync::mpsc::Sender<()>) {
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
    (starts, release)
}

/// Steps `guard` once at `wall` with the asks' folder unreadable, and
/// holds that the step failed, where it takes its asks, after its
/// disks are read: before the step's end, where it saves, as a guard
/// stopped mid-step is, which no case can stage.
#[track_caller]
pub(crate) fn failing_at(home: &Home, guard: &mut Guard, wall: f64) {
    let stepped = step_with_asks_at(home, guard, wall, 0o000);
    assert!(
        stepped.is_err(),
        "a step whose asks can't be taken ended well"
    );
}

/// Steps `guard` once at `wall` with the asks' folder unwritable, so
/// no ask's file can be let go, and holds that the step ended well
/// all the same.
#[track_caller]
pub(crate) fn staying_at(home: &Home, guard: &mut Guard, wall: f64) {
    let stepped = step_with_asks_at(home, guard, wall, 0o555);
    assert!(
        stepped.is_ok(),
        "a step that couldn't let go of an ask's file failed: {stepped:?}"
    );
    assert!(
        asks_standing(home),
        "no ask's file stood after a step that could let go of none: the case staged \
         nothing that stays"
    );
}

/// Steps `guard` once at `wall` with the asks' folder at `mode`. Root
/// reads and removes from a folder whatever its mode.
#[track_caller]
fn step_with_asks_at(home: &Home, guard: &mut Guard, wall: f64, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    // SAFETY: geteuid only reads the process's own credentials.
    let as_root = unsafe { libc::geteuid() } == 0;
    assert!(
        !as_root,
        "root reads and removes from a folder whatever its mode, so this runs only as \
         another account"
    );
    let asks = home.root.join("state").join(disk_guard::clears::DIR);
    fs::create_dir_all(&asks).unwrap();
    fs::set_permissions(&asks, fs::Permissions::from_mode(mode)).unwrap();
    let stepped = step_at(guard, wall);
    fs::set_permissions(&asks, fs::Permissions::from_mode(0o755)).unwrap();
    stepped
}

/// Whether the file of any ask stands, readable as an ask or not.
fn asks_standing(home: &Home) -> bool {
    let asks = home.root.join("state").join(disk_guard::clears::DIR);
    let mut files = fs::read_dir(asks)
        .unwrap()
        .map(|entry| entry.unwrap().path());
    files.any(|file| {
        file.extension()
            .is_some_and(|extension| extension == "json")
    })
}

/// Steps `guard` at `wall` until `done`, the asks' folder unwritable
/// throughout, as `staying_at` has it for one step.
#[track_caller]
pub(crate) fn staying_until(home: &Home, guard: &mut Guard, wall: f64, done: &dyn Fn() -> bool) {
    use std::os::unix::fs::PermissionsExt;
    let asks = home.root.join("state").join(disk_guard::clears::DIR);
    fs::set_permissions(&asks, fs::Permissions::from_mode(0o555)).unwrap();
    // Opened again whatever the wait does: a folder left shut is one
    // the case's home can't be removed with.
    let opened = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::counting_by_night::until(guard, wall, done);
    }));
    fs::set_permissions(&asks, fs::Permissions::from_mode(0o755)).unwrap();
    if let Err(hung) = opened {
        std::panic::resume_unwind(hung);
    }
}

/// Steps `guard` once at `wall` with the whole state folder shut to
/// making, renaming and removing, the asks' folder in it too: no
/// ask's file is let go and the memory takes no save, as on a
/// filesystem remounted read-only, though a journal that stands
/// still takes its lines, which a folder's mode can't refuse.
pub(crate) fn read_only_at(home: &Home, guard: &mut Guard, wall: f64) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let state = home.root.join("state");
    fs::set_permissions(&state, fs::Permissions::from_mode(0o555)).unwrap();
    let stepped = step_with_asks_at(home, guard, wall, 0o555);
    fs::set_permissions(&state, fs::Permissions::from_mode(0o755)).unwrap();
    stepped
}

/// A starter whose thread drops the job unrun, as one that failed
/// before it kept anything: with no step after the one that began the
/// measure, a guard ended while it read.
fn unrun() -> Starter {
    Arc::new(|job| {
        drop(job);
        std::thread::Builder::new().spawn(|| {})
    })
}

/// A starter that refuses a thread, as at a limit on tasks, until the
/// flag it comes with is lowered, and how many times it was tried.
pub(crate) fn refusing() -> (Starter, Arc<AtomicBool>, Arc<AtomicUsize>) {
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
    (starts, refused, tries)
}

/// The one step of `guard` at the wall time `wall`.
pub(crate) fn step_at(guard: &mut Guard, wall: f64) -> std::io::Result<()> {
    let tick = Tick {
        wall,
        ..tick_at(60.0)
    };
    guard.step(&tick, &CALM)
}

// A measure owed two days is a warning in the guard's log, which says
// what became of the last begun. When that was lay with the guard that
// began it: one started again twice since, as at two switches, warned
// that none had begun in its hours, of a measure a guard's own end cut
// short. The plain line said the day before held the warning back a
// day, too.
#[test]
fn a_measure_owed_two_days_is_warned_of_by_the_last_begun_whatever_guard_began_it() {
    let home = Home::new();
    let [night, _] = halves();
    let day = NIGHT - HALF;
    let mut pressed = keeping(&home, night);
    let heard = hearing(&mut pressed);
    stepped(&mut pressed, day);
    let waits = "hasn't been measured whole yet and is next in its hours";
    heard_only(&heard, &[waits]);
    drop(pressed);
    // In its hours one begins, and its guard ends while it reads: the
    // thread drops the job unrun, and the guard takes no step after
    // the one that began it.
    let mut began_by = keeping(&home, night);
    began_by.measure_started_by(unrun());
    step_at(&mut began_by, NIGHT).unwrap();
    assert_eq!(began(&home), Some(NIGHT), "the measure owed didn't begin");
    drop(began_by);
    // Started again by day, a day and five minutes into the wait: the
    // plain line, a second time.
    let mut again = keeping(&home, night);
    let heard = hearing(&mut again);
    stepped(&mut again, day + DAY + 300.0);
    heard_only(&heard, &[waits]);
    drop(again);
    // And again two days in, under a day from that line.
    let mut last = keeping(&home, night);
    let heard = hearing(&mut last);
    let late = day + 2.0 * DAY + 60.0;
    stepped(&mut last, late);
    let warns = format!(
        "a measure of what holds the disks has been owed 2 days and each begun in its \
         hours, {night}, was cut short, by a writers' hold or the guard's own end, so no \
         holder is sized: other hours in `holders.hours`, or null for any hour, have it \
         measured"
    );
    heard_only(&heard, &[&warns]);
    assert_eq!(
        (
            last.status(late + 20.0).holders_owed_since,
            began(&home),
            owed_since(&home)
        ),
        (Some(day), None, Some(day)),
        "a guard that warned of a measure long owed began one outside its hours, or \
         no longer says since when it is owed"
    );
    // Said once: the day's later steps say nothing more.
    stepped(&mut last, late + 600.0);
    heard_only(&heard, &[&warns]);
}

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
    guard.measure_started_by(unrun());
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
    let (starts, release) = held();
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
    until(&mut guard, NIGHT + 15.0, &|| {
        walks(&home, "holders").len() >= 2
    });
    // One more, and no third: the ask ended as its measure began.
    stepped(&mut guard, NIGHT + 20.0);
    assert_eq!(
        (
            walks(&home, "holders").len(),
            home.memory().get("holders_owed")
        ),
        (2, None),
        "the measure a clear asked for while one read was made more than once, or \
         something is owed still on healthy disks"
    );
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
    let (starts, refused, tries) = refusing();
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
    guard.measure_started_by(unrun());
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
    // As its line promised: the next hours begin one, whose thread
    // fails as the first did, each of the three lines said again.
    let again = || heard.lock().unwrap().len() >= 6;
    until_or(&mut guard, NIGHT + DAY, &again, &|| {
        format!("the guard said only {:?}", heard.lock().unwrap())
    });
    assert_eq!(
        began(&home),
        Some(NIGHT + DAY),
        "a measure whose thread failed wasn't made again once its hours next began"
    );
    // Owed two days as the third night's fails: the warning says the
    // thread failed, and offers no other hours, which would have it
    // fail by day.
    let thrice = || heard.lock().unwrap().len() >= 9;
    until_or(&mut guard, NIGHT + 2.0 * DAY, &thrice, &|| {
        format!("the guard said only {:?}", heard.lock().unwrap())
    });
    let failed = ", its thread refused or ended without a word, as this log said then, so \
                  no holder is sized";
    let warned = heard.lock().unwrap().last().cloned().unwrap_or_default();
    assert!(
        warned.contains("and the last tried failed on ") && warned.ends_with(failed),
        "a measure owed two days whose thread failed each night isn't warned of as that: \
         {warned}"
    );
    // Asleep through the night after, a day and a half on: what keeps
    // the measure by then is that none is tried, which hours mend.
    stepped(&mut guard, NIGHT + 3.0 * DAY + HALF);
    let heard = heard.lock().unwrap();
    let idle = heard.last().map(String::as_str).unwrap_or_default();
    assert!(
        heard.len() == 10
            && idle.contains("and none began in its hours")
            && idle.contains(": other hours in `holders.hours`, or null"),
        "a failure a day old with none tried since isn't said as that, with its mend: \
         {heard:?}"
    );
}

// What asked for a measure asks still where its thread won't start.
// The one case of a refusal refused a measure begun for its hours, on
// a guard with no ask to lose: a clear's ask let go at the try, by
// day, would never have been measured.
#[test]
fn a_clears_ask_stands_through_a_thread_that_wont_start() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    let heard = hearing(&mut guard);
    let (starts, refused, tries) = refusing();
    guard.measure_started_by(starts);
    clear_asked(&home, NIGHT);
    // The clear's pass ends at the first step, which says that the
    // measure its pressed disk owes waits, and the try is the second's:
    // one try in the five.
    stepped(&mut guard, NIGHT);
    let waits = "hasn't been measured whole yet and is next in its hours";
    let wont = "couldn't begin, and is tried again 60 s on at the soonest: ";
    heard_only(&heard, &[waits, wont]);
    assert_eq!(
        (
            tries.load(Ordering::Relaxed),
            began(&home),
            home.memory()["holders_owed"]["asked"].as_bool()
        ),
        (1, None, Some(true)),
        "a thread refused to the measure a clear asked for was tried at each step, or \
         kept as begun, or took the ask with it"
    );
    refused.store(false, Ordering::Relaxed);
    stepped(&mut guard, NIGHT + 120.0);
    assert_eq!(
        began(&home),
        Some(NIGHT + 120.0),
        "the measure a clear asked for wasn't tried again, outside its hours"
    );
    let begins = format!(
        "begins at {}, a clear having been asked for",
        stamp(NIGHT + 120.0)
    );
    heard_first(&heard, &[waits, wont, &begins]);
}

// And one cut short goes on: let go at a refused try, the measure the
// last guard left unfinished was made as the first in its hours, a
// day's rest and all, or not at all where one whole stood in them.
#[test]
fn a_measure_cut_short_goes_on_once_a_thread_that_wouldnt_start_does() {
    let home = Home::new();
    let [night, _] = halves();
    let mut ended = keeping(&home, night);
    ended.measure_started_by(unrun());
    step_at(&mut ended, NIGHT).unwrap();
    assert_eq!(
        began(&home),
        Some(NIGHT),
        "the night's measure didn't begin"
    );
    drop(ended);
    let mut guard = keeping(&home, night);
    let heard = hearing(&mut guard);
    let (starts, refused, tries) = refusing();
    guard.measure_started_by(starts);
    stepped(&mut guard, NIGHT + 60.0);
    assert_eq!(
        (tries.load(Ordering::Relaxed), began(&home)),
        (1, None),
        "a thread refused to a measure cut short was tried at each step, or kept as begun"
    );
    refused.store(false, Ordering::Relaxed);
    stepped(&mut guard, NIGHT + 180.0);
    let begins = format!(
        "begins at {}, the last having been cut short",
        stamp(NIGHT + 180.0)
    );
    heard_first(&heard, &["couldn't begin", &begins]);
}

// Said, that a measure waits is kept at once. Left to the guard's next
// save, five minutes on at the latest, a guard started again inside
// them said it again.
#[test]
fn that_a_measure_waits_is_kept_the_step_it_is_said() {
    let home = Home::new();
    let [night, _] = halves();
    let day = NIGHT - HALF;
    let mut guard = keeping(&home, night);
    let heard = hearing(&mut guard);
    let waits = "hasn't been measured whole yet and is next in its hours";
    stepped(&mut guard, day + 200.0);
    stepped(&mut guard, day + DAY + 400.0);
    // Two days in, a step saves, as one does every five minutes, and
    // says nothing: the warning comes due a hundred seconds on.
    stepped(&mut guard, day + 2.0 * DAY + 100.0);
    heard_only(&heard, &[waits, waits]);
    stepped(&mut guard, day + 2.0 * DAY + 250.0);
    let warns = "has been owed 2 days and none began in its hours";
    heard_only(&heard, &[waits, waits, warns]);
    drop(guard);
    let mut again = keeping(&home, night);
    let heard = hearing(&mut again);
    stepped(&mut again, day + 2.0 * DAY + 300.0);
    heard_only(&heard, &[]);
}

// A guard from before what is owed was kept writes it back as it found
// it through its own nights, each ending whole: brought forward again,
// the guard warned of a measure owed for days that was made every
// night. A clear's ask as old stands, none being lost for it, and on
// healthy disks owes the measure's hours one as any does.
#[test]
fn a_measure_owed_since_before_the_last_whole_one_is_let_go_at_a_guards_first_step() {
    let home = Home::new();
    let [night, _] = halves();
    let day = NIGHT - HALF;
    let mut pressed = keeping(&home, night);
    stepped(&mut pressed, day);
    drop(pressed);
    let mut guard = healthy(&home, night);
    until(&mut guard, NIGHT, &|| !walks(&home, "holders").is_empty());
    drop(guard);
    // As the older guard left it: what the day owed, untouched.
    let carried = || {
        let mut memory = home.memory();
        memory["holders_owed"] = serde_json::json!({ "since": day, "asked": true });
        let kept = home.root.join("state").join(disk_guard::state::MEMORY);
        fs::write(kept, memory.to_string()).unwrap();
    };
    carried();
    let mut again = healthy(&home, night);
    let heard = hearing(&mut again);
    let late = day + 2.0 * DAY + 60.0;
    stepped(&mut again, late);
    heard_only(&heard, &["is measured in the measure's hours"]);
    let ask = serde_json::json!({ "since": late, "for_clear": true });
    assert_eq!(
        (
            again.status(late + 20.0).holders_owed_since,
            began(&home),
            home.memory().get("holders_owed")
        ),
        (None, Some(NIGHT), Some(&ask)),
        "a guard started on a memory that owes a measure from before the last whole one \
         says one is owed, the clear's own told as a disk's, or measured by day for it, \
         or lost the clear's ask"
    );
    // The ask as old stands: on a disk pressed at the first step it
    // measures once, by day, and warns of nothing.
    drop(again);
    carried();
    let mut pressed = keeping(&home, night);
    let heard = hearing(&mut pressed);
    stepped(&mut pressed, late + 600.0);
    let begins = format!(
        "begins at {}, a clear having been asked for",
        stamp(late + 600.0)
    );
    heard_first(&heard, &[&begins]);
    let warned = |line: &String| line.contains("has been owed");
    assert!(
        !heard.lock().unwrap().iter().any(warned),
        "a guard that let go of a stale measure warned of it: {:?}",
        heard.lock().unwrap()
    );
}

// Settled as a guard started, where no clock is known, a whole measure
// the ledger dates ahead of now, made while the clock ran ahead, let
// go of all that was owed at every start until the clock passed it:
// a disk pressed by day since was never measured, with no line said.
#[test]
fn a_last_whole_measure_dated_ahead_of_now_lets_go_of_nothing_owed() {
    let home = Home::new();
    let [night, _] = halves();
    // The clock three days ahead as the measure is made.
    let mut pressed = keeping(&home, night);
    until(&mut pressed, NIGHT + 3.0 * DAY, &|| {
        !walks(&home, "holders").is_empty()
    });
    drop(pressed);
    // Set right since, a disk pressed by day is owed a measure.
    let day = NIGHT - HALF;
    let mut memory = home.memory();
    memory["holders_owed"] = serde_json::json!({ "since": day });
    let kept = home.root.join("state").join(disk_guard::state::MEMORY);
    fs::write(kept, memory.to_string()).unwrap();
    let mut guard = healthy(&home, night);
    stepped(&mut guard, day + 60.0);
    assert_eq!(
        (
            guard.status(day + 90.0).holders_owed_since,
            owed_since(&home)
        ),
        (Some(day), Some(day)),
        "a guard let go of a measure owed by a last whole one dated ahead of now"
    );
}
