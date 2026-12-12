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
use crate::holders_owed::{
    DAY, clear_asked, healthy, owed_since, read_only_at, staying_at, staying_until, step_at,
};
use disk_guard::cli::{Env, owed_at_a_glance};
use disk_guard::clock::stamp;
use disk_guard::daemon::Guard;
use disk_guard::hours::Hours;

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

/// A guard on healthy disks whose holders its `night`'s measure sized
/// whole, a disk pressed by day having owed it, as the same memory
/// read by another guard: ended on healthy disks, it leaves nothing
/// owed. The day's passes took what the pressed guard was given to
/// hold, so the night is given its own.
fn sized_by_night(home: &Home, night: Hours) -> Guard {
    let mut pressed = keeping(home, night);
    stepped(&mut pressed, NIGHT - HALF);
    drop(pressed);
    home.cold_scratch("build");
    let mut guard = healthy(home, night);
    until(&mut guard, NIGHT, &|| !walks(home, "holders").is_empty());
    guard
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
    let mut guard = sized_by_night(&home, night);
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

/// The lines among `heard` that hold `words`.
fn saying(heard: &std::sync::Mutex<Vec<String>>, words: &str) -> Vec<String> {
    let heard = heard.lock().unwrap();
    let holds = heard.iter().filter(|line| line.contains(words));
    holds.cloned().collect()
}

/// What the guard says of a clear made whose ask's file stays.
const STAYS: &str = "can't be removed";

/// What it says of such a file once it is gone.
const GONE: &str = "which stayed, is gone";

// An ask whose file can't be let go was taken again at each step: the
// clear was made again every few seconds, and the step ended there,
// before its passes, its save and its status, with no ask after it
// ever taken. It is made once by the guard that takes it, and asks
// for its measure as any does. The file is the ask by itself, so a
// guard started while it stands makes the clear once more.
#[test]
fn a_clears_ask_whose_file_stays_is_made_once_by_each_guard_and_asks_as_any_does() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    let heard = hearing(&mut guard);
    // A step that clears journals one walk, however many its asks.
    let cleared = || walks(&home, "clear").len();
    clear_asked(&home, NIGHT);
    let state = home.root.join("state");
    let (file, ask) = disk_guard::clears::asked(&state).unwrap().remove(0);
    // What the pressed disk's pass takes, in the step the file stays.
    let cold = home.root.join("scratch/build");
    assert!(cold.exists(), "nothing for a pass to take");
    staying_at(&home, &mut guard, NIGHT);
    assert!(
        !cold.exists(),
        "a step with an ask whose file stays ended before its passes"
    );
    staying_at(&home, &mut guard, NIGHT + 5.0);
    assert_eq!(
        (cleared(), began(&home)),
        (1, Some(NIGHT + 5.0)),
        "an ask whose file stayed was cleared again at the step after, or began no \
         measure there, as any clear does on a disk that owes one"
    );
    // Each measure is read whole before the next clear, so the memory
    // the guard started next reads owes and asks for nothing: a
    // measure it begins is for the clears it made.
    let measured = |whole: usize| walks(&home, "holders").len() == whole;
    staying_until(&home, &mut guard, NIGHT + 5.0, &|| measured(1));
    // One asked for after it is taken, though the first still stands.
    let other = home.root.join("scratch/nor-here");
    std::fs::create_dir_all(&other).unwrap();
    disk_guard::clears::ask(&home.root.join("state"), &other, NIGHT + 6.0).unwrap();
    staying_at(&home, &mut guard, NIGHT + 10.0);
    staying_at(&home, &mut guard, NIGHT + 15.0);
    assert_eq!(
        (cleared(), began(&home)),
        (2, Some(NIGHT + 15.0)),
        "an ask made after one whose file stays was never taken, or one of them \
         twice, or began no measure at the step after"
    );
    staying_until(&home, &mut guard, NIGHT + 15.0, &|| measured(2));
    // Said as each clear is made, so a clear made twice is said twice.
    let stood = saying(&heard, STAYS);
    assert_eq!(
        stood.len(),
        2,
        "a file that stays wasn't said the once for each of two clears: {stood:?}"
    );
    let named = [&file, &ask.path].map(|path| disk_guard::quoted(path));
    assert!(
        named.iter().all(|name| stood[0].contains(name)),
        "the line names other than the file to remove and its folder, {named:?}: {stood:?}"
    );
    drop(guard);
    let mut guard = keeping(&home, day);
    let heard = hearing(&mut guard);
    staying_at(&home, &mut guard, NIGHT + 20.0);
    staying_at(&home, &mut guard, NIGHT + 25.0);
    assert_eq!(
        began(&home),
        Some(NIGHT + 25.0),
        "a guard started while asks' files stood began no measure for the clears it \
         made, at the step after it made them"
    );
    let dated: Vec<_> = home.memory()["holders_owed"]["cleared"]
        .as_array()
        .map(|cleared| {
            cleared
                .iter()
                .map(|cleared| cleared["at"].as_f64())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        (cleared(), dated),
        (3, vec![Some(NIGHT + 20.0); 2]),
        "a guard started while two asks' files stood didn't make each clear at its \
         first step, and neither at its second"
    );
    // Let go at the first step that can, with no clear made for it.
    step_at(&mut guard, NIGHT + 30.0).unwrap();
    assert_eq!(
        (
            cleared(),
            disk_guard::clears::asked(&home.root.join("state")).unwrap()
        ),
        (3, Vec::new()),
        "asks whose files stayed weren't let go once they could be, or were cleared \
         again as they went"
    );
    let (stood, gone) = (saying(&heard, STAYS), saying(&heard, GONE));
    assert_eq!(
        (stood.len(), gone.len()),
        (2, 2),
        "the guard started next didn't say each file once as it stayed and once as it \
         went: {stood:?}, {gone:?}"
    );
}

// A file that stands and doesn't read at a step is listed with no
// ask. Kept as made only while listed, it was forgotten there, and
// its clear made again by the step that read it next.
#[test]
fn a_clears_ask_whose_file_stays_and_reads_at_no_step_between_is_made_once() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    let heard = hearing(&mut guard);
    clear_asked(&home, NIGHT);
    let state = home.root.join("state");
    let (file, _) = disk_guard::clears::asked(&state).unwrap().remove(0);
    staying_at(&home, &mut guard, NIGHT);
    let ask = std::fs::read(&file).unwrap();
    std::fs::write(&file, "{").unwrap();
    staying_at(&home, &mut guard, NIGHT + 5.0);
    std::fs::write(&file, ask).unwrap();
    staying_at(&home, &mut guard, NIGHT + 10.0);
    assert_eq!(
        (walks(&home, "clear").len(), saying(&heard, STAYS).len()),
        (1, 1),
        "a clear whose ask's file stayed, and read at no step between, was made again"
    );
    // Let go once it can be, though it reads at none.
    std::fs::write(&file, "{").unwrap();
    step_at(&mut guard, NIGHT + 15.0).unwrap();
    let gone = saying(&heard, GONE);
    assert!(
        !file.exists() && gone.len() == 1 && gone[0].contains(&disk_guard::quoted(&file)),
        "a made ask's file that reads no longer wasn't let go, or not said gone by its \
         name the once: {gone:?}"
    );
}

