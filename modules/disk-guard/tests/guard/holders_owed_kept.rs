//! What a guard owes of a measure is kept the step it changes, and
//! not at the step's end: a guard stopped later in the step, staged
//! here as a step that fails after its disks are read, loses none of
//! it. And what a measure owes as it ends: a disk that fills as it
//! reads is owed one more, from then, and so is a clear asked for as
//! it reads, at once where a disk was pressed and in its hours where
//! none was. One that ended whole as its guard stopped is made no
//! second time, and what was cleared as it read is left to the
//! hours. With no hours a clear on healthy disks waits on the least
//! spacing between measures, and says so. `holders_owed.rs` holds
//! the rest of what a guard owes. Linux only, where a test's guard
//! has a home to measure.

use crate::counting_by_night::{NIGHT, heard_only, until};
use crate::daemon::{Home, walks};
use crate::holders_by_night::{HALF, began, halves, heard_first, hearing, keeping, stepped};
use crate::holders_owed::{
    DAY, Starter, clear_asked, failing_at, healthy, held, owed_since, refusing, staying_at, step_at,
};
use disk_guard::clock::stamp;
use disk_guard::daemon::Guard;
use disk_guard::holders::{LastMeasure, spacing};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

/// Has `guard` take its disks as pressed while the flag this gives is
/// raised, whatever the disk the case runs on is doing.
fn pressed_by_word(guard: &mut Guard) -> Arc<AtomicBool> {
    let pressed = Arc::new(AtomicBool::new(false));
    let says = Arc::clone(&pressed);
    guard.measure_pressed_by(Arc::new(move || says.load(Ordering::Relaxed)));
    pressed
}

/// A starter as `starts`, each of whose threads says once its
/// measure has ended, the ledger written: what this gives hears it.
fn telling(starts: Starter) -> (Starter, Receiver<()>) {
    let (ended, hears) = channel::<()>();
    let tells: Starter = Arc::new(move |job| {
        let ended = ended.clone();
        starts(Box::new(move || {
            job();
            // Unheard, the case having ended, is no fault.
            ended.send(()).unwrap_or_default();
        }))
    });
    (tells, hears)
}

/// A guard of healthy disks in `home`, which measures by day alone,
/// stopped between the end of a measure and the step that notes it:
/// the measure began at `NIGHT + 5.0` for a clear on a disk pressed
/// then, and where `cleared` says so another clear was made as it
/// read, on disks healthy by then.
fn stopped_as_its_measure_ended(home: &Home, cleared: bool) {
    home.cold_scratch("build");
    let [_, day] = halves();
    let mut guard = healthy(home, day);
    let pressed = pressed_by_word(&mut guard);
    let (starts, release) = held();
    let (starts, ended) = telling(starts);
    guard.measure_started_by(starts);
    pressed.store(true, Ordering::Relaxed);
    clear_asked(home, NIGHT);
    step_at(&mut guard, NIGHT).unwrap();
    step_at(&mut guard, NIGHT + 5.0).unwrap();
    assert_eq!(
        began(home),
        Some(NIGHT + 5.0),
        "a clear on a pressed disk began no measure at the step after"
    );
    pressed.store(false, Ordering::Relaxed);
    if cleared {
        clear_asked(home, NIGHT + 60.0);
        step_at(&mut guard, NIGHT + 60.0).unwrap();
    }
    // Its thread has written the ledger and ended, and no step of
    // the guard's notes it.
    drop(release);
    crate::waiting::heard("the measure's thread to end", &ended);
}

/// Strikes the ask from what the guard of `home` kept as owed, as a
/// guard from before a clear made as a measure read kept its ask left
/// it: the folder kept as cleared and nothing asked for it, what is
/// owed from before the measure that ended whole.
fn ask_struck(home: &Home) {
    let mut memory = home.memory();
    let owed = memory["holders_owed"].as_object_mut().unwrap();
    assert_eq!(
        owed.remove("asked"),
        Some(true.into()),
        "the guard stopped kept no ask to strike"
    );
    let kept = home.root.join("state").join(disk_guard::state::MEMORY);
    std::fs::write(kept, memory.to_string()).unwrap();
}

