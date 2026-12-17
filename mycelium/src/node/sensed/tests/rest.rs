//! What a node takes up again of a file that rested: only a count a
//! node reaches, and no time of saying later than now.

use super::*;

const DAY: i64 = 24 * 60 * 60 * 1000;

/// A tray taking up `rested` again, planted where one rests, why it
/// wasn't taken, where it wasn't, and the folder, which goes as it is
/// dropped.
fn taken_up(rested: &Value) -> (tempfile::TempDir, Tray, Option<String>) {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    fs::create_dir(&folder).expect("made");
    fs::write(folder.join("sensed.json"), rested.to_string()).expect("written");
    let (tray, why) = Tray::at(Some(&folder));
    (dir, tray, why)
}

/// Change `number` of tern as it rests, said at `said`.
fn rested(number: u32, said: i64) -> Value {
    let mut rested = line(number, json!({"draft": "no"}));
    rested["said"] = json!(said);
    rested
}

/// Each unit resting in `dir` once `tray` is put to rest, and when it
/// rests as said.
fn resting(dir: &tempfile::TempDir, tray: &Tray) -> Vec<(String, i64)> {
    tray.rest().expect("it rests");
    let rested = fs::read(dir.path().join("receptors/sensed.json")).expect("read");
    let rested: Value = serde_json::from_slice(&rested).expect("an object");
    let units = rested["units"].as_array().expect("a list").iter();
    units
        .map(|unit| {
            let name = unit["unit"].as_str().expect("a unit");
            (name.to_owned(), unit["said"].as_i64().expect("a time"))
        })
        .collect()
}

/// The units the first record of `cell`, kept by `session`, is told.
fn told(tray: &Tray, session: &str, cell: &str) -> Vec<Value> {
    let told = tray.of(session, cell, 0, Proof::Alone)[0]["told"].clone();
    let told = told.as_array().expect("a list").iter();
    told.map(|told| told["unit"].clone()).collect()
}

#[test]
fn a_count_past_what_a_node_reaches_is_said_and_never_counted_on_from() {
    // Half the most a count read as a number holds whole.
    let most = 1_u64 << 52;
    let units = [rested(12, 1_000)];
    let (_dir, tray, why) = taken_up(&json!({"seq": u64::MAX, "units": units}));
    let why = why.expect("it says why");
    assert!(why.contains("counts past what a node reaches"), "{why}");
    assert_eq!(tray.seq(), 0, "and it counts from none");
    tray.stand(&one(&[TERN]), 1_000);
    let none: [Value; 0] = [];
    assert_eq!(told(&tray, "aaaaaa", "AAAAAA"), none, "with none it held");
    let (_dir, tray, why) = taken_up(&json!({"seq": most + 1, "units": []}));
    assert!(why.is_some(), "one past the most is past it");
    assert_eq!(tray.seq(), 0);
    let (_dir, tray, why) = taken_up(&json!({"seq": most, "units": []}));
    assert_eq!((why, tray.seq()), (None, most), "the most itself rests");
    tray.stand(&one(&[TERN]), 1_000);
    let next = read(&tray, most)[0]["seq"].clone();
    assert_eq!(next, json!(most + 1), "and is counted on from");
    let read = next.as_f64().expect("a number");
    assert_eq!(
        read.to_string(),
        (most + 1).to_string(),
        "to a count a number still holds whole"
    );
}

#[test]
fn a_change_rested_as_said_after_now_stands_a_day_from_now_and_no_longer() {
    let now = 2 * DAY;
    let (dir, tray, why) = taken_up(&json!({"seq": 1, "units": [
        rested(12, i64::MAX),
        rested(13, now + DAY),
        rested(14, now),
        rested(15, now - DAY),
    ]}));
    assert_eq!(why, None, "the file is a tray's, whatever its times say");
    tray.stand(&one(&[TERN]), now);
    let kept = [12, 13, 14].map(|number| format!("{TERN}/{number}"));
    // A sense is told what rested once a receptor says it again.
    let again = [12, 13, 14].map(|number| line(number, json!({"draft": "no"})));
    assert_eq!(found(&tray, &again, now / 1000).same, 3, "as each rested");
    assert_eq!(
        told(&tray, "aaaaaa", "AAAAAA"),
        kept,
        "one said after now is kept, as a clock set back leaves a real one; one a day old goes"
    );
    assert_eq!(
        resting(&dir, &tray),
        kept.clone().map(|unit| (unit, now)),
        "and each rests as said now, never as it was planted"
    );
    let aaaaaa = ("aaaaaa", cell("AAAAAA", &[TERN]));
    let bbbbbb = ("bbbbbb", cell("BBBBBB", &[TERN]));
    let cccccc = ("cccccc", cell("CCCCCC", &[TERN]));
    tray.stand(&cells(&[aaaaaa.clone(), bbbbbb.clone()]), now + DAY - 1);
    assert_eq!(
        told(&tray, "bbbbbb", "BBBBBB"),
        kept,
        "it stands the day a receptor's saying it now would give it"
    );
    tray.stand(&cells(&[aaaaaa, bbbbbb, cccccc]), now + DAY);
    let none: [Value; 0] = [];
    assert_eq!(told(&tray, "cccccc", "CCCCCC"), none, "and no longer");
}

