//! Each day's most use of each disk, kept beside its least: which
//! readings a day keeps as its most, which days are begun with one,
//! that a day let go takes its most with it, when a keeper writes a
//! rise, and that a most in another shape is written back as read.

use super::least::{DAY, DECEMBER_9, GIB, HOME, ONE, OTHER, days, keeping, least, seen, written};
use disk_guard::least::{
    Due, FAR, FILE, KEPT, Keeper, Least, SAVE_EVERY, STEP, UNREAD, load, note,
};
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// What `HOME` had in use the day before 9 December, in each case
/// that keeps a most: a day is begun with one only where the place
/// has a day kept before it.
const BEFORE: (&str, u64) = ("2026-12-08", 700 * GIB);

/// `HOME` with the day before kept and nothing since.
fn begun() -> Least {
    least(&[(HOME, ONE, &[BEFORE])])
}

/// A keeper of `state`, whose file holds `HOME`'s day before.
fn keeping_on(state: &Path) -> (Keeper, Arc<Mutex<Vec<String>>>) {
    fs::write(state.join(FILE), serde_json::to_string(&begun()).unwrap()).unwrap();
    keeping(state, true)
}

/// `HOME`'s days as `begun` and `today` after, with `most` the most
/// of 9 December.
fn with_most(today: u64, most: u64) -> Least {
    let mut all = least(&[(HOME, ONE, &[BEFORE, ("2026-12-09", today)])]);
    all.places.get_mut(HOME).unwrap().most = days(&[("2026-12-09", most)]);
    all
}

/// Something in the way of the file a keeper writes in `state`, so a
/// write fails: nothing renames a file over a folder that holds one.
fn blocked(state: &Path) {
    fs::remove_file(state.join(FILE)).unwrap();
    fs::create_dir(state.join(FILE)).unwrap();
    fs::write(state.join(FILE).join("in the way"), "").unwrap();
}

#[test]
fn a_day_keeps_a_places_first_reading_as_its_most_and_then_only_one_a_step_over_it() {
    let mut kept = begun();
    let noon = DECEMBER_9 + DAY / 2.0;
    assert_eq!(
        note(&mut kept, noon, HOME, ONE, 700 * GIB),
        Some(Due::Now),
        "a day's first"
    );
    assert_eq!(
        note(&mut kept, noon + 30.0, HOME, ONE, 700 * GIB + STEP - 1),
        None,
        "a rise under a step isn't written"
    );
    assert_eq!(
        note(&mut kept, noon + 60.0, HOME, ONE, 700 * GIB + STEP),
        Some(Due::Soon),
        "a whole step over the most is the new most, and waits to be written"
    );
    assert_eq!(
        note(&mut kept, noon + 90.0, HOME, ONE, 700 * GIB),
        None,
        "back at the day's least changes nothing"
    );
    assert_eq!(
        note(&mut kept, noon + 120.0, HOME, ONE, 600 * GIB),
        Some(Due::Now),
        "a fall is the day's least"
    );
    let place = &kept.places[HOME];
    assert_eq!(
        place.days,
        days(&[BEFORE, ("2026-12-09", 600 * GIB)]),
        "{place:?}"
    );
    assert_eq!(
        place.most,
        days(&[("2026-12-09", 700 * GIB + STEP)]),
        "and leaves its most where it rose to: {place:?}"
    );
}

#[test]
fn a_day_let_go_takes_its_most_with_it() {
    let mut kept = begun();
    for day in 0..31_u32 {
        let at = DECEMBER_9 + f64::from(day) * DAY;
        assert!(note(&mut kept, at, HOME, ONE, GIB).is_some(), "day {day}");
        assert!(
            note(&mut kept, at + 60.0, HOME, ONE, GIB + STEP).is_some(),
            "day {day}, a step over"
        );
    }
    let place = &kept.places[HOME];
    assert_eq!(place.most.len(), KEPT, "thirty days' most: {place:?}");
    assert!(
        place.most.keys().eq(place.days.keys()),
        "a most for each day kept and for no other: {place:?}"
    );
    assert!(
        place.most.values().all(|most| *most == GIB + STEP),
        "each day's own: {place:?}"
    );
}

