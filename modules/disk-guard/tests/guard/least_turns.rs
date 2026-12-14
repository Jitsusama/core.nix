//! What a place's days do when it is read on another disk, which place
//! goes for a new one's room, and what a keeper says of a failure that
//! follows another.

use super::least::{DATA, DAY, DECEMBER_9, GIB, HOME, ONE, OTHER, days, keeping, least, seen};
use disk_guard::least::{
    Days, Earlier, FILE, Least, PLACES, load, named_on, note, of, of_one_disk, room,
};
use std::fs;
use std::path::Path;

/// The folder the cases' places are in, each `/mnt/NN`.
fn mount(place: usize) -> String {
    format!("/mnt/{place:02}")
}

#[test]
fn a_devices_days_are_let_go_at_a_turn_since_its_number_may_be_another_disks_next() {
    // A device's number is handed to another disk by a boot, or by
    // what is plugged in next: its days aren't set by, so they are
    // never taken up as those of whatever has the number then.
    let mut kept = Least::default();
    assert!(
        note(&mut kept, DECEMBER_9, DATA, OTHER, 5 * GIB).is_some(),
        "a day"
    );
    let other = OTHER + 16;
    assert!(
        note(&mut kept, DECEMBER_9 + 60.0, DATA, other, 6 * GIB).is_some(),
        "read as another device"
    );
    let place = &kept.places[DATA];
    assert_eq!(place.disk, other, "{place:?}");
    assert_eq!(place.days, days(&[("2026-12-09", 6 * GIB)]), "{place:?}");
    assert_eq!(place.before, [], "no day of the first is set by");
    // Less than the device before had in use: its most isn't this
    // one's, nor its least.
    assert!(
        note(&mut kept, DECEMBER_9 + 120.0, DATA, OTHER, 4 * GIB).is_some(),
        "the first number again"
    );
    let place = &kept.places[DATA];
    let only = days(&[("2026-12-09", 4 * GIB)]);
    assert_eq!(place.days, only, "only what is read of it now: {place:?}");
    assert_eq!(
        place.most,
        days(&[]),
        "a day begun again at a turn has no most: {place:?}"
    );
    assert_eq!(place.before, [], "{place:?}");
}

#[test]
fn a_devices_days_a_file_holds_set_by_are_neither_taken_up_nor_said() {
    // A file may hold a device's days set by, as a guard from before
    // only a pool's were would have written them.
    let other = OTHER + 16;
    let set_by = Earlier {
        disk: other,
        days: days(&[("2026-12-08", 3 * GIB)]),
        ..Earlier::default()
    };
    let mut kept = least(&[(DATA, OTHER, &[("2026-12-09", 5 * GIB)])]);
    kept.places.get_mut(DATA).unwrap().before.push(set_by);
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(FILE), serde_json::to_string(&kept).unwrap()).unwrap();
    let there = |_: &Path| Some(other);
    assert_eq!(
        of(other, &[dir.path()], "2026-12-09", there),
        Days::new(),
        "whatever has the number now, the days aren't said as its"
    );
    assert!(
        note(&mut kept, DECEMBER_9 + 60.0, DATA, other, 6 * GIB).is_some(),
        "read on that number"
    );
    let place = &kept.places[DATA];
    assert_eq!(
        place.days,
        days(&[("2026-12-09", 6 * GIB)]),
        "only what is read of it now: {place:?}"
    );
    assert_eq!(place.before, [], "and none is set by: {place:?}");
}

#[test]
fn a_number_with_its_top_bit_set_names_a_disk_only_where_a_pool_has_one() {
    assert!(named_on(true, ONE), "a Btrfs pool's, on Linux");
    assert!(!named_on(true, OTHER), "a device's doesn't");
    // A Mac's container has the top bit too, and its number is handed
    // to another disk as a device's is.
    assert!(!named_on(false, ONE), "nor a container's on a Mac");
}