// Said the once, as its clear was made, a file that stood for weeks
// left the journal, and the guard started next made the clear again
// of a folder nothing had named since. It is said again each day it
// stands, and not at each step that tries it.
#[test]
fn a_clears_ask_whose_file_stays_is_said_again_a_day_on_and_at_no_step_before() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    let heard = hearing(&mut guard);
    clear_asked(&home, NIGHT);
    let state = home.root.join("state");
    let folder = disk_guard::clears::asked(&state).unwrap().remove(0).1.path;
    guard.clear_let_go_by(std::sync::Arc::new(|_| {
        Err(std::io::Error::other("held by the case"))
    }));
    let still = |heard: &std::sync::Mutex<Vec<String>>| saying(heard, "stands still");
    step_at(&mut guard, NIGHT).unwrap();
    step_at(&mut guard, NIGHT + 5.0).unwrap();
    step_at(&mut guard, NIGHT + DAY - 5.0).unwrap();
    assert_eq!(
        (saying(&heard, STAYS).len(), still(&heard).len()),
        (1, 0),
        "a file that stays was said again at a step inside the day"
    );
    step_at(&mut guard, NIGHT + DAY).unwrap();
    step_at(&mut guard, NIGHT + DAY + 5.0).unwrap();
    let again = still(&heard);
    assert!(
        again.len() == 1 && again[0].contains("held by the case"),
        "a file that stays wasn't said the once more a day on, with why it stays: {again:?}"
    );
    // The first line has left the journal by the time a guard started
    // next clears the folder again, so the line a day on names it,
    // and both are warnings, which is how a person finds them.
    let first = saying(&heard, STAYS);
    let level = disk_guard::WARNING_LEVEL;
    assert!(
        again[0].contains(&disk_guard::quoted(&folder))
            && again[0].starts_with(level)
            && first[0].starts_with(level),
        "a file that stays isn't said as a warning each time, or the line a day on \
         doesn't name its folder {folder:?}: {first:?}, {again:?}"
    );
    // A clock that ran ahead as it was last said, set back since,
    // reads before then: waiting for it to pass that date by a day
    // would leave the line unsaid as long.
    step_at(&mut guard, NIGHT - 60.0).unwrap();
    step_at(&mut guard, NIGHT - 55.0).unwrap();
    assert_eq!(
        still(&heard).len(),
        2,
        "a file that stays wasn't said the once at a clock set back before it was \
         last said"
    );
}

