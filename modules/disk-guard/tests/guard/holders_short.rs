//! A place a fault leaves with no size: an interrupted call ends no
//! measure, the place is left out of the sizes and the ledger and said
//! so, and the measure's `walk` line counts it.

use super::holders::{home, taken};
use super::holders_rest::{COSTS, Disk, HOUR, THEN, grow, stamp};
use disk_guard::anchor::{Counted, Dir, NoSize};
use disk_guard::holders::{self, Asking, Clears, Measured, Place, RESTS, Sized, Unkept, places};
use disk_guard::ledger;
use std::cell::Cell;
use std::fs;
use std::path::Path;

/// A measure of `places` at `now` whose first walk fails with the
/// error number `answered`, where it names one, and how many walks it
/// made.
fn measured(
    places: Vec<Place>,
    kept: &mut Sized,
    now: f64,
    answered: Option<i32>,
) -> (Measured, u32) {
    let walked = Cell::new(0);
    let size = |dir: &Dir, counted: &mut Counted, stop: &dyn Fn() -> bool| {
        walked.set(walked.get() + 1);
        if let Some(answered) = answered.filter(|_| walked.get() == 1) {
            return Err(NoSize::Failed(std::io::Error::from_raw_os_error(answered)));
        }
        holders::size(dir, counted, stop)
    };
    let asking = Asking {
        now,
        stamp: &|_, _| Err(Unkept::Unstamped),
        stop: &|| false,
        size: &size,
        read: &|| None,
        cleared: &Clears::new(),
        rest: Some(RESTS),
    };
    let measured = holders::measure(places, kept, &asking)
        .expect("an interrupted call cut the measure short, as a hold beginning does");
    (measured, walked.get())
}

// The kernel answers a call it interrupted with the kind a stop once
// ended as, and a measure that took it for a hold beginning began again
// 3,153 times on a Mac and finished none. Only a stop cuts a measure
// short now: a place whose own folder answers interrupted is given no
// size, said so with what its call answered, and the rest are sized.
#[test]
fn a_place_whose_listing_is_interrupted_is_given_no_size_and_ends_no_measure() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let first = places(&config)[0].path.clone();
    let mut kept = Sized::default();
    let (measured, walked) = measured(places(&config), &mut kept, THEN, Some(libc::EINTR));
    assert!(
        walked > 1 && usize::try_from(walked).ok() == Some(measured.sized.len() + 1),
        "the places after the one interrupted weren't each walked: {measured:?}"
    );
    assert!(
        measured.sized.iter().all(|(place, _)| place.path != first),
        "a place that wouldn't list was given a size: {measured:?}"
    );
    assert_eq!(
        kept.walks[&first].unkept,
        Some(Unkept::Failed),
        "its walk isn't kept as one that failed"
    );
    let [(place, why)] = measured.short.as_slice() else {
        panic!("one place wasn't sized whole, not {:?}", measured.short);
    };
    assert_eq!(place, &first, "another place is said as not sized");
    assert!(
        why.starts_with("its own folder wouldn't list: ") && why.contains("os error 4"),
        "why it wasn't sized doesn't say what its call answered: {why}"
    );
    assert!(
        measured.sized.iter().any(|(_, bytes)| *bytes > 0),
        "nothing after the place interrupted was sized: {measured:?}"
    );
}

// A place gone between its open and its listing holds nothing, as one
// gone before its open does: that is no fault, and it is said at nought.
#[test]
fn a_place_gone_as_it_is_listed_holds_nothing_and_is_no_fault() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let first = places(&config)[0].path.clone();
    let mut kept = Sized::default();
    let (measured, _) = measured(places(&config), &mut kept, THEN, Some(libc::ENOENT));
    let sized = measured.sized.iter().find(|(place, _)| place.path == first);
    assert!(
        matches!(sized, Some((_, 0))) && measured.short.is_empty(),
        "a place gone as it was listed isn't said to hold nothing: {measured:?}"
    );
}