#[test]
fn days_under_a_number_with_its_top_bit_set_are_set_by_only_on_the_machine_it_names_a_disk_on() {
    // What a turn does on the machine this runs on, whichever it is:
    // the case above is of the rule alone, which a turn could pass by.
    // No check runs the cases on a Mac; one run there holds a turn to
    // letting a container's days go.
    let names = named_on(cfg!(target_os = "linux"), ONE);
    let mut kept = Least::default();
    assert!(
        note(&mut kept, DECEMBER_9, DATA, ONE, 5 * GIB).is_some(),
        "a day"
    );
    let two = ONE + 16;
    assert!(
        note(&mut kept, DECEMBER_9 + 60.0, DATA, two, 6 * GIB).is_some(),
        "read on another such number"
    );
    let place = &kept.places[DATA];
    assert_eq!(place.days, days(&[("2026-12-09", 6 * GIB)]), "{place:?}");
    assert_eq!(!place.before.is_empty(), names, "set by: {place:?}");
    // Nor are such days a file holds set by taken up there, by a
    // place read on their number again.
    let set_by = Earlier {
        disk: ONE,
        days: days(&[("2026-12-08", 3 * GIB)]),
        ..Earlier::default()
    };
    let mut held = least(&[(DATA, two, &[("2026-12-09", 6 * GIB)])]);
    held.places.get_mut(DATA).unwrap().before = vec![set_by];
    assert!(
        note(&mut held, DECEMBER_9 + 60.0, DATA, ONE, 7 * GIB).is_some(),
        "read on the number they are set by under"
    );
    let place = &held.places[DATA];
    let taken_up = place.days.contains_key("2026-12-08");
    assert_eq!(taken_up, names, "taken up: {place:?}");
}

/// A place's turn between two Btrfs pools, whose numbers name them
/// across boots: only Linux has such a number.
#[cfg(target_os = "linux")]
mod between_pools {
    use super::super::least::{
        DATA, DAY, DECEMBER_9, GIB, HOME, ONE, as_kept, days, keeping, seen,
    };
    use disk_guard::least::{BEFORE, Days, Due, Earlier, FILE, Least, STEP, load, note, of};
    use std::fs;
    use std::path::Path;

    /// A second pool.
    const TWO: u64 = 1 << 63 | 0xda7a;