// Sized whole already and owed under two days, a guard says nothing as
// a disk is pressed by day, so nothing else kept the step.
#[test]
fn a_measure_owed_from_a_step_that_fails_is_kept() {
    let home = Home::new();
    home.cold_scratch("build");
    let [night, _] = halves();
    let mut guard = healthy(&home, night);
    let pressed = pressed_by_word(&mut guard);
    // Pressed for the one step, at which the measure begins: pressed
    // still as it ended, it would be owed another.
    pressed.store(true, Ordering::Relaxed);
    step_at(&mut guard, NIGHT).unwrap();
    assert_eq!(began(&home), Some(NIGHT), "the measure owed didn't begin");
    pressed.store(false, Ordering::Relaxed);
    until(&mut guard, NIGHT, &|| !walks(&home, "holders").is_empty());
    assert_eq!(
        owed_since(&home),
        None,
        "a measure ended whole on disks healthy since, and one is owed"
    );
    pressed.store(true, Ordering::Relaxed);
    failing_at(&home, &mut guard, NIGHT + HALF);
    assert_eq!(
        owed_since(&home),
        Some(NIGHT + HALF),
        "a step that failed after a disk was first pressed kept no measure as owed"
    );
}

// Kept at the step's end, a measure begun in a step that a stop cut
// was unknown to the guard started next, which two days on warned
// that none had begun in its hours.
#[test]
fn a_measure_begun_in_a_step_that_fails_is_kept_as_begun() {
    let home = Home::new();
    let [night, _] = halves();
    let mut guard = keeping(&home, night);
    failing_at(&home, &mut guard, NIGHT);
    assert_eq!(
        (
            began(&home),
            home.memory()["holders_owed"]["began"].as_f64()
        ),
        (Some(NIGHT), Some(NIGHT)),
        "a step that failed after a measure began kept nothing as begun"
    );
}

// A thread refused at a limit on tasks kept nothing as begun, so two
// days on the guard said none had begun in its hours, the guard not up
// in them: it was up, and its thread refused.
#[test]
fn a_thread_refused_in_a_step_that_fails_is_kept_and_warned_of_as_failed() {
    let home = Home::new();
    let [night, _] = halves();
    let mut guard = keeping(&home, night);
    let (starts, _refused, _tries) = refusing();
    guard.measure_started_by(starts);
    failing_at(&home, &mut guard, NIGHT);
    assert_eq!(
        home.memory()["holders_owed"]["failed"].as_f64(),
        Some(NIGHT),
        "a step that failed after a thread was refused kept no word of the refusal"
    );
    drop(guard);
    // By day, two days and a half on, the guard started since.
    let mut again = keeping(&home, night);
    let heard = hearing(&mut again);
    stepped(&mut again, NIGHT - HALF + 3.0 * DAY);
    let failed = format!("the last tried failed on {}", stamp(NIGHT));
    heard_first(&heard, &[&failed]);
}

// That the guard said a measure waits is kept so one started again
// within the day says nothing more: kept at the step's end, a step
// that a stop cut had the next guard say it again.
#[test]
fn that_a_measure_waits_is_kept_though_the_step_that_said_it_fails() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    failing_at(&home, &mut guard, NIGHT);
    assert_eq!(
        home.memory()["holders_owed"],
        serde_json::json!({ "since": NIGHT, "waited": NIGHT }),
        "a step that failed after the guard said a measure waits kept no word of it"
    );
}

// A measure's end let go of what was owed whatever the disks did as it
// read: a disk that filled and was cleared back to healthy inside its
// run owed nothing, each place walked before it filled sized before
// what filled it. One pressed from before the measure began is owed
// nothing more by it.
#[test]
fn a_disk_that_fills_as_a_measure_reads_is_owed_one_more_from_then() {
    let owed_after = |fills: bool| {
        let home = Home::new();
        home.cold_scratch("build");
        let [night, _] = halves();
        let mut guard = healthy(&home, night);
        let pressed = pressed_by_word(&mut guard);
        let (starts, release) = held();
        guard.measure_started_by(starts);
        // Pressed by day, so a measure is owed.
        pressed.store(true, Ordering::Relaxed);
        stepped(&mut guard, NIGHT - HALF);
        // Healthy as the measure begins where the disk fills later,
        // and pressed still where it never eased until the end.
        pressed.store(!fills, Ordering::Relaxed);
        stepped(&mut guard, NIGHT);
        assert_eq!(began(&home), Some(NIGHT), "the measure owed didn't begin");
        pressed.store(fills, Ordering::Relaxed);
        stepped(&mut guard, NIGHT + 60.0);
        pressed.store(false, Ordering::Relaxed);
        drop(release);
        until(&mut guard, NIGHT + 120.0, &|| {
            !walks(&home, "holders").is_empty()
        });
        (owed_since(&home), walks(&home, "holders").len())
    };
    assert_eq!(
        owed_after(true),
        (Some(NIGHT + 60.0), 1),
        "a disk that filled and eased as a measure read is owed none from when it \
         filled, or was measured again the same night"
    );
    assert_eq!(
        owed_after(false),
        (None, 1),
        "a disk pressed from before a measure began until it eased is owed another"
    );
}