#[test]
fn a_keeper_writes_a_rise_of_a_step_ten_minutes_from_its_last_write_and_not_before() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, _) = keeping_on(&state);
    keeper.beat(DECEMBER_9, [seen(HOME, ONE, 700 * GIB)]);
    let first = written(&state);
    keeper.beat(DECEMBER_9 + 30.0, [seen(HOME, ONE, 700 * GIB + STEP - 1)]);
    let risen = [seen(HOME, ONE, 700 * GIB + STEP)];
    keeper.beat(DECEMBER_9 + 60.0, risen.clone());
    keeper.beat(DECEMBER_9 + SAVE_EVERY - 1.0, risen.clone());
    assert_eq!(
        written(&state),
        first,
        "a rise alone waits: the file stands"
    );
    keeper.beat(DECEMBER_9 + SAVE_EVERY, risen.clone());
    let later = written(&state);
    assert_ne!(
        later, first,
        "ten minutes from the last write, it is written"
    );
    let all = with_most(700 * GIB, 700 * GIB + STEP);
    assert_eq!(load(&state), all, "the day's least beside its most");
    keeper.beat(DECEMBER_9 + 2.0 * SAVE_EVERY, risen.clone());
    assert_eq!(written(&state), later, "and once written, not again");
    // The next guard goes on from the most the file holds, and has no
    // write of its own to wait from.
    let (mut keeper, _) = keeping(&state, true);
    keeper.beat(DECEMBER_9 + 3.0 * SAVE_EVERY, risen);
    assert_eq!(written(&state), later, "the same most again isn't written");
    let higher = [seen(HOME, ONE, 700 * GIB + 2 * STEP)];
    keeper.beat(DECEMBER_9 + 3.0 * SAVE_EVERY + 30.0, higher);
    assert_ne!(
        written(&state),
        later,
        "a guard that has written nothing yet writes its first rise as it reads it"
    );
}

#[test]
fn a_rise_that_waits_is_written_with_a_fall_and_by_a_clock_set_back() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, _) = keeping_on(&state);
    let noon = DECEMBER_9 + DAY / 2.0;
    keeper.beat(noon, [seen(HOME, ONE, 700 * GIB)]);
    let first = written(&state);
    keeper.beat(noon + 30.0, [seen(HOME, ONE, 700 * GIB + STEP)]);
    assert_eq!(written(&state), first, "the rise waits");
    keeper.beat(noon + 60.0, [seen(HOME, ONE, 600 * GIB)]);
    let fallen = written(&state);
    assert_ne!(fallen, first, "a fall is written at the beat that reads it");
    let all = with_most(600 * GIB, 700 * GIB + STEP);
    assert_eq!(load(&state), all, "and the rise that waited with it");
    // A clock set back an hour: the rise doesn't wait out the hour and
    // the ten minutes after it.
    keeper.beat(noon - 3600.0, [seen(HOME, ONE, 700 * GIB + 2 * STEP)]);
    assert_ne!(written(&state), fallen, "written under a clock set back");
    let high = &load(&state).places[HOME].most["2026-12-09"];
    assert_eq!(*high, 700 * GIB + 2 * STEP, "the day's most as it rose");
}

#[test]
fn a_rise_whose_write_fails_is_tried_again_ten_minutes_on_and_not_at_each_beat() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, said) = keeping_on(&state);
    keeper.beat(DECEMBER_9, [seen(HOME, ONE, 700 * GIB)]);
    blocked(&state);
    let risen = [seen(HOME, ONE, 700 * GIB + STEP)];
    keeper.beat(DECEMBER_9 + SAVE_EVERY, risen.clone());
    assert!(state.join(FILE).is_dir(), "the write failed");
    assert_eq!(said.lock().unwrap().len(), 1, "and was said: {said:?}");
    // With nothing in the way any more, a write tried would land.
    fs::remove_dir_all(state.join(FILE)).unwrap();
    keeper.beat(DECEMBER_9 + SAVE_EVERY + 30.0, risen.clone());
    keeper.beat(DECEMBER_9 + 2.0 * SAVE_EVERY - 1.0, risen.clone());
    assert!(
        !state.join(FILE).exists(),
        "a disk too full to take a rise isn't asked again at each beat"
    );
    keeper.beat(DECEMBER_9 + 2.0 * SAVE_EVERY, risen.clone());
    let high = &load(&state).places[HOME].most["2026-12-09"];
    assert_eq!(*high, 700 * GIB + STEP, "tried again ten minutes on");
    // A guard started since tells how far a rise stands from the most
    // it read of the file, so a rise short of far whose write failed
    // waits under it as under the guard that wrote that most.
    let (mut keeper, said) = keeping(&state, true);
    let later = DECEMBER_9 + 3.0 * SAVE_EVERY;
    keeper.beat(later, risen);
    blocked(&state);
    keeper.beat(later + 30.0, [seen(HOME, ONE, 700 * GIB + 2 * STEP)]);
    assert_eq!(said.lock().unwrap().len(), 1, "its first failed: {said:?}");
    fs::remove_dir_all(state.join(FILE)).unwrap();
    keeper.beat(later + 60.0, [seen(HOME, ONE, 700 * GIB + 3 * STEP)]);
    assert!(
        !state.join(FILE).exists(),
        "a rise short of far over the most read of the file was tried at the next beat"
    );
}