    #[test]
    fn a_place_on_another_disk_has_its_days_set_by_and_none_of_them_said_of_that_disk() {
        let mut kept = Least::default();
        assert!(
            note(&mut kept, DECEMBER_9, DATA, TWO, 5 * GIB).is_some(),
            "a day"
        );
        assert!(
            note(&mut kept, DECEMBER_9 + DAY, DATA, TWO, 6 * GIB).is_some(),
            "another"
        );
        assert_eq!(
            note(
                &mut kept,
                DECEMBER_9 + DAY + 30.0,
                DATA,
                TWO,
                6 * GIB + STEP
            ),
            Some(Due::Soon),
            "a step over it, so the day's most is not its least"
        );
        // The place's first day was begun partway, and has none.
        let highs = days(&[("2026-12-10", 6 * GIB + STEP)]);
        let dir = tempfile::tempdir().unwrap();
        let write = |kept: &Least| {
            fs::write(dir.path().join(FILE), serde_json::to_string(kept).unwrap()).unwrap();
        };
        write(&kept);
        let states = [dir.path()];
        let both = days(&[("2026-12-09", 5 * GIB), ("2026-12-10", 6 * GIB)]);
        let today = "2026-12-10";
        assert_eq!(of(TWO, &states, today, as_kept(&kept)), both, "its own");
        // The place is mounted, on a disk that isn't the one its days were
        // kept of: another disk is there.
        let moved = |_: &Path| Some(ONE);
        assert_eq!(
            of(TWO, &states, today, moved),
            Days::new(),
            "a place no longer on the disk its days were kept of says none of them"
        );
        let unmounted = |_: &Path| None;
        assert_eq!(
            of(TWO, &states, today, unmounted),
            Days::new(),
            "nor one on none"
        );
        assert_eq!(
            of(ONE, &states, today, moved),
            Days::new(),
            "nor are they said of the disk the place is on now"
        );
        // A beat that meets the place on another disk, as between its
        // disk's unmounting and the guard's next look, sets its days by.
        assert!(
            note(&mut kept, DECEMBER_9 + DAY + 60.0, DATA, TWO, 6 * GIB).is_none(),
            "the same disk, the same least: nothing changes"
        );
        assert!(
            note(&mut kept, DECEMBER_9 + DAY + 120.0, DATA, ONE, 6 * GIB).is_some(),
            "another disk at the place is a change, though the day has that least"
        );
        let set_by = Earlier {
            disk: TWO,
            days: both.clone(),
            most: highs.clone(),
            ..Earlier::default()
        };
        let beneath = days(&[("2026-12-10", 6 * GIB)]);
        let place = &kept.places[DATA];
        assert_eq!(place.disk, ONE, "{place:?}");
        assert_eq!(place.days, beneath, "{place:?}");
        assert_eq!(
            place.most,
            days(&[]),
            "the day on the disk beneath, begun at the turn, gained a most: {place:?}"
        );
        assert_eq!(place.before, [set_by], "the other disk's days are kept");
        write(&kept);
        assert_eq!(
            load(dir.path()),
            kept,
            "and written and read back with each day's most"
        );
        assert_eq!(
            of(TWO, &states, today, |_: &Path| Some(TWO)),
            both,
            "and said again once the place is on their disk"
        );
        assert_eq!(
            of(ONE, &states, today, moved),
            days(&[("2026-12-10", 6 * GIB)]),
            "the reading of the disk beneath is that disk's"
        );
        // Back on its disk, the place goes on from the days set by: a
        // change to write though today has that least already.
        assert_eq!(
            note(&mut kept, DECEMBER_9 + DAY + 180.0, DATA, TWO, 6 * GIB),
            Some(Due::Now),
            "taken up again, to write at that beat"
        );
        let place = &kept.places[DATA];
        assert_eq!((place.disk, &place.days), (TWO, &both), "{place:?}");
        assert_eq!(place.most, highs, "each day's most with its day: {place:?}");
        assert_eq!(place.before.len(), 1, "the disk beneath's day set by");
        assert_eq!(place.before[0].disk, ONE, "{place:?}");
        assert_eq!(place.before[0].most, days(&[]), "with no most: {place:?}");
    }

    #[test]
    fn only_the_disks_a_place_was_on_last_have_their_days_set_by() {
        let mut kept = Least::default();
        assert!(
            note(&mut kept, DECEMBER_9, DATA, TWO, 5 * GIB).is_some(),
            "a day"
        );
        // The one left longest ago goes first.
        let pool = |disk: u64| 1 << 63 | disk;
        for disk in 1..=5_u64 {
            assert!(
                note(&mut kept, DECEMBER_9 + 60.0, DATA, pool(disk), GIB).is_some(),
                "{disk}"
            );
        }
        let before: Vec<u64> = kept.places[DATA]
            .before
            .iter()
            .map(|earlier| earlier.disk)
            .collect();
        assert_eq!(
            before,
            [pool(2), pool(3), pool(4)],
            "{BEFORE} of them, the newest last"
        );
    }