// A measure's thread writes the ledger as it ends whole, and the guard
// notes the end a step later. Stopped between the two, the guard
// started next took the measure as unfinished and made it again the
// same night, saying it hadn't finished.
#[test]
fn a_measure_that_ended_whole_as_its_guard_stopped_is_made_no_second_time() {
    let home = Home::new();
    let [night, _] = halves();
    let mut guard = keeping(&home, night);
    let (starts, waits) = telling(Arc::new(|job| std::thread::Builder::new().spawn(job)));
    guard.measure_started_by(starts);
    step_at(&mut guard, NIGHT).unwrap();
    assert_eq!(began(&home), Some(NIGHT), "the measure owed didn't begin");
    // Its thread has written the ledger and ended, and no step of the
    // guard's notes it.
    crate::waiting::heard("the measure's thread to end", &waits);
    drop(guard);
    let mut again = keeping(&home, night);
    let heard = hearing(&mut again);
    stepped(&mut again, NIGHT + 60.0);
    assert_eq!(
        began(&home),
        Some(NIGHT),
        "a measure the ledger holds whole was made again by the guard started next"
    );
    // Its end went unsaid with the guard that stopped: the log held
    // that it began and nothing after.
    let made = format!(
        "begun at {} ended whole as the guard before stopped",
        stamp(NIGHT)
    );
    heard_only(&heard, &[&made]);
}

// A disk pressed by day begins a measure with a first clear; a second,
// made as it reads, eases the disk. Owed for the clear alone, no disk
// having filled after a step that found none pressed, it waited for
// the measure's hours, minutes after a disk was short of room.
#[test]
fn a_clear_asked_for_as_a_measure_reads_on_a_pressed_disk_is_read_at_once_and_once() {
    let home = Home::new();
    home.cold_scratch("build");
    let [_, day] = halves();
    let mut guard = healthy(&home, day);
    let pressed = pressed_by_word(&mut guard);
    let (starts, release) = held();
    guard.measure_started_by(starts);
    pressed.store(true, Ordering::Relaxed);
    clear_asked(&home, NIGHT);
    step_at(&mut guard, NIGHT).unwrap();
    step_at(&mut guard, NIGHT + 5.0).unwrap();
    assert_eq!(
        began(&home),
        Some(NIGHT + 5.0),
        "a clear on a pressed disk began no measure at the step after"
    );
    // Eased from the step after the one the measure began at, which
    // alone found it pressed, and two clears asked for as it reads.
    pressed.store(false, Ordering::Relaxed);
    clear_asked(&home, NIGHT + 60.0);
    step_at(&mut guard, NIGHT + 60.0).unwrap();
    clear_asked(&home, NIGHT + 65.0);
    stepped(&mut guard, NIGHT + 65.0);
    drop(release);
    until(&mut guard, NIGHT + 120.0, &|| {
        !walks(&home, "holders").is_empty()
    });
    assert_eq!(
        began(&home),
        Some(NIGHT + 120.0),
        "a clear that eased a pressed disk as a measure read waits for the measure's hours"
    );
    until(&mut guard, NIGHT + 180.0, &|| {
        walks(&home, "holders").len() >= 2
    });
    stepped(&mut guard, NIGHT + 240.0);
    assert_eq!(
        (
            began(&home),
            walks(&home, "holders").len(),
            home.memory().get("holders_owed")
        ),
        (Some(NIGHT + 120.0), 2, None),
        "the measure a clear asked for as one read began another, or left something owed"
    );
}