#[test]
fn a_day_whose_least_stands_with_no_most_gains_none_and_the_next_day_has_one() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let two = [("2026-12-08", 5 * GIB), ("2026-12-09", 7 * GIB)];
    let earlier = least(&[(HOME, ONE, &two)]);
    let raw = serde_json::to_string(&earlier).unwrap();
    let as_written: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(
        as_written["places"][HOME].get("most"),
        None,
        "a place with no most kept is written as an earlier guard wrote it: {raw}"
    );
    fs::write(state.join(FILE), &raw).unwrap();
    assert_eq!(load(&state), earlier, "and reads as it did");
    // The day's most before this guard read it may have been over
    // anything read since: one kept from here would read as the whole
    // day's.
    let (mut keeper, _) = keeping(&state, true);
    keeper.beat(DECEMBER_9 + 60.0, [seen(HOME, ONE, 9 * GIB)]);
    assert_eq!(load(&state), earlier, "a rise over the least keeps no most");
    keeper.beat(DECEMBER_9 + 90.0, [seen(HOME, ONE, 6 * GIB)]);
    let fallen = load(&state);
    let place = &fallen.places[HOME];
    assert_eq!(place.days["2026-12-09"], 6 * GIB, "the fall: {place:?}");
    assert_eq!(place.most, days(&[]), "nor does a fall under it: {place:?}");
    keeper.beat(DECEMBER_9 + DAY, [seen(HOME, ONE, 8 * GIB)]);
    let next = load(&state);
    assert_eq!(
        next.places[HOME].most,
        days(&[("2026-12-10", 8 * GIB)]),
        "the first day read whole has one, and the days before none"
    );
}

// A day begun where the days before it weren't read has beats behind
// it that nothing kept: a most of the beats since would read as the
// whole day's, as it would of a day an earlier guard began.
#[test]
fn a_day_begun_partway_has_no_most_and_the_day_after_it_has_one() {
    // A place's first day: watched from some moment of it.
    let mut kept = Least::default();
    let noon = DECEMBER_9 + DAY / 2.0;
    assert_eq!(
        note(&mut kept, noon, HOME, ONE, 5 * GIB),
        Some(Due::Now),
        "a place's first day is kept"
    );
    assert_eq!(
        note(&mut kept, noon + 30.0, HOME, ONE, 9 * GIB),
        None,
        "a rise on a day with no most is nothing to write"
    );
    assert_eq!(
        kept.places[HOME].most,
        days(&[]),
        "a place's first day gained a most of the beats since it was first watched"
    );
    note(&mut kept, noon + DAY, HOME, ONE, 6 * GIB);
    assert_eq!(
        kept.places[HOME].most,
        days(&[("2026-12-10", 6 * GIB)]),
        "the day after a place's first is begun with a most"
    );
    // Met on another disk, the place begins its day there partway.
    note(&mut kept, noon + DAY + 30.0, HOME, OTHER, 4 * GIB);
    note(&mut kept, noon + DAY + 60.0, HOME, OTHER, 8 * GIB);
    let place = &kept.places[HOME];
    assert_eq!(
        (&place.days, &place.most),
        (&days(&[("2026-12-10", 4 * GIB)]), &days(&[])),
        "a day begun again at a turn gained a most of the beats since"
    );
    // First watched under a clock a day ahead, which then reads right:
    // today is the place's first day all the same, begun partway.
    let mut kept = Least::default();
    note(&mut kept, noon + DAY, HOME, ONE, 5 * GIB);
    note(&mut kept, noon, HOME, ONE, 5 * GIB);
    note(&mut kept, noon + 30.0, HOME, ONE, 9 * GIB);
    assert_eq!(
        kept.places[HOME].most,
        days(&[]),
        "a day with none kept before it gained a most, for a day a clock left after it"
    );
    // A key that is no day is no day kept before today either.
    let mut kept = least(&[(HOME, ONE, &[("0", 1)])]);
    note(&mut kept, noon, HOME, ONE, 5 * GIB);
    note(&mut kept, noon + 30.0, HOME, ONE, 9 * GIB);
    assert_eq!(
        kept.places[HOME].most,
        days(&[]),
        "a place's first day gained a most for a key before it that is no day"
    );
}