// Of two asks made in a step, one's file may go as the other's stays.
#[test]
fn of_two_clears_made_the_one_whose_asks_file_stays_is_tried_alone_until_it_goes() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    let heard = hearing(&mut guard);
    clear_asked(&home, NIGHT);
    let state = home.root.join("state");
    let (stays, _) = disk_guard::clears::asked(&state).unwrap().remove(0);
    let other = home.root.join("scratch/nor-here");
    std::fs::create_dir_all(&other).unwrap();
    disk_guard::clears::ask(&state, &other, NIGHT + 1.0).unwrap();
    let held = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let (holds, refused) = (std::sync::Arc::clone(&held), stays.clone());
    guard.clear_let_go_by(std::sync::Arc::new(move |file| {
        if file == refused && holds.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(std::io::Error::other("held by the case"));
        }
        disk_guard::clears::done(file)
    }));
    let asked = || -> Vec<_> {
        let asks = disk_guard::clears::asked(&state).unwrap();
        asks.into_iter().map(|(file, _)| file).collect()
    };
    step_at(&mut guard, NIGHT + 5.0).unwrap();
    step_at(&mut guard, NIGHT + 10.0).unwrap();
    assert_eq!(
        (
            asked(),
            walks(&home, "clear").len(),
            saying(&heard, STAYS).len()
        ),
        (vec![stays.clone()], 1, 1),
        "of two clears made, the ask whose file went stands, or the one whose file \
         stays was made or said again"
    );
    held.store(false, std::sync::atomic::Ordering::SeqCst);
    step_at(&mut guard, NIGHT + 15.0).unwrap();
    assert_eq!(
        (
            asked(),
            walks(&home, "clear").len(),
            saying(&heard, GONE).len()
        ),
        (Vec::new(), 1, 1),
        "a file that stayed wasn't let go at the first step it could be, said gone the \
         once, with no clear made for it"
    );
}

