//! What a clear someone asked for owes of a measure of what holds the
//! disks, and what status says of a folder cleared until one reads
//! it: on disks that owe no measure the clear owes the measure's hours
//! one, however many the day holds, and reads none by day.
//! `holders_owed.rs` holds the rest of what a guard owes. Linux only,
//! where a test's guard has a home to measure.

use crate::cli::Machine;
use crate::counting_by_night::{NIGHT, heard_only, until};
use crate::daemon::{Home, walks};
use crate::holders_by_night::{HALF, began, halves, hearing, keeping, stepped};
use crate::holders_owed::{DAY, clear_asked, failing_at, healthy, owed_since, step_at};
use disk_guard::cli::{Env, owed_at_a_glance};
use disk_guard::clock::stamp;
use disk_guard::daemon::Guard;

/// Steps `guard` in its hours, half a day past `NIGHT`, until a
/// measure is journalled, and gives when the one kept began, how
/// many are journalled and what is owed still.
fn measured_in_its_hours(
    home: &Home,
    guard: &mut Guard,
) -> (Option<f64>, usize, Option<serde_json::Value>) {
    let hours = NIGHT + HALF;
    until(guard, hours, &|| !walks(home, "holders").is_empty());
    stepped(guard, hours + 60.0);
    let owed = home.memory().get("holders_owed").cloned();
    (began(home), walks(home, "holders").len(), owed)
}

// A clear by hand on disks that owed no measure ended its ask with
// nothing owed, so nothing read what it changed until a disk was next
// pressed. It owes the measure's hours one, however many clears the
// day holds, and reads none by day.
#[test]
fn a_clear_on_disks_that_owe_no_measure_owes_its_hours_one_and_reads_none_by_day() {
    let home = Home::new();
    home.cold_scratch("build");
    let [_, day] = halves();
    let mut guard = healthy(&home, day);
    let heard = hearing(&mut guard);
    clear_asked(&home, NIGHT);
    stepped(&mut guard, NIGHT);
    clear_asked(&home, NIGHT + 60.0);
    stepped(&mut guard, NIGHT + 60.0);
    assert_eq!(
        (began(&home), owed_since(&home)),
        (None, Some(NIGHT + 5.0)),
        "two clears on disks that owe no measure began one outside its hours, or owe \
         its hours none from the step after the first"
    );
    assert_eq!(
        guard.status(NIGHT + 90.0).holders_owed_since,
        None,
        "a measure owed for a clear alone is told as one a disk short of room is owed"
    );
    // The account's glance, of the memory the guard itself saved.
    let env = Env {
        boot: None,
        system_boot: None,
        state: home.root.join("state"),
        ..Machine::new().env
    };
    assert_eq!(
        owed_at_a_glance(&env),
        None,
        "a glance at the memory a guard saved says a clear's measure as a disk's"
    );
    // Owed, and no holder sized yet, which the guard says once too.
    let waits = "is measured in the measure's hours";
    heard_only(&heard, &[waits, "hasn't been measured whole yet", waits]);
    // In its hours, the one measure, which says what it is for.
    let hours = NIGHT + HALF;
    assert_eq!(
        measured_in_its_hours(&home, &mut guard),
        (Some(hours), 1, None),
        "what two clears changed wasn't measured once as its hours came, or something \
         is owed still"
    );
    let begins = format!(
        "begins at {}, a clear having been asked for on disks that owed no measure",
        stamp(hours)
    );
    assert!(
        heard.lock().unwrap()[3].contains(&begins),
        "the measure didn't say a clear asked for it: {:?}",
        heard.lock().unwrap()
    );
}

// Kept in the memory, an ask that stood on healthy disks would reach
// the guard started next, and the step a disk first turned filling,
// days on, a whole measure began by day, saying a clear had been asked
// for. It is the kept ask this guards: before it was kept the ask
// ended with its guard.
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