// A pool's days set by are taken up at the turn back to it, the days
// before today among them: the day is still begun at that beat, by a
// place that was read on another disk until then.
#[cfg(target_os = "linux")]
#[test]
fn a_day_begun_at_the_beat_a_place_turns_to_its_disk_has_no_most() {
    const SECOND: u64 = 1 << 63 | 0xbeef;
    let mut kept = begun();
    note(&mut kept, DECEMBER_9 - 60.0, HOME, SECOND, GIB);
    assert_eq!(
        note(&mut kept, DECEMBER_9 + 60.0, HOME, ONE, 5 * GIB),
        Some(Due::Now),
        "a turn back is written at its beat"
    );
    note(&mut kept, DECEMBER_9 + 90.0, HOME, ONE, 9 * GIB);
    let place = &kept.places[HOME];
    assert_eq!(
        (&place.days, &place.most),
        (&days(&[BEFORE, ("2026-12-09", 5 * GIB)]), &days(&[])),
        "a day begun at a turn gained a most: {place:?}"
    );
    // A turn back to a day kept with a most goes on from it, and a
    // rise read at that beat is written with the turn, at once.
    note(&mut kept, DECEMBER_9 + DAY, HOME, ONE, 5 * GIB);
    note(&mut kept, DECEMBER_9 + DAY + 30.0, HOME, SECOND, GIB);
    assert_eq!(
        note(
            &mut kept,
            DECEMBER_9 + DAY + 60.0,
            HOME,
            ONE,
            5 * GIB + STEP
        ),
        Some(Due::Now),
        "a rise read at a turn waited, where the turn is written at its beat"
    );
    assert_eq!(
        kept.places[HOME].most,
        days(&[("2026-12-10", 5 * GIB + STEP)]),
        "the day's most taken up at the turn, as it rose"
    );
}

// What a guard that stops takes of a day's most with it is what rose
// since its last write, and a stop comes at any beat: a rise far over
// what the file holds doesn't wait.
#[test]
fn a_rise_far_over_what_the_file_holds_is_written_at_its_beat() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, _) = keeping_on(&state);
    keeper.beat(DECEMBER_9, [seen(HOME, ONE, 300 * GIB)]);
    let first = written(&state);
    keeper.beat(DECEMBER_9 + 30.0, [seen(HOME, ONE, 300 * GIB + FAR - STEP)]);
    assert_eq!(written(&state), first, "a rise short of far waits");
    // Far over what the file holds, and a step over what was read last.
    keeper.beat(DECEMBER_9 + 60.0, [seen(HOME, ONE, 300 * GIB + FAR)]);
    assert_eq!(
        load(&state),
        with_most(300 * GIB, 300 * GIB + FAR),
        "a rise far over the file's most waited to be written"
    );
    // The next guard tells far from what it wrote last, as from what
    // it read: its first rise is written as it reads it.
    let (mut keeper, _) = keeping(&state, true);
    keeper.beat(DECEMBER_9 + 90.0, [seen(HOME, ONE, 301 * GIB + FAR)]);
    let second = written(&state);
    keeper.beat(
        DECEMBER_9 + 120.0,
        [seen(HOME, ONE, 301 * GIB + 2 * FAR - STEP)],
    );
    assert_eq!(written(&state), second, "short of far over the last write");
    keeper.beat(DECEMBER_9 + 150.0, [seen(HOME, ONE, 301 * GIB + 2 * FAR)]);
    assert_eq!(
        load(&state),
        with_most(300 * GIB, 301 * GIB + 2 * FAR),
        "a rise far over the last write waited to be written"
    );
}