    #[test]
    fn what_a_later_guard_kept_beside_a_places_days_goes_with_them_through_a_turn() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().to_owned();
        let later = format!(
            r#"{{"places": {{"/home": {{"disk": {ONE}, "kind": "btrfs",
                "before": [{{"disk": {TWO}, "days": {{"2026-12-01": 1}}, "why": "moved"}}],
                "days": {{"2026-12-09": 7}}}},
                "/data": {{"disk": {ONE}, "kind": "no day yet", "days": {{}}}}}}}}"#
        );
        fs::write(state.join(FILE), later).unwrap();
        let (mut keeper, _said) = keeping(&state, true);
        // Read on the disk it was on before: that disk's days are taken up
        // with what was kept beside them, and the days it had go by with
        // what was kept beside those.
        keeper.beat(DECEMBER_9 + DAY, [seen(HOME, TWO, 9)]);
        let raw = fs::read_to_string(state.join(FILE)).unwrap();
        let written: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let place = &written["places"][HOME];
        assert_eq!(place["disk"], TWO, "{raw}");
        assert_eq!(place["why"], "moved", "beside the days taken up: {raw}");
        assert_eq!(place["days"]["2026-12-01"], 1, "{raw}");
        assert_eq!(place.get("kind"), None, "not beside another disk's: {raw}");
        let before = &place["before"][0];
        assert_eq!(before["disk"], ONE, "{raw}");
        assert_eq!(before["kind"], "btrfs", "beside the days set by: {raw}");
        assert_eq!(before.get("why"), None, "{raw}");
        // And back: each is beside its own disk's days again. A place
        // with no day kept yet has what was beside it set by all the same.
        keeper.beat(
            DECEMBER_9 + DAY + 30.0,
            [seen(HOME, ONE, 9), seen(DATA, TWO, 9)],
        );
        let raw = fs::read_to_string(state.join(FILE)).unwrap();
        let written: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let place = &written["places"][HOME];
        assert_eq!(place["kind"], "btrfs", "{raw}");
        assert_eq!(place["before"][0]["why"], "moved", "{raw}");
        let dayless = &written["places"][DATA]["before"][0];
        assert_eq!(dayless["disk"], ONE, "{raw}");
        assert_eq!(dayless["kind"], "no day yet", "{raw}");
    }

    #[test]
    fn what_was_kept_beside_days_set_by_under_a_places_own_name_is_let_go_at_their_taking_up() {
        // A later guard may keep, beside a disk's days set by, something
        // under a name a place writes of itself: taken up with the days,
        // it would be written as the place's own where it has none.
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().to_owned();
        let later = format!(
            r#"{{"places": {{"/home": {{"disk": {ONE}, "days": {{"2026-12-09": 7}},
                "before": [{{"disk": {TWO}, "days": {{"2026-12-01": 1}}, "why": "moved",
                    "before": "what a later guard means by it"}}]}}}}}}"#
        );
        fs::write(state.join(FILE), later).unwrap();
        let (mut keeper, said) = keeping(&state, true);
        keeper.beat(DECEMBER_9 + DAY, [seen(HOME, TWO, 9)]);
        assert_eq!(*said.lock().unwrap(), [""; 0], "the file read");
        let raw = fs::read_to_string(state.join(FILE)).unwrap();
        let kept = disk_guard::least::read(&state);
        let kept =
            kept.unwrap_or_else(|error| panic!("what was written won't read: {error}: {raw}"));
        let place = &kept.places[HOME];
        assert_eq!(place.disk, TWO, "{raw}");
        assert_eq!(place.days["2026-12-01"], 1, "the days are taken up: {raw}");
        assert_eq!(
            place.rest["why"], "moved",
            "with what else was beside: {raw}"
        );
        assert_eq!(place.before.len(), 1, "{raw}");
        assert_eq!(
            place.before[0].disk, ONE,
            "only the disk left is before: {raw}"
        );
        // A place with no day to set by has no list of its own to write
        // in that name's place: a list kept beside the days taken up
        // would be read back as the disks the place was on before.
        let third = TWO + 16;
        let later = format!(
            r#"{{"places": {{"/home": {{"disk": {ONE}, "before": [
                {{"disk": {TWO}, "days": {{"2026-12-01": 1}},
                    "before": [{{"disk": {third}, "days": {{"2026-11-30": 2}}}}]}}]}}}}}}"#
        );
        fs::write(state.join(FILE), later).unwrap();
        let (mut keeper, said) = keeping(&state, true);
        keeper.beat(DECEMBER_9 + DAY, [seen(HOME, TWO, 9)]);
        assert_eq!(*said.lock().unwrap(), [""; 0], "the file read");
        let raw = fs::read_to_string(state.join(FILE)).unwrap();
        let place = &disk_guard::least::load(&state).places[HOME];
        assert_eq!(place.days["2026-12-01"], 1, "the days are taken up: {raw}");
        assert_eq!(place.before, [], "and no disk before is made of it: {raw}");
    }
}