#[test]
fn a_receptors_saying_holds_a_rested_time_to_now_as_a_gathering_does() {
    let now = 2 * DAY;
    let (dir, tray, _) = taken_up(&json!({"seq": 1, "units": [rested(12, i64::MAX)]}));
    tray.found("changes", &[], now).expect("lines of changes");
    assert_eq!(
        resting(&dir, &tray),
        [(format!("{TERN}/12"), now)],
        "it rests as said now"
    );
    tray.found("changes", &[], now + DAY)
        .expect("lines of changes");
    assert!(resting(&dir, &tray).is_empty(), "and goes a day on");
}

/// The count each unit resting in `dir` last moved at, once `tray` is
/// put to rest.
fn moved_at(dir: &tempfile::TempDir, tray: &Tray) -> BTreeMap<String, u64> {
    tray.rest().expect("it rests");
    let rested = fs::read(dir.path().join("receptors/sensed.json")).expect("read");
    let rested: Value = serde_json::from_slice(&rested).expect("an object");
    let counts = rested["moved"]
        .as_object()
        .expect("the count each unit moved at rests beside what it holds");
    let counts = counts.iter();
    counts
        .map(|(unit, count)| (unit.clone(), count.as_u64().expect("a count")))
        .collect()
}

/// Each of `counts` by the change of tern it is of.
fn of_tern(counts: &[(u32, u64)]) -> BTreeMap<String, u64> {
    let counts = counts.iter();
    counts
        .map(|(number, count)| (format!("{TERN}/{number}"), *count))
        .collect()
}

#[test]
fn a_held_unit_takes_the_nodes_count_each_time_it_moves_whoever_is_told() {
    let (dir, tray, _) = taken_up(&json!({"seq": 0, "units": []}));
    // A sense of what failed takes no word of a draft, so no record
    // moves as these do.
    let failed = cell("AAAAAA", &[&format!("{TERN} on=failed")]);
    tray.stand(&cells(&[("aaaaaa", failed.clone())]), 1_000);
    assert_eq!(tray.seq(), 1, "its one record");
    found(&tray, &[line(12, json!({"draft": "no"}))], 2);
    found(&tray, &[line(13, json!({"draft": "no"}))], 3);
    assert_eq!(
        (moved_at(&dir, &tray), tray.seq()),
        (of_tern(&[(12, 2), (13, 3)]), 3),
        "each takes the count as it is first read, though no record took it"
    );
    found(&tray, &[line(13, json!({"draft": "no"}))], 4);
    assert_eq!(
        (moved_at(&dir, &tray), tray.seq()),
        (of_tern(&[(12, 2), (13, 3)]), 3),
        "one said again as it stood moved at the count it had"
    );
    found(&tray, &[line(12, json!({"draft": "yes"}))], 5);
    assert_eq!(
        (moved_at(&dir, &tray), tray.seq()),
        (of_tern(&[(12, 4), (13, 3)]), 4),
        "and one that moves again takes the count anew"
    );
    // A record that takes the move is numbered by the count, and the
    // unit moved at that same count, not one past it.
    let whole = ("bbbbbb", cell("BBBBBB", &[TERN]));
    tray.stand(&cells(&[("aaaaaa", failed), whole]), 6_000);
    found(&tray, &[line(13, json!({"draft": "yes"}))], 7);
    let told = tray.of("bbbbbb", "BBBBBB", 5, Proof::Alone);
    assert_eq!(
        told[0]["seq"],
        json!(6),
        "the record moved at six: {told:?}"
    );
    assert_eq!(
        (moved_at(&dir, &tray), tray.seq()),
        (of_tern(&[(12, 4), (13, 6)]), 6),
        "and so did the unit"
    );
}

#[test]
fn the_count_a_unit_moved_at_is_taken_up_again_with_what_it_holds() {
    let (dir, tray, _) = taken_up(&json!({"seq": 0, "units": []}));
    tray.stand(&one(&[&format!("{TERN} on=failed")]), 1_000);
    found(&tray, &[line(12, json!({"draft": "no"}))], 2);
    found(&tray, &[line(13, json!({"draft": "no"}))], 3);
    assert_eq!(moved_at(&dir, &tray), of_tern(&[(12, 2), (13, 3)]));
    let (again, why) = Tray::at(Some(&dir.path().join("receptors")));
    assert_eq!((why, again.seq()), (None, 3), "it counts on from three");
    again.stand(&one(&[&format!("{TERN} on=failed")]), 4_000);
    found(&again, &[line(13, json!({"draft": "yes"}))], 5);
    assert_eq!(
        (moved_at(&dir, &again), again.seq()),
        (of_tern(&[(12, 2), (13, 5)]), 5),
        "one that hasn't moved since is still at the count it moved at before the node \
         started again, and one that has is past every count said before"
    );
}