// A nought kept for a place a fault left with no size would be a size:
// the measure that next lists it would say all it holds grew since, and
// the guard's summary would lead with it.
#[test]
fn a_place_a_fault_left_with_no_size_isnt_said_to_have_grown_once_it_is_sized() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let state = root.join("state");
    fs::create_dir_all(&state).unwrap();
    let first = places(&config)[0].path.clone();
    let mut kept = Sized::default();
    let (short, _) = measured(places(&config), &mut kept, THEN, Some(libc::EINTR));
    short.record(&state, THEN).unwrap();
    let entries = ledger::load(&state);
    assert!(
        entries.len() == 1
            && !entries[0].sizes.contains_key(&first)
            && !entries[0].short.contains_key(&first),
        "the ledger kept a size for a place that had none: {entries:?}"
    );
    let (_, said, _) = ledger::last(&state, places(&config)).expect("the ledger kept the measure");
    assert!(
        said.iter().all(|(place, _)| place.path != first),
        "a guard started again says a size for a place that had none: {said:?}"
    );
    // Another place grows meanwhile, so growth is told at all here.
    grow(&root, "src/app/more", 64);
    let later = THEN + 2.0 * HOUR;
    let (whole, _) = measured(places(&config), &mut kept, later, None);
    let sized = whole.sized.iter().find(|(place, _)| place.path == first);
    assert!(
        matches!(sized, Some((_, bytes)) if *bytes > 0) && whole.short.is_empty(),
        "the place wasn't sized once its folder listed: {whole:?}"
    );
    let grown = whole.record(&state, later).unwrap();
    assert!(
        grown.keys().any(|grew| grew.ends_with("src/app")),
        "the place written to since isn't said to have grown: {grown:?}"
    );
    assert_eq!(
        grown.get(&first),
        None,
        "a place not sized at the measure before is said to have grown by all it holds"
    );
}

// A place that won't open for a fault is still there, for all the
// fault says: it is given no size and said so, and what was kept of it
// stands for the measure that next opens it, which would otherwise
// walk whole a place it had rested or spared.
#[test]
fn a_place_that_wont_open_is_given_no_size_and_keeps_what_was_kept_of_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let all = places(&home(&root));
    let first = all[0].path.clone();
    let mut kept = Sized::default();
    measured(all.clone(), &mut kept, THEN, None);
    let walk = kept.walks[&first].clone();
    // A file where the folder was: its open answers that it is no
    // folder, which is neither gone nor refused.
    fs::rename(&first, root.join("aside")).unwrap();
    fs::write(&first, b"").unwrap();
    let (short, _) = measured(all.clone(), &mut kept, THEN + HOUR, None);
    assert!(
        short.sized.iter().all(|(place, _)| place.path != first),
        "a place that wouldn't open was given a size: {short:?}"
    );
    let [(place, why)] = short.short.as_slice() else {
        panic!("one place wasn't sized whole, not {:?}", short.short);
    };
    assert!(
        *place == first && why.starts_with("it wouldn't open: "),
        "the place that wouldn't open isn't said so: {place:?}: {why}"
    );
    assert_eq!(
        kept.walks.get(&first),
        Some(&walk),
        "what its last walk cost was let go with a place still there"
    );
}

/// Puts a file where the folder `place` was, so its open answers that
/// it is no folder, which is neither gone nor refused; and puts the
/// folder back, the same folder it was.
fn swap(place: &Path, aside: &Path, back: bool) {
    if back {
        fs::remove_file(place).unwrap();
        fs::rename(aside, place).unwrap();
    } else {
        fs::rename(place, aside).unwrap();
        fs::write(place, b"").unwrap();
    }
}

// What is carried for a place that won't open is what was kept, and
// the measure that next opens it judges it as it would have: spared
// where its subvolume is as it was when it was sized, walked where it
// changed meanwhile, the kept size said by neither that measure nor
// the one the fault was in.
#[test]
fn a_place_that_opens_again_is_spared_by_the_stamp_kept_and_walked_once_that_moved() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let all = places(&home(&root));
    let (app, aside) = (root.join("src/app"), root.join("aside"));
    let mut disk = Disk::new(&COSTS);
    let was = [("app", stamp(259, 40))];
    disk.stamps = &was;
    let mut kept = Sized::default();
    let first = disk.measure_of(all.clone(), &mut kept, THEN);
    let keep = kept.places.get(&app).copied();
    assert!(keep.is_some(), "a stamp told keeps the place's size");
    swap(&app, &aside, false);
    let short = disk.measure_of(all.clone(), &mut kept, THEN + HOUR);
    assert!(
        short.sized.iter().all(|(place, _)| place.path != app) && short.short.len() == 1,
        "a place that wouldn't open was given the size kept of it: {short:?}"
    );
    // Counted apart from the places gone, so the guard's log doesn't
    // say it twice: as not there to walk, and as not sized whole.
    assert_eq!(
        (first.unopened, short.unopened),
        (0, 1),
        "a place that wouldn't open for a fault isn't counted, or one that opened is"
    );
    // Gone, it holds nothing and is no fault: measured apart, so what
    // is kept of the place stands for the measures below.
    fs::remove_file(&app).unwrap();
    let gone = disk.measure_of(all.clone(), &mut Sized::default(), THEN + HOUR);
    assert_eq!(
        (gone.unopened, gone.short.len(), taken(&gone.sized, "app")),
        (0, 0, 0),
        "a place gone is counted as one a fault kept shut: {gone:?}"
    );
    fs::write(&app, b"").unwrap();
    assert_eq!(
        kept.places.get(&app).copied(),
        keep,
        "the stamp and size kept of a place still there were let go"
    );
    swap(&app, &aside, true);
    let again = disk.measure_of(all.clone(), &mut kept, THEN + 2.0 * HOUR);
    assert_eq!(
        (again.spared, taken(&again.sized, "app")),
        (1, taken(&first.sized, "app")),
        "a place as it was when sized wasn't spared at the size kept"
    );
    // It changes while it won't open: what was kept is of a subvolume
    // that moved on, and no measure says it.
    swap(&app, &aside, false);
    let unopened = disk.measure_of(all.clone(), &mut kept, THEN + 3.0 * HOUR);
    assert!(
        unopened.sized.iter().all(|(place, _)| place.path != app)
            && unopened.short.iter().any(|(place, _)| *place == app)
            && kept.places.get(&app).copied() == keep,
        "a place spared before it wouldn't open was given a size, or what was kept let go: \
         {unopened:?}"
    );
    swap(&app, &aside, true);
    grow(&root, "src/app/more", 64);
    let now = [("app", stamp(259, 41))];
    disk.stamps = &now;
    let changed = disk.measure_of(all.clone(), &mut kept, THEN + 4.0 * HOUR);
    assert!(
        changed.spared == 0 && taken(&changed.sized, "app") > taken(&first.sized, "app"),
        "a place that changed while it wouldn't open was said at the size kept: {changed:?}"
    );
}