// A folder is marked as clearing while its ask's file stands, by each
// status and by each heartbeat between. Marked so for a clear made
// whose file stayed, a holder said it was being cleared for as long
// as the file stood.
#[test]
fn a_clear_made_whose_asks_file_stays_marks_its_holder_clearing_no_longer() {
    let home = Home::new();
    let [night, _] = halves();
    let mut guard = sized_by_night(&home, night);
    let day = NIGHT + HALF;
    let sized = guard.status(day).holders;
    let holder = &sized
        .first()
        .expect("the night's measure sized no holder")
        .path;
    let clearing = |guard: &Guard, now: f64| {
        let told = guard.status(now).holders;
        told.iter()
            .find(|told| told.path == *holder)
            .map(|told| told.clearing)
    };
    // Made as the guard's own is, at its start: before any ask stays.
    let mut beat = guard.beating();
    disk_guard::clears::ask(&home.root.join("state"), holder, day).unwrap();
    assert_eq!(
        clearing(&guard, day),
        Some(true),
        "a holder a clear is asked of isn't marked as clearing before the clear is made"
    );
    staying_at(&home, &mut guard, day);
    assert_eq!(
        clearing(&guard, day + 5.0),
        Some(false),
        "a holder whose clear is made says it clears for as long as its ask's file stands"
    );
    // The heartbeat marks what the last status said with the asks as
    // they are now.
    beat();
    let beaten = home.status()["holders"]
        .as_array()
        .and_then(|holders| {
            let path = holder.to_str()?;
            holders.iter().find(|told| told["path"] == path).cloned()
        })
        .expect("the heartbeat's status lost the holder");
    assert_eq!(
        beaten["clearing"], false,
        "a heartbeat marked a holder whose clear is made as clearing: {beaten}"
    );
}

// On disks that owe nothing an ask whose file stays owes the hours
// their one measure, as any clear there does, and no more for the
// steps the file stands through.
#[test]
fn a_clears_ask_whose_file_stays_on_healthy_disks_owes_its_hours_one_measure() {
    let home = Home::new();
    home.cold_scratch("build");
    let [_, day] = halves();
    let mut guard = healthy(&home, day);
    clear_asked(&home, NIGHT);
    staying_at(&home, &mut guard, NIGHT);
    staying_at(&home, &mut guard, NIGHT + 5.0);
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
    staying_at(&home, &mut guard, NIGHT + 10.0);
    staying_at(&home, &mut guard, NIGHT + 15.0);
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
            Some(NIGHT + 5.0),
            Some(true),
            Some(1),
            Some(NIGHT + 10.0),
            None
        ),
        "an ask whose file stayed on healthy disks asks for a measure by day, or owes \
         its hours none from the step after the first guard took it, or keeps no folder \
         as cleared by the guard that last took it first"
    );
    // The file stands through the hours' measure, its end and the
    // steps after: the measure reads what the clear changed and ends
    // the mark, and nothing is made or owed again for the file.
    let made = walks(&home, "clear").len();
    guard.clear_let_go_by(std::sync::Arc::new(|_| {
        Err(std::io::Error::other("held by the case"))
    }));
    assert_eq!(
        measured_in_its_hours(&home, &mut guard),
        (Some(NIGHT + HALF), 1, None),
        "what a clear whose file stayed changed wasn't measured once as its hours came, \
         or something is owed still"
    );
    let state = home.root.join("state");
    assert_eq!(
        (
            walks(&home, "clear").len(),
            disk_guard::clears::asked(&state).unwrap().len()
        ),
        (made, 1),
        "a clear whose ask's file stood through its measure was made again, or the \
         file the case holds went"
    );
}

