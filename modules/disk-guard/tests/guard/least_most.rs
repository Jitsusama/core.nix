//! Each day's most use of each disk, kept beside its least: which
//! readings a day keeps as its most, that a day let go takes its most
//! with it, when a keeper writes a rise, and what a file from before a
//! guard kept one reads as.

use super::least::{DAY, DECEMBER_9, GIB, HOME, ONE, days, keeping, least, seen, written};
use disk_guard::least::{FILE, KEPT, Least, STEP, load, note};
use std::fs;

#[test]
fn a_day_keeps_a_places_first_reading_as_its_most_and_then_only_one_a_step_over_it() {
    let mut kept = Least::default();
    let noon = DECEMBER_9 + DAY / 2.0;
    assert!(note(&mut kept, noon, HOME, ONE, 700 * GIB), "a day's first");
    assert!(
        !note(&mut kept, noon + 30.0, HOME, ONE, 700 * GIB + STEP - 1),
        "a rise under a step isn't written"
    );
    assert!(
        note(&mut kept, noon + 60.0, HOME, ONE, 700 * GIB + STEP),
        "a whole step over the most is the new most"
    );
    assert!(
        !note(&mut kept, noon + 90.0, HOME, ONE, 700 * GIB),
        "back at the day's least changes nothing"
    );
    assert!(
        note(&mut kept, noon + 120.0, HOME, ONE, 600 * GIB),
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
        assert!(note(&mut kept, at, HOME, ONE, GIB), "day {day}");
        assert!(
            note(&mut kept, at + 60.0, HOME, ONE, GIB + STEP),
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
fn a_keeper_writes_a_rise_only_once_it_is_a_step_over_the_days_most() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, _) = keeping(&state, true);
    keeper.beat(DECEMBER_9, [seen(HOME, ONE, 700 * GIB)]);
    let first = written(&state);
    keeper.beat(DECEMBER_9 + 30.0, [seen(HOME, ONE, 700 * GIB + STEP - 1)]);
    assert_eq!(written(&state), first, "under a step over, the file stands");
    keeper.beat(DECEMBER_9 + 60.0, [seen(HOME, ONE, 700 * GIB + STEP)]);
    let risen = written(&state);
    assert_ne!(risen, first, "a whole step over is written");
    let mut all = least(&[(HOME, ONE, &[("2026-12-09", 700 * GIB)])]);
    all.places.get_mut(HOME).unwrap().most = days(&[("2026-12-09", 700 * GIB + STEP)]);
    assert_eq!(load(&state), all, "the day's least beside its most");
    // The next guard goes on from the most the file holds.
    let (mut keeper, _) = keeping(&state, true);
    keeper.beat(DECEMBER_9 + 90.0, [seen(HOME, ONE, 700 * GIB + STEP)]);
    assert_eq!(written(&state), risen, "the same most again isn't written");
}

#[test]
fn a_file_from_before_a_days_most_was_kept_gains_one_only_for_the_days_read_since() {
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
    let (mut keeper, _) = keeping(&state, true);
    keeper.beat(DECEMBER_9 + 60.0, [seen(HOME, ONE, 9 * GIB)]);
    let raw = fs::read_to_string(state.join(FILE)).unwrap();
    let kept: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let place = &kept["places"][HOME];
    assert_eq!(
        place["days"]["2026-12-09"],
        7 * GIB,
        "the least stands: {raw}"
    );
    assert_eq!(
        place["most"],
        serde_json::json!({"2026-12-09": 9 * GIB}),
        "the most is of what was read since, and the day before has none: {raw}"
    );
}
