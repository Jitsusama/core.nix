//! What a clear someone asked for owes of a measure of what holds the
//! disks, and what status says of a folder cleared until one reads
//! it: on disks that owe no measure the clear owes the measure's hours
//! one, however many the day holds, and reads none by day.
//! `holders_owed.rs` holds the rest of what a guard owes. Linux only,
//! where a test's guard has a home to measure.

use crate::counting_by_night::{NIGHT, heard_only, until};
use crate::daemon::{Home, walks};
use crate::holders_by_night::{HALF, began, halves, hearing, keeping, stepped};
use crate::holders_owed::{DAY, clear_asked, failing_at, healthy, owed_since, step_at};
use disk_guard::clock::stamp;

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
    // Owed, and no holder sized yet, which the guard says once too.
    let waits = "is measured in the measure's hours";
    heard_only(&heard, &[waits, "hasn't been measured whole yet", waits]);
    // In its hours, the one measure, which says what it is for.
    let hours = NIGHT + HALF;
    until(&mut guard, hours, &|| !walks(&home, "holders").is_empty());
    stepped(&mut guard, hours + 60.0);
    assert_eq!(
        (
            began(&home),
            walks(&home, "holders").len(),
            home.memory().get("holders_owed")
        ),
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
    // Sized whole by a night's measure, of a guard whose disk is
    // pressed; healthy after, as the same memory read by another.
    let mut pressed = keeping(&home, night);
    until(&mut pressed, NIGHT, &|| !walks(&home, "holders").is_empty());
    drop(pressed);
    let mut guard = healthy(&home, night);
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
// back to back, for as long as the file stood.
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
    // Let go, it asks once, and the step after begins its measure.
    step_at(&mut guard, NIGHT + 10.0).unwrap();
    step_at(&mut guard, NIGHT + 15.0).unwrap();
    assert_eq!(
        began(&home),
        Some(NIGHT + 15.0),
        "an ask let go at last began no measure at the step after"
    );
}