#[test]
fn days_set_by_in_a_shape_this_guard_cant_read_are_passed_over_and_written_back_as_read() {
    // A later guard may write a disk's days set by in another shape.
    // Read as one value with the file, one such entry would have the
    // whole file set aside, and every place's days with it.
    let dir = tempfile::tempdir().unwrap();
    let seven = 700 * GIB;
    let later = format!(
        r#"{{"places": {{
            "/home": {{"disk": {ONE}, "days": {{"2026-12-09": {seven}}}, "before": [
                {{"days": {{"2026-12-01": 1}}}},
                {{"disk": {OTHER}, "days": {{"2026-12-02": "two"}}}},
                {{"disk": {OTHER}, "days": {{"2026-12-03": 3}}}},
                "set by"]}},
            "/data": {{"disk": {ONE}, "days": {{"2026-12-09": 5}}, "before": {{"by": "disk"}}}}
        }}}}"#
    );
    fs::write(dir.path().join(FILE), &later).unwrap();
    let kept = disk_guard::least::read(dir.path());
    let kept = kept.unwrap_or_else(|error| panic!("the file won't read: {error}: {later}"));
    let home = &kept.places[HOME];
    assert_eq!(home.days["2026-12-09"], seven, "the place's own days stand");
    let read: Vec<_> = home.before.iter().map(|earlier| &earlier.days).collect();
    assert_eq!(
        read,
        [&Days::from([("2026-12-03".to_owned(), 3)])],
        "the one entry that reads, and none of the three that don't"
    );
    let data = &kept.places[DATA];
    assert_eq!(data.days["2026-12-09"], 5, "beside a list that is none");
    assert!(data.before.is_empty(), "which reads as no days set by");
    // A beat that writes the file writes each back as it was read: the
    // later guard that wrote them finds them, going forward again.
    let (mut keeper, said) = keeping(dir.path(), true);
    keeper.beat(DECEMBER_9, [seen(HOME, ONE, 600 * GIB)]);
    let written = fs::read_to_string(dir.path().join(FILE)).unwrap();
    let written: serde_json::Value = serde_json::from_str(&written).unwrap();
    let home = &written["places"][HOME];
    assert_eq!(home["days"]["2026-12-09"], 600 * GIB, "written: {home}");
    let as_read = serde_json::json!([
        {"days": {"2026-12-01": 1}},
        {"disk": OTHER, "days": {"2026-12-02": "two"}},
        "set by",
        {"disk": OTHER, "days": {"2026-12-03": 3}},
    ]);
    assert_eq!(home["before"], as_read, "those unread first, as read");
    let unlisted = serde_json::json!({"by": "disk"});
    assert_eq!(written["places"][DATA]["before"], unlisted, "as read");
    assert_eq!(*said.lock().unwrap(), [""; 0], "and nothing to say of it");
}

#[test]
fn a_guard_is_as_crowded_as_it_was_only_while_a_place_unread_would_have_no_room() {
    // The places numbered are watched, each read but those in `unread`.
    let beat = |places: std::ops::Range<usize>, unread: &[usize]| {
        let places = places.map(|place| {
            let (path, read) = seen(mount(place), OTHER, GIB);
            (path, read.filter(|_| !unread.contains(&place)))
        });
        places.collect::<Vec<_>>()
    };
    // Crowded; then as many watched as are kept, one of those kept
    // unread for the beat; then crowded again, which is said anew.
    let dir = tempfile::tempdir().unwrap();
    let (mut keeper, said) = keeping(dir.path(), true);
    keeper.beat(DECEMBER_9, beat(0..PLACES + 1, &[]));
    keeper.beat(DECEMBER_9 + 30.0, beat(0..PLACES, &[5]));
    keeper.beat(DECEMBER_9 + 60.0, beat(0..PLACES + 1, &[]));
    let lines = said.lock().unwrap().clone();
    assert_eq!(
        lines.len(),
        2,
        "a kept place unread holds nothing: {lines:?}"
    );
    // Not crowded, a place past those kept unread at its first beat:
    // read at the next, it is the first the guard says.
    let dir = tempfile::tempdir().unwrap();
    let (mut keeper, said) = keeping(dir.path(), true);
    keeper.beat(DECEMBER_9, beat(0..PLACES, &[]));
    keeper.beat(DECEMBER_9 + 30.0, beat(0..PLACES + 1, &[PLACES]));
    assert_eq!(*said.lock().unwrap(), [""; 0], "nothing read past them");
    keeper.beat(DECEMBER_9 + 60.0, beat(0..PLACES + 1, &[]));
    let lines = said.lock().unwrap().clone();
    assert_eq!(lines.len(), 1, "said as it is first read: {lines:?}");
    // Crowded, with a place that never reads; then two fewer watched,
    // so the one past those kept has room and the one unread would
    // have; then as many again: crowded anew, and said.
    let dir = tempfile::tempdir().unwrap();
    let (mut keeper, said) = keeping(dir.path(), true);
    let never = [PLACES + 1];
    keeper.beat(DECEMBER_9, beat(0..PLACES + 2, &never));
    keeper.beat(DECEMBER_9 + 30.0, beat(2..PLACES + 2, &never));
    assert_eq!(said.lock().unwrap().len(), 1, "no longer crowded");
    keeper.beat(DECEMBER_9 + 60.0, beat(0..PLACES + 2, &never));
    let lines = said.lock().unwrap().clone();
    assert_eq!(lines.len(), 2, "crowded again, said again: {lines:?}");
}