// The fault named for a file that stays is a state folder gone
// read-only, where the memory's save and the journal's lines are
// refused with it: the step still goes on to its passes and its
// status, which lies outside the folder.
#[test]
fn a_clear_made_in_a_state_folder_gone_read_only_goes_on_to_its_passes_and_status() {
    let home = Home::new();
    let [_, day] = halves();
    let mut guard = keeping(&home, day);
    let heard = hearing(&mut guard);
    clear_asked(&home, NIGHT);
    let cold = home.root.join("scratch/build");
    assert!(cold.exists(), "nothing for a pass to take");
    // What the guard wrote as it started, so the one read after is
    // the step's.
    let status = home.root.join("status.json");
    if status.exists() {
        std::fs::remove_file(&status).unwrap();
    }
    let memory = home.root.join("state/memory.json");
    let kept = std::fs::read(&memory).ok();
    let stepped = read_only_at(&home, &mut guard, NIGHT);
    assert!(
        stepped.is_ok(),
        "a step in a state folder gone read-only failed: {stepped:?}"
    );
    assert_eq!(
        std::fs::read(&memory).ok(),
        kept,
        "the memory took a save in a state folder gone read-only: the case staged no \
         fault"
    );
    assert_eq!(
        (cold.exists(), status.exists(), saying(&heard, STAYS).len()),
        (false, true, 1),
        "a step in a state folder gone read-only ended before its passes or its \
         status, or didn't say the once that its ask's file stays"
    );
    // A status is written before the clear's survey and before the
    // passes too: only the step's last says no pass is at work.
    assert_eq!(
        home.status()["passing"],
        serde_json::Value::Null,
        "a step in a state folder gone read-only never wrote its last status"
    );
}

// A heartbeat may land as a step tries the files that stayed. The
// set of them is replaced whole once each is tried: emptied for the
// walk, a beat inside it read the file as an ask unmade and marked
// its holder as clearing until the next.
#[test]
fn a_heartbeat_as_a_file_that_stayed_is_tried_marks_its_holder_clearing_no_longer() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    let home = Home::new();
    let [night, _] = halves();
    let mut guard = sized_by_night(&home, night);
    let day = NIGHT + HALF;
    let sized = guard.status(day).holders;
    let holder = sized
        .first()
        .expect("the night's measure sized no holder")
        .path
        .clone();
    disk_guard::clears::ask(&home.root.join("state"), &holder, day).unwrap();
    let (beat, status) = (Mutex::new(guard.beating()), home.root.join("status.json"));
    let (tried, marked) = (AtomicUsize::new(0), Arc::new(Mutex::new(Vec::new())));
    let (marks, of) = (Arc::clone(&marked), holder.clone());
    guard.clear_let_go_by(Arc::new(move |_| {
        // The first try is the clear's own, before the file is kept
        // as one that stayed.
        if tried.fetch_add(1, Ordering::SeqCst) > 0 {
            (beat.lock().unwrap())();
            let told = std::fs::read_to_string(&status).unwrap();
            let told: serde_json::Value = serde_json::from_str(&told).unwrap();
            let holders = told["holders"].as_array().cloned().unwrap_or_default();
            let path = of.to_str();
            let mark = holders.iter().find(|told| told["path"].as_str() == path);
            marks
                .lock()
                .unwrap()
                .push(mark.map(|told| told["clearing"].clone()));
        }
        Err(std::io::Error::other("held by the case"))
    }));
    step_at(&mut guard, day).unwrap();
    step_at(&mut guard, day + 5.0).unwrap();
    assert_eq!(
        *marked.lock().unwrap(),
        [Some(serde_json::Value::Bool(false))],
        "a heartbeat as the step after tried a file that stayed marked its holder as \
         clearing, or the file wasn't tried the once there"
    );
}

/// What the status file says of the holder at `path` once `beat`, a
/// guard's heartbeat, has written it.
fn beaten_says(home: &Home, mut beat: Box<dyn FnMut() + Send>, path: &std::path::Path) -> String {
    beat();
    let status = home.status();
    let holders = status["holders"].as_array();
    let told = holders.and_then(|holders| {
        let path = path.to_str()?;
        holders.iter().find(|told| told["path"] == path)
    });
    let says = told.and_then(|told| told["says"].as_str());
    says.expect("the heartbeat's status lost the holder")
        .to_owned()
}