// A disk healthy as its hours' measure begins fills as that reads,
// the hours over by then, and a clear asked for eases it. No guard
// shipped took that clear as one on healthy disks: this holds that
// each step of a measure is read for a pressed disk, where taking
// the step it began at alone would have what the clear changed wait
// for the next hours, half a day after a disk was short of room.
#[test]
fn a_clear_on_a_disk_that_filled_as_a_measure_read_is_read_at_once_and_once() {
    let home = Home::new();
    home.cold_scratch("build");
    let [night, _] = halves();
    let mut guard = healthy(&home, night);
    let pressed = pressed_by_word(&mut guard);
    let (starts, release) = held();
    guard.measure_started_by(starts);
    // Pressed by day, so a measure is owed, and healthy as it begins.
    pressed.store(true, Ordering::Relaxed);
    stepped(&mut guard, NIGHT - HALF);
    pressed.store(false, Ordering::Relaxed);
    stepped(&mut guard, NIGHT);
    assert_eq!(began(&home), Some(NIGHT), "the measure owed didn't begin");
    let day = NIGHT + HALF;
    pressed.store(true, Ordering::Relaxed);
    clear_asked(&home, day);
    step_at(&mut guard, day).unwrap();
    pressed.store(false, Ordering::Relaxed);
    drop(release);
    until(&mut guard, day + 60.0, &|| {
        !walks(&home, "holders").is_empty()
    });
    assert_eq!(
        began(&home),
        Some(day + 60.0),
        "a clear that eased a disk filled as a measure read waits for the measure's hours"
    );
    until(&mut guard, day + 120.0, &|| {
        walks(&home, "holders").len() >= 2
    });
    stepped(&mut guard, day + 180.0);
    assert_eq!(
        (
            began(&home),
            walks(&home, "holders").len(),
            home.memory().get("holders_owed")
        ),
        (Some(day + 60.0), 2, None),
        "the measure a clear asked for as one read began another, or left something owed"
    );
}

// The night's measure runs past its hours on disks healthy throughout,
// and a clear is asked for by day as it reads. Taken as one on a
// pressed disk, it began a whole measure by day once that one ended.
#[test]
fn a_clear_asked_for_as_a_measure_reads_on_healthy_disks_waits_for_its_hours() {
    let home = Home::new();
    home.cold_scratch("build");
    let [night, _] = halves();
    let mut guard = healthy(&home, night);
    let (starts, release) = held();
    guard.measure_started_by(starts);
    // A clear by day owes the night its measure, which begins.
    clear_asked(&home, NIGHT - HALF);
    stepped(&mut guard, NIGHT - HALF);
    stepped(&mut guard, NIGHT);
    assert_eq!(began(&home), Some(NIGHT), "the measure owed didn't begin");
    let day = NIGHT + HALF;
    clear_asked(&home, day);
    step_at(&mut guard, day).unwrap();
    drop(release);
    until(&mut guard, day + 60.0, &|| {
        !walks(&home, "holders").is_empty()
    });
    stepped(&mut guard, day + 120.0);
    let owed = &home.memory()["holders_owed"];
    assert_eq!(
        (
            began(&home),
            walks(&home, "holders").len(),
            owed["since"].as_f64(),
            owed["for_clear"].as_bool(),
            owed["asked"].as_bool(),
            owed["cleared"].as_array().map(Vec::len)
        ),
        (Some(NIGHT), 1, Some(day + 60.0), Some(true), None, Some(1)),
        "a clear asked for as a measure read on healthy disks began one by day, or owes \
         its hours none, or lost its folder's mark"
    );
}