// A place whose last walk was costly rests on it for a day. A fault at
// its open ends no rest: the walk kept is carried, and the measure that
// next opens the same folder within the day takes that walk's size.
#[test]
fn a_costly_place_that_opens_again_within_the_day_rests_on_the_walk_kept() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let all = places(&home(&root));
    let (tree, aside) = (root.join("trees/fix-1"), root.join("aside"));
    let disk = Disk::new(&COSTS);
    let mut kept = Sized::default();
    let first = disk.measure_of(all.clone(), &mut kept, THEN);
    swap(&tree, &aside, false);
    let short = disk.measure_of(all.clone(), &mut kept, THEN + HOUR);
    assert!(
        short.rested.is_empty() && short.sized.iter().all(|(place, _)| place.path != tree),
        "a place that wouldn't open rested, or was given a size: {short:?}"
    );
    swap(&tree, &aside, true);
    let again = disk.measure_of(all.clone(), &mut kept, THEN + 2.0 * HOUR);
    assert_eq!(
        (again.rested.get(&tree), taken(&again.sized, "fix-1")),
        (Some(&THEN), taken(&first.sized, "fix-1")),
        "a costly place that opened again was walked, its rest lost to the fault"
    );
}

/// What a guard on a machine journals of such a measure: its steps
/// run where a guard does.
#[cfg(target_os = "linux")]
mod on_a_machine {
    use crate::counting_by_night::until;
    use crate::daemon::{Home, walks, wall};
    use std::fs;
    use std::path::Path;

    /// The `walk` line of the one measure the guard of `home` makes, its
    /// trash source naming what `trash` made there.
    fn measure_line(trash: impl Fn(&Path)) -> serde_json::Value {
        let home = Home::new();
        home.cold_scratch("build");
        trash(&home.root.join("Trash"));
        let mut guard = home.guard(home.config("100%", "100%"));
        until(&mut guard, wall(), &|| !walks(&home, "holders").is_empty());
        let walked = walks(&home, "holders");
        assert_eq!(
            walked.len(),
            1,
            "the measure wasn't journaled once: {walked:?}"
        );
        walked[0].clone()
    }

    // The guard's log says a place a fault left with no size, and what is
    // read from a machine is its journal: the measure's line counts them.
    // A place gone is no fault, and most that won't open are gone.
    #[test]
    fn a_measures_walk_line_counts_the_places_a_fault_left_short_and_none_that_are_gone() {
        // A file where a source names a folder: its open answers that it
        // is no folder, which is neither gone nor refused.
        let line = measure_line(|trash| fs::write(trash, b"").unwrap());
        assert_eq!(
            (line["short"].as_u64(), line["cut_short"].as_bool()),
            (Some(1), None),
            "a place that wouldn't open isn't counted on the measure's line: {line}"
        );
        let line = measure_line(|_| ());
        assert!(
            line.get("short").is_none() && line["spared"].as_u64() == Some(0),
            "a place that is gone is counted as a fault: {line}"
        );
        let line = measure_line(|trash| fs::create_dir_all(trash).unwrap());
        assert!(
            line.get("short").is_none(),
            "a measure that sized each place whole says one was short: {line}"
        );
    }
}