// What a clear by day changed is read in the measure's hours, and
// until then status said the folder's size from before the clear as
// if it held it still.
#[test]
fn a_holder_cleared_by_day_says_its_size_is_from_before_until_a_measure_reads_it() {
    let home = Home::new();
    let [night, _] = halves();
    // Sized whole by the night's measure a disk pressed by day was
    // owed, on disks healthy by then, as the same memory read by
    // another guard: ended on healthy disks, it leaves nothing owed.
    // The day's passes took what the pressed guard was given to
    // hold, so the night is given its own.
    let mut pressed = keeping(&home, night);
    stepped(&mut pressed, NIGHT - HALF);
    drop(pressed);
    home.cold_scratch("build");
    let mut guard = healthy(&home, night);
    until(&mut guard, NIGHT, &|| !walks(&home, "holders").is_empty());
    assert_eq!(
        owed_since(&home),
        None,
        "a measure ended whole on healthy disks, and one is owed still"
    );
    let day = NIGHT + HALF;
    let sized = guard.status(day).holders;
    let holder = sized.first().expect("the night's measure sized no holder");
    assert_eq!(
        holder.cleared, None,
        "a holder no clear was asked of says one was"
    );
    disk_guard::clears::ask(&home.root.join("state"), &holder.path, day).unwrap();
    stepped(&mut guard, day);
    let told = guard.status(day + 30.0).holders;
    let marked = told.iter().find(|told| told.path == holder.path);
    let marked = marked.expect("a holder a clear was asked of is gone from the status");
    assert_eq!(
        (marked.cleared, began(&home)),
        (Some(day), Some(NIGHT)),
        "a holder cleared by day doesn't say since when its size is from before, or a \
         measure began by day for it"
    );
    assert!(
        marked.says.contains("A clear was asked of it on")
            && marked
                .says
                .ends_with("it's sized again at the next measure."),
        "a holder cleared by day says its old size as if it held it still: {}",
        marked.says
    );
    until(&mut guard, NIGHT + DAY, &|| {
        walks(&home, "holders").len() >= 2
    });
    let after = guard.status(NIGHT + DAY + 30.0).holders;
    assert!(
        after.iter().all(|told| told.cleared.is_none()),
        "a holder sized since its clear says its size is from before: {after:?}"
    );
    assert_eq!(
        home.memory().get("holders_owed"),
        None,
        "the measure that read what a clear changed left something owed"
    );
}

// An ask whose file can't be let go is taken again at each step. Kept
// as asked each time, a disk that owed a measure was measured by day,
// back to back, for as long as the file stood; kept as asked in the
// memory on disk alone, each guard started while it stood began one.
#[test]
fn a_clears_ask_whose_file_stays_asks_for_no_measure_until_it_goes() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    clear_asked(&home, NIGHT);
    failing_at(&home, &mut guard, NIGHT, 0o555);
    failing_at(&home, &mut guard, NIGHT + 5.0, 0o555);
    assert_eq!(
        began(&home),
        None,
        "an ask whose file stayed began a measure outside its hours"
    );
    drop(guard);
    let mut guard = keeping(&home, day);
    failing_at(&home, &mut guard, NIGHT + 6.0, 0o555);
    failing_at(&home, &mut guard, NIGHT + 7.0, 0o555);
    assert_eq!(
        began(&home),
        None,
        "a guard started while an ask's file stayed began a measure outside its hours"
    );
    // Let go, it asks once, and the step after begins its measure.
    step_at(&mut guard, NIGHT + 10.0).unwrap();
    step_at(&mut guard, NIGHT + 15.0).unwrap();
    assert_eq!(
        began(&home),
        Some(NIGHT + 15.0),
        "an ask let go at last began no measure at the step after"
    );
}

// On disks that owed nothing the ask whose file stayed left its
// folder marked with nothing owed: once the file went by another
// hand no measure was to come, and the mark stood until a disk was
// next pressed.
#[test]
fn a_clears_ask_whose_file_stays_on_healthy_disks_owes_its_hours_one_measure() {
    let home = Home::new();
    home.cold_scratch("build");
    let [_, day] = halves();
    let mut guard = healthy(&home, day);
    clear_asked(&home, NIGHT);
    failing_at(&home, &mut guard, NIGHT, 0o555);
    failing_at(&home, &mut guard, NIGHT + 5.0, 0o555);
    assert_eq!(
        home.memory()["holders_owed"]["cleared"][0]["at"].as_f64(),
        Some(NIGHT),
        "an ask whose file stayed dated its clear again at the step after"
    );
    drop(guard);
    // A guard started while the file stands takes it again, and owes
    // no more for it. Its first step made the clear again, and dates
    // it: the once is each guard's.
    let mut guard = healthy(&home, day);
    failing_at(&home, &mut guard, NIGHT + 10.0, 0o555);
    failing_at(&home, &mut guard, NIGHT + 15.0, 0o555);
    let owed = &home.memory()["holders_owed"];
    assert_eq!(
        (
            owed["asked"].as_bool(),
            owed["since"].as_f64(),
            owed["for_clear"].as_bool(),
            owed["cleared"].as_array().map(Vec::len),
            owed["cleared"][0]["at"].as_f64(),
            began(&home)
        ),
        (
            None,
            Some(NIGHT),
            Some(true),
            Some(1),
            Some(NIGHT + 10.0),
            None
        ),
        "an ask whose file stayed on healthy disks asks for a measure by day, or owes \
         its hours none from its first step, or keeps no folder as cleared by the guard \
         that last took it first"
    );
    // Its file gone by another hand, the hours' measure reads what
    // the clear changed and ends the mark.
    let asks = home.root.join("state").join(disk_guard::clears::DIR);
    std::fs::remove_dir_all(asks).unwrap();
    assert_eq!(
        measured_in_its_hours(&home, &mut guard),
        (Some(NIGHT + HALF), 1, None),
        "what a clear whose file stayed changed wasn't measured once as its hours came, \
         or something is owed still"
    );
}