// A machine asleep through its hours each night never reads what a
// clear by hand changed on healthy disks. Its holder said «it's
// sized again at the next measure» for as long as the disks stayed
// so, and nothing in the log said why its size stood.
#[test]
fn a_clear_alone_never_read_in_its_hours_says_so_on_its_holder_and_once_in_the_log() {
    let home = Home::new();
    let [night, _] = halves();
    let mut guard = sized_by_night(&home, night);
    let day = NIGHT + HALF;
    let sized = guard.status(day).holders;
    let path = &sized
        .first()
        .expect("the night's measure sized no holder")
        .path;
    disk_guard::clears::ask(&home.root.join("state"), path, day).unwrap();
    // Its ask ends at the second step, the measure owed its hours.
    stepped(&mut guard, day);
    let says = |guard: &Guard, at: f64| {
        let told = guard.status(at).holders;
        let marked = told.into_iter().find(|told| &told.path == path);
        marked.expect("a holder a clear was asked of is gone").says
    };
    let soon = says(&guard, day + 2.0 * DAY);
    assert!(
        soon.ends_with("it's sized again at the next measure."),
        "a clear owed its hours under two days doesn't say its measure comes: {soon}"
    );
    let late = says(&guard, day + 2.0 * DAY + 5.0);
    let waits = format!(
        "for a clear alone it waits for the measure's hours, {night}, and none began in \
         them, the guard not up in them or a writers' hold lasting through them."
    );
    assert!(
        late.contains("and it isn't sized since") && late.ends_with(&waits),
        "a clear owed its hours two days says its measure comes still: {late}"
    );
    // The heartbeat marks what the last step wrote anew, with no word
    // of what is owed: the file says the same after it.
    let beat = guard.beating();
    step_at(&mut guard, day + 2.0 * DAY + 5.0).unwrap();
    let beaten = beaten_says(&home, beat, path);
    assert!(
        beaten.ends_with(&waits),
        "a heartbeat says the measure of a clear owed its hours two days comes: {beaten}"
    );
    // The command line marks the file anew as well, each holder read
    // back from it: a wait the file doesn't carry both ways is said
    // over as a measure that comes. The keep is on the late holder
    // itself, so its words show the command wrote the file: one that
    // left it alone reads as the heartbeat wrote it.
    let mut machine = Machine::new();
    machine.env.state = home.root.join("state");
    machine.env.status = home.root.join("status.json");
    for (act, kept) in [("add the only", true), ("remove", false)] {
        let (code, _, err) = machine.run(&format!("keeps {} {act}", path.display()));
        assert_eq!(code, 0, "keeps {act}: {err}");
        let marked = beaten_says(&home, Box::new(|| ()), path);
        assert!(
            marked.ends_with(&waits) && marked.contains("you keep it: the only.") == kept,
            "after `keeps {act}` the status says the measure of a clear owed its hours \
             two days comes, or nothing of the keep: {marked}"
        );
    }
    // Awake by day alone, a week on, and started again the day after.
    let heard = hearing(&mut guard);
    let week = day + 7.0 * DAY + 5.0;
    step_at(&mut guard, week - 5.0).unwrap();
    heard_only(&heard, &[]);
    step_at(&mut guard, week).unwrap();
    step_at(&mut guard, week + 5.0).unwrap();
    drop(guard);
    let mut again = healthy(&home, night);
    let heard_again = hearing(&mut again);
    step_at(&mut again, week + DAY).unwrap();
    step_at(&mut again, week + DAY + 5.0).unwrap();
    let one = format!(
        "changed in {} hasn't been measured in the week since",
        disk_guard::quoted(path)
    );
    heard_only(&heard, &[&one]);
    heard_only(&heard_again, &[]);
    assert_eq!(
        (
            began(&home),
            home.memory()["holders_owed"]["aged"].as_bool()
        ),
        (Some(NIGHT), Some(true)),
        "a clear alone a week old began a measure by day, or isn't kept as said"
    );
}