#[test]
fn of_two_places_no_longer_watched_and_read_last_on_one_day_the_first_by_path_goes() {
    // The common case: places a guard stops watching together were
    // each read last at the same beat.
    let mut kept = Least::default();
    for place in 0..PLACES {
        assert!(
            note(&mut kept, DECEMBER_9, &mount(place), OTHER, GIB).is_some(),
            "{place}"
        );
    }
    let watched = |path: &str| path != "/mnt/05" && path != "/mnt/09";
    assert!(
        room(&mut kept, DECEMBER_9 + DAY, HOME, &watched),
        "one of the two makes room"
    );
    assert!(!kept.places.contains_key("/mnt/05"), "the first by path");
    assert!(kept.places.contains_key("/mnt/09"), "not the one after it");
}

#[test]
fn a_keeper_gives_a_new_place_the_room_of_one_it_no_longer_watches() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, said) = keeping(&state, true);
    let all = (0..PLACES).map(|place| seen(mount(place), OTHER, GIB));
    keeper.beat(DECEMBER_9, all);
    assert_eq!(load(&state).places.len(), PLACES, "as many as are kept");
    // The same but one, and a place it hadn't watched.
    let fewer = (1..PLACES).map(|place| seen(mount(place), OTHER, GIB));
    let new = fewer.chain([seen(HOME, ONE, 700 * GIB)]);
    keeper.beat(DECEMBER_9 + 30.0, new);
    let kept = load(&state);
    assert_eq!(
        kept.places[HOME].days,
        days(&[("2026-12-09", 700 * GIB)]),
        "the new place has its day"
    );
    assert!(!kept.places.contains_key("/mnt/00"), "for the one left out");
    assert_eq!(kept.places.len(), PLACES, "{:?}", kept.places.keys());
    assert_eq!(*said.lock().unwrap(), [""; 0], "and nothing is said");
}

#[test]
fn a_place_whose_disk_wont_say_which_it_is_for_a_beat_is_watched_and_keeps_its_room() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    let (mut keeper, said) = keeping(&state, true);
    let all = |unread: Option<usize>| {
        let places = (0..=PLACES).map(move |place| {
            let (path, read) = seen(mount(place), OTHER, GIB);
            (path, read.filter(|_| unread != Some(place)))
        });
        places.collect::<Vec<_>>()
    };
    keeper.beat(DECEMBER_9, all(None));
    let kept = load(&state);
    assert!(!kept.places.contains_key("/mnt/16"), "one past those kept");
    // One kept place isn't read for a beat, as where no handle is left
    // to open it with: the one past those kept doesn't take its room.
    keeper.beat(DECEMBER_9 + 30.0, all(Some(5)));
    assert_eq!(load(&state), kept, "the place unread keeps its days");
    keeper.beat(DECEMBER_9 + 60.0, all(None));
    assert_eq!(load(&state), kept, "and its room, read again");
    assert_eq!(said.lock().unwrap().len(), 1, "crowded, said the once");
    // Nor is it said anew where the one past those kept goes unread
    // for a beat: the guard never stopped watching more than are kept.
    keeper.beat(DECEMBER_9 + 90.0, all(Some(PLACES)));
    keeper.beat(DECEMBER_9 + 120.0, all(None));
    let lines = said.lock().unwrap().clone();
    assert_eq!(lines.len(), 1, "still the once: {lines:?}");
    // A beat that reads no place reads no file.
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(FILE), "{ not what a guard kept").unwrap();
    let (mut keeper, said) = keeping(dir.path(), true);
    keeper.beat(DECEMBER_9, [(Path::new(HOME).to_owned(), None)]);
    assert_eq!(*said.lock().unwrap(), [""; 0], "nothing read, or said");
}