#[test]
fn a_unit_resting_with_no_count_of_its_own_takes_a_new_one() {
    let units = [12, 13, 14, 15, 16].map(|number| rested(number, 1_000));
    // Two at one count, one past the node's, one at none, one that
    // says none and one of a unit not held: only the first is a count
    // of a unit's own.
    let mut counts = serde_json::Map::new();
    for (number, count) in [(12, 4), (13, 4), (14, 10), (15, 0), (17, 5)] {
        counts.insert(format!("{TERN}/{number}"), json!(count));
    }
    let (dir, tray, why) = taken_up(&json!({"seq": 9, "units": units, "moved": counts}));
    assert_eq!(why, None, "the file is a tray's, whatever its counts say");
    assert_eq!(
        (moved_at(&dir, &tray), tray.seq()),
        (
            of_tern(&[(12, 4), (13, 10), (14, 11), (15, 12), (16, 13)]),
            13
        ),
        "each other takes the next count, so no two share one, none is past the node's, \
         and a unit that isn't held has none"
    );
    // One that rested before any count did reads the same way.
    let units = [rested(12, 1_000), rested(13, 1_000)];
    let (dir, tray, _) = taken_up(&json!({"seq": 9, "units": units}));
    assert_eq!(
        (moved_at(&dir, &tray), tray.seq()),
        (of_tern(&[(12, 10), (13, 11)]), 11),
        "a file from before units were counted"
    );
}

#[test]
fn units_said_together_each_take_a_count_of_their_own() {
    let (dir, tray, _) = taken_up(&json!({"seq": 0, "units": []}));
    // A sense of what failed takes no word of a draft, so each moves
    // at the next count.
    tray.stand(&one(&[&format!("{TERN} on=failed")]), 1_000);
    let said = [12, 13, 14].map(|number| line(number, json!({"draft": "no"})));
    found(&tray, &said, 2);
    assert_eq!(
        (moved_at(&dir, &tray), tray.seq()),
        (of_tern(&[(12, 2), (13, 3), (14, 4)]), 4),
        "three said in one saying moved at three counts, in the order they were said"
    );
}

#[test]
fn a_unit_two_records_take_moved_at_the_count_of_the_last() {
    let (dir, tray, _) = taken_up(&json!({"seq": 0, "units": []}));
    let both = [("aaaaaa", "AAAAAA"), ("bbbbbb", "BBBBBB")];
    tray.stand(
        &cells(&both.map(|(kept, at)| (kept, cell(at, &[TERN])))),
        1_000,
    );
    assert_eq!(tray.seq(), 2, "a record each");
    found(&tray, &[line(12, json!({"draft": "no"}))], 2);
    let mut records = both.map(|(kept, at)| tray.of(kept, at, 0, Proof::Alone)[0]["seq"].as_u64());
    records.sort_unstable();
    assert_eq!(
        records,
        [Some(3), Some(4)],
        "each record that took the move did so at a count of its own"
    );
    assert_eq!(
        (moved_at(&dir, &tray), tray.seq()),
        (of_tern(&[(12, 4)]), 4),
        "and the unit moved at the last of them, not the first"
    );
}

#[test]
fn a_move_no_record_took_wakes_no_wait() {
    let tray = tray();
    tray.stand(&one(&[&format!("{TERN} on=failed")]), 1_000);
    let waits = tray.told.subscribe();
    found(&tray, &[line(12, json!({"draft": "no"}))], 2);
    assert_eq!(tray.seq(), 2, "the unit moved, and the count with it");
    assert!(
        !waits.has_changed().expect("the tray stands"),
        "but no record did, so a cell that waits is told nothing"
    );
    let fails = json!({"checks": "failing", "failed": ["build"]});
    found(&tray, &[line(12, fails)], 3);
    assert!(
        waits.has_changed().expect("the tray stands"),
        "a record that moves is a word to it"
    );
}

#[test]
fn counts_that_are_no_map_of_whole_numbers_give_each_unit_a_new_one() {
    let units = [rested(12, 1_000), rested(13, 1_000)];
    let mut odd = serde_json::Map::new();
    odd.insert(format!("{TERN}/12"), json!("4"));
    odd.insert(format!("{TERN}/13"), json!(4.5));
    for moved in [json!([4, 5]), json!("4"), Value::Null, odd.into()] {
        let rested = json!({"seq": 9, "units": units, "moved": moved});
        let (dir, tray, why) = taken_up(&rested);
        assert_eq!(why, None, "{moved}: the file is a tray's still");
        assert_eq!(
            (moved_at(&dir, &tray), tray.seq()),
            (of_tern(&[(12, 10), (13, 11)]), 11),
            "{moved}: what says no whole count of a unit's own says none, so each takes \
             the node's next"
        );
    }
}
