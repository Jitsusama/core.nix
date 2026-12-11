//! What a guard owes of a measure is kept the step it changes, and
//! not at the step's end: a guard stopped later in the step, staged
//! here as a step that fails after its disks are read, loses none of
//! it. And a disk that fills as a measure reads is owed one more,
//! from then. `holders_owed.rs` holds the rest of what a guard owes.
//! Linux only, where a test's guard has a home to measure.

use crate::counting_by_night::{NIGHT, until};
use crate::daemon::{Home, walks};
use crate::holders_by_night::{HALF, began, halves, heard_first, hearing, keeping, stepped};
use crate::holders_owed::{DAY, Starter, failing_at, healthy, held, owed_since, refusing, step_at};
use disk_guard::clock::stamp;
use disk_guard::daemon::Guard;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Has `guard` take its disks as pressed while the flag this gives is
/// raised, whatever the disk the case runs on is doing.
fn pressed_by_word(guard: &mut Guard) -> Arc<AtomicBool> {
    let pressed = Arc::new(AtomicBool::new(false));
    let says = Arc::clone(&pressed);
    guard.measure_pressed_by(Arc::new(move || says.load(Ordering::Relaxed)));
    pressed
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
    failing_at(&home, &mut guard, NIGHT + HALF, 0o000);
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
    failing_at(&home, &mut guard, NIGHT, 0o000);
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
    failing_at(&home, &mut guard, NIGHT, 0o000);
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
    failing_at(&home, &mut guard, NIGHT, 0o000);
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
    let (ended, waits) = std::sync::mpsc::channel::<()>();
    let starts: Starter = Arc::new(move |job| {
        let ended = ended.clone();
        std::thread::Builder::new().spawn(move || {
            job();
            // Unheard, the case having ended, is no fault.
            ended.send(()).unwrap_or_default();
        })
    });
    guard.measure_started_by(starts);
    step_at(&mut guard, NIGHT).unwrap();
    assert_eq!(began(&home), Some(NIGHT), "the measure owed didn't begin");
    // Its thread has written the ledger and ended, and no step of the
    // guard's notes it.
    waits.recv().unwrap();
    drop(guard);
    let mut again = keeping(&home, night);
    stepped(&mut again, NIGHT + 60.0);
    assert_eq!(
        began(&home),
        Some(NIGHT),
        "a measure the ledger holds whole was made again by the guard started next"
    );
}
