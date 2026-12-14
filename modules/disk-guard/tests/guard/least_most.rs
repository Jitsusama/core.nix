//! Each day's most use of each disk, kept beside its least: which
//! readings a day keeps as its most, that a day let go takes its most
//! with it, when a keeper writes a rise, and that a day whose least
//! stands with no most gains none.

use super::least::{DAY, DECEMBER_9, GIB, HOME, ONE, days, keeping, least, seen, written};
use disk_guard::least::{Due, FILE, KEPT, Least, SAVE_EVERY, STEP, load, note};
use std::fs;
use std::path::Path;

/// Something in the way of the file a keeper writes in `state`, so a
/// write fails: nothing renames a file over a folder that holds one.
fn blocked(state: &Path) {
    fs::remove_file(state.join(FILE)).unwrap();
    fs::create_dir(state.join(FILE)).unwrap();
    fs::write(state.join(FILE).join("in the way"), "").unwrap();
}

#[test]
fn a_day_keeps_a_places_first_reading_as_its_most_and_then_only_one_a_step_over_it() {
    let mut kept = Least::default();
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
    assert_eq!(place.days, days(&[("2026-12-09", 600 * GIB)]), "{place:?}");
    assert_eq!(
        place.most,
        days(&[("2026-12-09", 700 * GIB + STEP)]),
        "and leaves its most where it rose to: {place:?}"
    );
}

#[test]
fn a_day_let_go_takes_its_most_with_it() {
    let mut kept = Least::default();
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
    let (mut keeper, _) = keeping(&state, true);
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
    let mut all = least(&[(HOME, ONE, &[("2026-12-09", 700 * GIB)])]);
    all.places.get_mut(HOME).unwrap().most = days(&[("2026-12-09", 700 * GIB + STEP)]);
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
    let (mut keeper, _) = keeping(&state, true);
    let noon = DECEMBER_9 + DAY / 2.0;
    keeper.beat(noon, [seen(HOME, ONE, 700 * GIB)]);
    let first = written(&state);
    keeper.beat(noon + 30.0, [seen(HOME, ONE, 700 * GIB + STEP)]);
    assert_eq!(written(&state), first, "the rise waits");
    keeper.beat(noon + 60.0, [seen(HOME, ONE, 600 * GIB)]);
    let fallen = written(&state);
    assert_ne!(fallen, first, "a fall is written at the beat that reads it");
    let mut all = least(&[(HOME, ONE, &[("2026-12-09", 600 * GIB)])]);
    all.places.get_mut(HOME).unwrap().most = days(&[("2026-12-09", 700 * GIB + STEP)]);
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
    let (mut keeper, said) = keeping(&state, true);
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
    keeper.beat(DECEMBER_9 + 2.0 * SAVE_EVERY, risen);
    let high = &load(&state).places[HOME].most["2026-12-09"];
    assert_eq!(*high, 700 * GIB + STEP, "tried again ten minutes on");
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