// A disk that fills until it has no room is one whose most stands far
// over its file, and whose writes fail: a far rise that didn't wait
// there would have the disk asked at every beat.
#[test]
fn a_rise_far_over_the_file_whose_write_fails_waits_as_any_rise_does() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, said) = keeping_on(&state);
    keeper.beat(DECEMBER_9, [seen(HOME, ONE, 300 * GIB)]);
    blocked(&state);
    let tried = DECEMBER_9 + 30.0;
    keeper.beat(tried, [seen(HOME, ONE, 300 * GIB + FAR)]);
    assert_eq!(
        said.lock().unwrap().len(),
        1,
        "a far rise is tried at its beat, and that it failed is said: {said:?}"
    );
    // With nothing in the way any more, a write tried would land.
    fs::remove_dir_all(state.join(FILE)).unwrap();
    keeper.beat(tried + 30.0, [seen(HOME, ONE, 300 * GIB + 2 * FAR)]);
    let higher = [seen(HOME, ONE, 300 * GIB + 3 * FAR)];
    keeper.beat(tried + SAVE_EVERY - 1.0, higher.clone());
    assert!(
        !state.join(FILE).exists(),
        "a disk too full to take a far rise was asked again before ten minutes were up"
    );
    keeper.beat(tried + SAVE_EVERY, higher);
    assert_eq!(
        load(&state),
        with_most(300 * GIB, 300 * GIB + 3 * FAR),
        "a far rise whose write failed wasn't tried again ten minutes on"
    );
    // A write landed, so the next far rise is written at its beat.
    let last = [seen(HOME, ONE, 300 * GIB + 4 * FAR)];
    keeper.beat(tried + SAVE_EVERY + 30.0, last);
    assert_eq!(
        load(&state),
        with_most(300 * GIB, 300 * GIB + 4 * FAR),
        "a far rise waited though the write before it landed"
    );
}

// A write owed at its beat is owed so whatever is noted after it: a
// rise that only waits takes nothing from it.
#[test]
fn a_least_owed_is_written_at_its_beat_whatever_rise_is_noted_beside_it_or_after() {
    const DATA: &str = "/data";
    const SECOND: u64 = 1 << 63 | 0xbeef;
    for fall_first in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().to_owned();
        let both = least(&[(HOME, ONE, &[BEFORE]), (DATA, SECOND, &[BEFORE])]);
        fs::write(state.join(FILE), serde_json::to_string(&both).unwrap()).unwrap();
        let (mut keeper, _) = keeping(&state, true);
        let reading = |home, data| [seen(HOME, ONE, home), seen(DATA, SECOND, data)];
        keeper.beat(DECEMBER_9, reading(700 * GIB, 700 * GIB));
        let (fall, rise) = (
            seen(HOME, ONE, 600 * GIB),
            seen(DATA, SECOND, 700 * GIB + STEP),
        );
        let beat = if fall_first {
            [fall, rise]
        } else {
            [rise, fall]
        };
        keeper.beat(DECEMBER_9 + 30.0, beat);
        let kept = load(&state);
        assert_eq!(
            (
                kept.places[HOME].days["2026-12-09"],
                kept.places[DATA].most["2026-12-09"]
            ),
            (600 * GIB, 700 * GIB + STEP),
            "a fall waited for a rise noted in its beat, the fall first: {fall_first}"
        );
    }
    // A fall whose write failed is tried again at the next beat,
    // though all that beat reads is a rise.
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, _) = keeping_on(&state);
    keeper.beat(DECEMBER_9, [seen(HOME, ONE, 700 * GIB)]);
    blocked(&state);
    keeper.beat(DECEMBER_9 + 30.0, [seen(HOME, ONE, 600 * GIB)]);
    fs::remove_dir_all(state.join(FILE)).unwrap();
    keeper.beat(DECEMBER_9 + 60.0, [seen(HOME, ONE, 700 * GIB + STEP)]);
    assert_eq!(
        load(&state),
        with_most(600 * GIB, 700 * GIB + STEP),
        "a fall whose write failed waited ten minutes behind a rise"
    );
}