// An ask whose file stays as a measure reads is a clear made as it
// reads, as any is: the measure's end owes its hours one more, and
// its folder stays marked until that one reads it.
#[test]
fn a_clears_ask_whose_file_stays_as_a_measure_reads_is_owed_one_as_it_ends_whole() {
    let home = Home::new();
    home.cold_scratch("build");
    let [night, _] = halves();
    let mut guard = healthy(&home, night);
    let (starts, release) = held();
    guard.measure_started_by(starts);
    clear_asked(&home, NIGHT - HALF);
    stepped(&mut guard, NIGHT - HALF);
    stepped(&mut guard, NIGHT);
    assert_eq!(began(&home), Some(NIGHT), "the measure owed didn't begin");
    let day = NIGHT + HALF;
    clear_asked(&home, day);
    staying_at(&home, &mut guard, day);
    let asks = home.root.join("state").join(disk_guard::clears::DIR);
    std::fs::remove_dir_all(asks).unwrap();
    drop(release);
    until(&mut guard, day + 60.0, &|| {
        !walks(&home, "holders").is_empty()
    });
    stepped(&mut guard, day + 120.0);
    let owed = &home.memory()["holders_owed"];
    assert_eq!(
        (
            began(&home),
            owed["since"].as_f64(),
            owed["for_clear"].as_bool(),
            owed["cleared"].as_array().map(Vec::len)
        ),
        (Some(NIGHT), Some(day + 60.0), Some(true), Some(1)),
        "an ask whose file stayed as a measure read began one by day, or owes its hours \
         none though its folder is marked"
    );
    // The hours after read what it changed and end the mark.
    until(&mut guard, NIGHT + DAY, &|| {
        walks(&home, "holders").len() >= 2
    });
    stepped(&mut guard, NIGHT + DAY + 60.0);
    assert_eq!(
        home.memory().get("holders_owed"),
        None,
        "the hours' measure of a clear whose file stayed left something owed"
    );
}

// A clear's ask is kept in the memory before its file is let go. Kept
// once the file had gone, a guard stopped between the two left neither
// the file nor the memory to say a clear was asked for. No case stops
// a guard there, so the case lets go of the file itself, and reads
// what the memory on disk holds as it is asked to.
#[test]
fn a_clears_ask_is_kept_by_the_moment_its_file_is_let_go() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    let kept = Arc::new(std::sync::Mutex::new(None));
    let (into, state) = (Arc::clone(&kept), home.root.join("state"));
    guard.clear_let_go_by(Arc::new(move |file| {
        let memory = std::fs::read(state.join(disk_guard::state::MEMORY))?;
        let memory: serde_json::Value = serde_json::from_slice(&memory)?;
        *into.lock().unwrap() = Some(memory["holders_owed"].clone());
        disk_guard::clears::done(file)
    }));
    clear_asked(&home, NIGHT);
    step_at(&mut guard, NIGHT).unwrap();
    let kept = kept
        .lock()
        .unwrap()
        .take()
        .expect("the ask's file was let go");
    assert_eq!(
        (
            kept["cleared"].as_array().map(Vec::len),
            kept["asked"].as_bool()
        ),
        (Some(1), Some(true)),
        "the memory on disk held no word of a clear as its ask's file was let go"
    );
}

// A measure a clear asked for is owed again, at once, where its guard
// ends before it does. One that ended whole as its guard stopped is
// made already: carried over as asked for all the same, the guard
// started next read every place a second time, at any hour.
#[test]
fn a_measure_a_clear_asked_for_that_ended_whole_as_its_guard_stopped_asks_for_no_other() {
    let home = Home::new();
    stopped_as_its_measure_ended(&home, false);
    let [_, day] = halves();
    let mut again = healthy(&home, day);
    stepped(&mut again, NIGHT + 60.0);
    assert_eq!(
        (began(&home), home.memory().get("holders_owed")),
        (Some(NIGHT + 5.0), None),
        "a measure a clear asked for, whole as its guard stopped, was made again or is owed"
    );
}

// What the disks did as a measure read goes with its guard. A clear
// made as one read, the guard stopped before it noted the measure's
// end, is left to the hours by the guard started next on healthy
// disks, and says so. An older guard kept no ask for such a clear,
// and the guard started next found its folder kept as cleared with
// no measure to come: it asks for it at its first step, to the same
// end.
#[test]
fn a_clear_made_as_a_measure_read_that_no_step_noted_ended_is_left_to_its_hours() {
    for asked in [true, false] {
        let home = Home::new();
        stopped_as_its_measure_ended(&home, true);
        if !asked {
            ask_struck(&home);
        }
        let [_, day] = halves();
        let mut again = healthy(&home, day);
        let heard = hearing(&mut again);
        stepped(&mut again, NIGHT + 120.0);
        let owed = &home.memory()["holders_owed"];
        assert_eq!(
            (
                began(&home),
                owed["since"].as_f64(),
                owed["for_clear"].as_bool(),
                owed["cleared"].as_array().map(Vec::len)
            ),
            (Some(NIGHT + 5.0), Some(NIGHT + 120.0), Some(true), Some(1)),
            "a clear made as a measure read, whole as its guard stopped, was read by day \
             on healthy disks, or owes its hours none, or lost its folder's mark, its ask \
             kept: {asked}"
        );
        heard_only(
            &heard,
            &[
                "ended whole as the guard before stopped",
                "is measured in the measure's hours",
            ],
        );
    }
}