#[test]
fn a_write_that_fails_as_the_read_before_it_did_is_said_as_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().to_owned();
    // A folder where the file is: reading it fails.
    fs::create_dir(state.join(FILE)).unwrap();
    let (mut keeper, said) = keeping(&state, true);
    keeper.beat(DECEMBER_9, [seen(HOME, ONE, 700 * GIB)]);
    let read_failed = said.lock().unwrap().clone();
    assert_eq!(read_failed.len(), 1, "{read_failed:?}");
    // The file reads now, and a folder stands where its write begins:
    // the write fails with the words the read failed with.
    fs::remove_dir(state.join(FILE)).unwrap();
    let writing = state.join(".writing");
    let begun = format!("{FILE}.{}.new", std::process::id());
    fs::create_dir_all(writing.join(begun)).unwrap();
    keeper.beat(DECEMBER_9 + 30.0, [seen(HOME, ONE, 700 * GIB)]);
    assert!(!state.join(FILE).exists(), "the write failed");
    let said = said.lock().unwrap();
    assert_eq!(said.len(), 3, "the write's failure is said too: {said:?}");
    assert!(said[1].contains("fails no longer"), "{said:?}");
    assert!(
        said[2].contains("keeping each disk's least use"),
        "{said:?}"
    );
    let why = |line: &str| line.rsplit(": ").next().map(str::to_owned);
    assert_eq!(
        why(&said[0]),
        why(&said[2]),
        "for the same reason: {said:?}"
    );
}

#[test]
fn a_reading_is_of_the_disk_asked_before_its_measure_and_after_or_it_is_none() {
    // What a disk asked which it is says at its first asking and its
    // second: a mount that lands between the two changes the answer.
    let asked = |said: [Option<u64>; 2]| {
        let turn = std::cell::Cell::new(0);
        move || said[turn.replace(turn.get() + 1)]
    };
    let same = || asked([Some(ONE), Some(ONE)]);
    let space = || Some((1000 * GIB + 1, 300 * GIB));
    assert_eq!(
        of_one_disk(same(), space),
        Some((ONE, 700 * GIB + 1)),
        "its size less what is free of it, to the byte"
    );
    // The measure lies between the two askings: a disk asked twice
    // after it would miss a mount that landed before it.
    let asks = std::cell::Cell::new(0);
    let counted = || {
        asks.set(asks.get() + 1);
        Some(ONE)
    };
    let between = || (asks.get() == 1).then_some((GIB, 0));
    assert_eq!(
        of_one_disk(counted, between),
        Some((ONE, GIB)),
        "measured after one asking, not none or both"
    );
    let more_free = || Some((GIB, 2 * GIB));
    assert_eq!(
        of_one_disk(same(), more_free),
        Some((ONE, 0)),
        "a disk that says more free than it holds has none in use"
    );
    let other = asked([Some(ONE), Some(OTHER)]);
    assert_eq!(
        of_one_disk(other, space),
        None,
        "the bytes of one disk aren't kept as a day of another"
    );
    for (unsaid, which) in [([None, Some(ONE)], "before"), ([Some(ONE), None], "after")] {
        let none = of_one_disk(asked(unsaid), space);
        assert_eq!(none, None, "a disk that won't say which it is {which}");
    }
    assert_eq!(
        of_one_disk(same(), || None),
        None,
        "nor one with no measure"
    );
}