// A later guard may keep a day's most in another shape. The file is
// still what a guard keeps: its days read, the most is written back
// as it was read, and this guard keeps none of its own over it, which
// it says once so whoever asks why a day has no most can find out.
#[test]
fn a_most_in_a_shape_this_guard_cant_read_is_written_back_as_read_and_costs_no_day() {
    for odd in [
        serde_json::json!([1, 2, 3]),
        serde_json::json!({ "2026-12-08": 1.5 }),
        serde_json::json!({ "2026-12-08": { "bytes": 7 } }),
        serde_json::json!("high"),
        // Whole numbers, by keys that are no days: this guard's own
        // would take their place at the first new day.
        serde_json::json!({ "2026-12-08T14": 5 }),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().to_owned();
        let mut file = serde_json::to_value(begun()).unwrap();
        file["places"][HOME]["most"] = odd.clone();
        fs::write(state.join(FILE), file.to_string()).unwrap();
        let (mut keeper, said) = keeping(&state, true);
        keeper.beat(DECEMBER_9, [seen(HOME, ONE, 5 * GIB)]);
        let first = written(&state);
        // Far over the day's first: a most this guard kept of the day
        // would be written at this beat.
        keeper.beat(DECEMBER_9 + 30.0, [seen(HOME, ONE, 5 * GIB + FAR)]);
        assert_eq!(
            written(&state),
            first,
            "a rise was written where a most as {odd} stands and this guard keeps none"
        );
        let said = said.lock().unwrap();
        assert_eq!(
            said.len(),
            1,
            "said once of the place, not at each beat: {said:?}"
        );
        assert!(
            said[0].contains("keeps a most of /home in a shape this guard doesn't read"),
            "what is said of a most as {odd}: {said:?}"
        );
        assert!(
            !state.join(UNREAD).exists(),
            "a most as {odd} had the file set aside"
        );
        let raw = fs::read_to_string(state.join(FILE)).unwrap();
        let after: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let place = &after["places"][HOME];
        assert_eq!(
            (&place["most"], &place["days"]),
            (
                &odd,
                &serde_json::json!({ "2026-12-08": 700 * GIB, "2026-12-09": 5 * GIB })
            ),
            "a most in another shape wasn't written back beside the days: {raw}"
        );
    }
}

// A null is none kept, as no most at all is: nothing to write back,
// and this guard keeps its own.
#[test]
fn a_most_that_is_null_is_none_kept_and_this_guard_keeps_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let mut file = serde_json::to_value(begun()).unwrap();
    file["places"][HOME]["most"] = serde_json::Value::Null;
    fs::write(state.join(FILE), file.to_string()).unwrap();
    let (mut keeper, said) = keeping(&state, true);
    keeper.beat(DECEMBER_9, [seen(HOME, ONE, 5 * GIB)]);
    assert_eq!(
        load(&state),
        with_most(5 * GIB, 5 * GIB),
        "a null most stood in the way of this guard's own"
    );
    assert_eq!(
        said.lock().unwrap().len(),
        0,
        "and nothing is said: {said:?}"
    );
}

// A most in another shape goes with its days: set by with them at a
// turn, read there by the next guard started, and taken up with them
// at the turn back. Read as days alone where it is set by, the entry
// would be one this guard can't read, and its days never taken up.
#[cfg(target_os = "linux")]
#[test]
fn a_most_in_another_shape_is_set_by_with_its_days_and_taken_up_with_them() {
    const SECOND: u64 = 1 << 63 | 0xbeef;
    let odd = serde_json::json!([1, 2, 3]);
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let mut file = serde_json::to_value(begun()).unwrap();
    file["places"][HOME]["most"] = odd.clone();
    fs::write(state.join(FILE), file.to_string()).unwrap();
    let (mut keeper, _) = keeping(&state, true);
    keeper.beat(DECEMBER_9, [seen(HOME, SECOND, GIB)]);
    let raw = fs::read_to_string(state.join(FILE)).unwrap();
    let set_by: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let place = &set_by["places"][HOME];
    assert_eq!(
        (&place["before"][0]["most"], place.get("most")),
        (&odd, None),
        "the most in another shape didn't go with the days set by: {raw}"
    );
    // The next guard started reads the entry, and takes its days up.
    let (mut keeper, _) = keeping(&state, true);
    keeper.beat(DECEMBER_9 + 60.0, [seen(HOME, ONE, 5 * GIB)]);
    let raw = fs::read_to_string(state.join(FILE)).unwrap();
    let back: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let place = &back["places"][HOME];
    assert_eq!(
        (&place["most"], &place["days"]),
        (
            &odd,
            &serde_json::json!({ "2026-12-08": 700 * GIB, "2026-12-09": 5 * GIB })
        ),
        "days set by beside a most in another shape weren't taken up again: {raw}"
    );
}