// The folder an older guard left cleared with nothing owed or asked
// was asked for only where the ledger gave a whole measure dated at
// or before now: a ledger lost since, or one dated ahead of a clock
// set back, left the mark standing with no measure to come.
#[test]
fn a_folder_left_cleared_is_asked_for_though_the_ledger_gives_no_whole_measure_to_settle_by() {
    for lost in [true, false] {
        let home = Home::new();
        stopped_as_its_measure_ended(&home, true);
        let [_, day] = halves();
        let mut noted = healthy(&home, day);
        stepped(&mut noted, NIGHT + 120.0);
        drop(noted);
        // As the older guard left it: the folder kept, and no more.
        let state = home.root.join("state");
        let mut memory = home.memory();
        let cleared = memory["holders_owed"]["cleared"].clone();
        assert_eq!(
            cleared.as_array().map(Vec::len),
            Some(1),
            "no folder is kept as cleared"
        );
        memory["holders_owed"] = serde_json::json!({ "cleared": cleared });
        std::fs::write(state.join(disk_guard::state::MEMORY), memory.to_string()).unwrap();
        // The measure began at `NIGHT + 5.0`: a step before then finds
        // the ledger's whole one ahead of its clock.
        let at = if lost {
            std::fs::remove_file(state.join(disk_guard::ledger::FILE)).unwrap();
            NIGHT + 180.0
        } else {
            NIGHT + 1.0
        };
        let mut again = healthy(&home, day);
        step_at(&mut again, at).unwrap();
        let owed = &home.memory()["holders_owed"];
        assert_eq!(
            (
                owed["since"].as_f64(),
                owed["for_clear"].as_bool(),
                owed["cleared"].as_array().map(Vec::len)
            ),
            (Some(at), Some(true), Some(1)),
            "a folder left cleared with nothing owed wasn't asked for at the first step, \
             the ledger lost: {lost}"
        );
    }
}

// The same clear, a disk pressed at the first step of the guard
// started next, is read at once: the disk is short of room now,
// whatever it was as the measure read.
#[test]
fn a_clear_made_as_a_measure_read_that_no_step_noted_ended_is_read_at_once_on_a_pressed_disk() {
    for asked in [true, false] {
        let home = Home::new();
        stopped_as_its_measure_ended(&home, true);
        if !asked {
            ask_struck(&home);
        }
        let [_, day] = halves();
        let mut again = healthy(&home, day);
        pressed_by_word(&mut again).store(true, Ordering::Relaxed);
        step_at(&mut again, NIGHT + 120.0).unwrap();
        assert_eq!(
            began(&home),
            Some(NIGHT + 120.0),
            "a clear made as a measure read waits for its hours on a disk pressed at the \
             first step of the guard started next, its ask kept: {asked}"
        );
    }
}

// With no hours a clear on healthy disks waits on the least spacing
// between measures, up to twelve hours, and nothing in the log said
// so between the clear's pass and the measure. Unread only while a
// measure was owed for it alone, it stopped counting as the disks
// having moved once one was pressed, which then kept the cleared
// folder's old size for up to six hours. One made in the step a
// measure began, after it, is dated as that measure is: read by its
// date as what is owed is, it counted as read once a disk was pressed.
#[test]
fn with_no_hours_a_clear_inside_the_spacing_says_when_it_is_read_and_is_though_a_disk_fills() {
    for (as_it_began, restarted) in [(false, false), (true, false), (false, true), (true, true)] {
        spaced_though_a_disk_fills(as_it_began, restarted);
    }
}

/// A guard in `home` that keeps its measures to no hours, as a Mac's
/// does, with the flag its disks are pressed by and what it says of
/// a measure.
fn hourless(home: &Home) -> (Guard, Arc<AtomicBool>, Arc<Mutex<Vec<String>>>) {
    let mut config = crate::unpaced(home.config("0%", "0%"));
    config.holders.hours = None;
    let mut guard = Guard::new(config, &home.places()).unwrap();
    let pressed = pressed_by_word(&mut guard);
    let heard = hearing(&mut guard);
    (guard, pressed, heard)
}

/// The lines `heard` that hold `words`.
fn said(heard: &Mutex<Vec<String>>, words: &str) -> Vec<String> {
    let heard = heard.lock().unwrap();
    let said = heard.iter().filter(|line| line.contains(words));
    said.cloned().collect()
}

/// A guard with no hours whose second clear is made inside the least
/// spacing after its first's measure, in the step that measure began
/// where `as_it_began` says so and ten minutes on where not, with one
/// more made five seconds after that: each says once when it is
/// read, and is then, a disk pressed meanwhile. Where `restarted`
/// says so the guard is started again inside the spacing, the disk
/// pressed still, as the switch that carries a change has it.
fn spaced_though_a_disk_fills(as_it_began: bool, restarted: bool) {
    let home = Home::new();
    home.cold_scratch("build");
    let (mut guard, pressed, heard) = hourless(&home);
    // The first clear is read at the step after it, none made yet.
    clear_asked(&home, NIGHT);
    step_at(&mut guard, NIGHT).unwrap();
    if as_it_began {
        clear_asked(&home, NIGHT + 5.0);
    }
    step_at(&mut guard, NIGHT + 5.0).unwrap();
    until(&mut guard, NIGHT + 6.0, &|| {
        !walks(&home, "holders").is_empty()
    });
    let last: LastMeasure =
        serde_json::from_value(home.memory()["holders_measured"].clone()).unwrap();
    assert_eq!(
        last.at,
        NIGHT + 5.0,
        "the first clear's measure didn't begin"
    );
    // By how long that one took, so no clock of the case's sets when
    // the spacing ends. The steps beside it stand clear of that
    // second: a spacing longer than its least is a fraction, which
    // added to the measure's date rounds to either side of it.
    let spaced = last.at + spacing(&last);
    if !as_it_began {
        clear_asked(&home, NIGHT + 600.0);
    }
    step_at(&mut guard, NIGHT + 600.0).unwrap();
    // One more inside the same spacing says its own line, with the
    // same date: the line is said at each step an ask ends at. Made where the
    // newest kept is the one of the measure's own step, that one
    // would no longer be the one read.
    if !as_it_began {
        clear_asked(&home, NIGHT + 605.0);
    }
    step_at(&mut guard, NIGHT + 605.0).unwrap();
    step_at(&mut guard, NIGHT + 607.0).unwrap();
    pressed.store(true, Ordering::Relaxed);
    step_at(&mut guard, NIGHT + 610.0).unwrap();
    let waits = said(&heard, "least spacing");
    let measured = format!("is measured from {}", stamp(spaced));
    let clears = 2 - usize::from(as_it_began);
    assert!(
        waits.len() == clears && waits.iter().all(|line| line.contains(&measured)),
        "each clear inside the spacing wasn't said once to wait, with when it ends, made \
         as a measure began: {as_it_began}: {waits:?}"
    );
    let (mut guard, heard) = if restarted {
        drop(guard);
        let (again, pressed, heard) = hourless(&home);
        pressed.store(true, Ordering::Relaxed);
        (again, heard)
    } else {
        (guard, heard)
    };
    step_at(&mut guard, spaced - 5.0).unwrap();
    // The guard started again says none of its own: no ask ends
    // at a step of its.
    assert_eq!(
        said(&heard, "least spacing").len(),
        if restarted { 0 } else { clears },
        "a clear's wait was said again inside the spacing, its guard started again: {restarted}"
    );
    assert_eq!(
        began(&home),
        Some(NIGHT + 5.0),
        "a clear began a measure inside the least spacing between them, made as a \
         measure began: {as_it_began}, its guard started again: {restarted}"
    );
    step_at(&mut guard, spaced + 1.0).unwrap();
    assert_eq!(
        began(&home),
        Some(spaced + 1.0),
        "a clear waiting on the spacing wasn't read as it ended, a disk pressed since, \
         made as a measure began: {as_it_began}, its guard started again: {restarted}"
    );
    // The disk pressed since owes a measure of its own, so the line
    // says the clear and nothing of the disks.
    let begins = format!(
        "begins at {}, a clear having been asked for that none has read",
        stamp(spaced + 1.0)
    );
    assert_eq!(
        said(&heard, &begins).len(),
        1,
        "the measure didn't say a clear nothing had read asked for it, its guard started \
         again: {restarted}: {:?}",
        heard.lock().unwrap()
    );
}
