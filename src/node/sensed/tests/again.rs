//! What a node that starts again takes up of the records the node
//! before it held: each as it stood, so a node's start is no word to
//! a cell, and nothing of one that is another cell's or sense's, or
//! that a move was made past while it waited.

use super::*;

/// Ten minutes, in milliseconds: how long a record that rested waits
/// for its sense to be said again.
const RESTED_FOR: i64 = 10 * 60 * 1000;

/// A tray that rests in a folder of its own, and the folder.
fn resting_tray() -> (tempfile::TempDir, Tray) {
    let dir = tempfile::tempdir().expect("a folder");
    let (tray, why) = Tray::at(Some(&dir.path().join("receptors")));
    assert_eq!(why, None, "nothing rested there");
    (dir, tray)
}

/// The tray of a node that starts where `tray` rested, once
/// `planted` has had its way with what rests there.
fn started_again(dir: &tempfile::TempDir, tray: &Tray, planted: impl Fn(&mut Value)) -> Tray {
    tray.rest().expect("it rests");
    let file = dir.path().join("receptors/sensed.json");
    let rested = fs::read(&file).expect("read");
    let mut rested: Value = serde_json::from_slice(&rested).expect("an object");
    planted(&mut rested);
    fs::write(&file, rested.to_string()).expect("written");
    let (again, why) = Tray::at(Some(&dir.path().join("receptors")));
    assert_eq!(why, None, "what rested is a tray's");
    again
}

/// What rests as it is.
fn as_it_rests(_: &mut Value) {}

/// The records that rest in the file of `dir`, once `tray` has been
/// put to rest there.
fn resting(dir: &tempfile::TempDir, tray: &Tray) -> Vec<Value> {
    tray.rest().expect("it rests");
    let rested = fs::read(dir.path().join("receptors/sensed.json")).expect("read");
    let rested: Value = serde_json::from_slice(&rested).expect("an object");
    rested["records"].as_array().expect("its records").clone()
}

/// The sense these cases say, of change 12's state and checks.
fn sense() -> String {
    format!("{TERN}/12 on=state,checks")
}

/// BBBBBB, kept by `bbbbbb`, sensing `said`.
fn other(said: &str) -> (&'static str, Cell) {
    ("bbbbbb", cell("BBBBBB", &[said]))
}

/// A tray whose one cell said [`sense`] and was told twice of the
/// change, the second time that its checks moved; with its folder.
fn told_twice() -> (tempfile::TempDir, Tray) {
    let (dir, tray) = resting_tray();
    tray.stand(&one(&[&sense()]), 1_000);
    let opened = json!({"state": "open", "checks": "pending"});
    found(&tray, &[line(12, opened)], 2);
    found(&tray, &[line(12, json!({"checks": "passing"}))], 3);
    (dir, tray)
}

/// The sense of all of tern's changes, by their state and checks.
fn of_all() -> String {
    format!("{TERN} on=state,checks")
}

/// A tray whose one cell said [`of_all`] and whose counts stand
/// apart: the record told of change 12 at 2 and of 13 at 3, where
/// it last moved, and the node at 4 by a move no record took; with
/// its folder.
fn told_apart() -> (tempfile::TempDir, Tray) {
    let (dir, tray) = resting_tray();
    tray.stand(&one(&[&of_all()]), 1_000);
    found(&tray, &[line(12, json!({"state": "open"}))], 2);
    found(&tray, &[line(13, json!({"state": "open"}))], 3);
    found(&tray, &[line(12, json!({"comments": 4}))], 4);
    let told = read(&tray, 0);
    assert_eq!(
        (&told[0]["seq"], tray.seq()),
        (&json!(3), 4),
        "the record's count stands apart from the node's: {told:?}"
    );
    let counts = (&told[0]["told"][0]["seq"], &told[0]["told"][1]["seq"]);
    assert_eq!(counts, (&json!(2), &json!(3)), "and from a unit's");
    (dir, tray)
}

#[test]
fn a_node_that_starts_again_tells_a_cell_nothing_it_was_told_before() {
    let (dir, tray) = told_twice();
    let told = read(&tray, 0);
    assert_eq!(told[0]["told"][0]["changed"], json!(["checks"]), "{told:?}");
    let count = tray.seq();

    let again = started_again(&dir, &tray, as_it_rests);
    again.stand(&one(&[&sense()]), 61_000);
    assert_eq!(
        read(&again, 0),
        told,
        "the record stands as it stood: at its count, told of the change when it was and \
         what moved then"
    );
    assert_eq!(
        read(&again, count),
        [json!(null); 0],
        "so a cell that read it, woken to look, reads nothing"
    );
    assert_eq!(
        again.seq(),
        count + 1,
        "the node counts on by one, as it did where it took the sense newly, so no count \
         it may have given before it stopped is given to a later move"
    );
    // What moved while no node ran is told as what moved, once a
    // receptor says it.
    let merged = found(&again, &[line(12, json!({"state": "merged"}))], 62);
    assert_eq!(merged.moved, 1);
    let since = read(&again, count);
    assert_eq!(
        (&since[0]["state"], &since[0]["told"][0]["changed"]),
        (&json!("ended"), &json!(["state"])),
        "{since:?}"
    );
}

#[test]
fn a_refusal_taken_up_again_is_no_word_to_its_cell() {
    let (dir, tray) = resting_tray();
    let refused = Refused {
        id: "sense@1".to_owned(),
        why: "no row of the table opens it".to_owned(),
        named: None,
    };
    let cell = Cell {
        address: "AAAAAA".to_owned(),
        taken: Vec::new(),
        refused: vec![refused],
        unshown: Vec::new(),
    };
    let refusing = cells(&[("aaaaaa", cell)]);
    tray.stand(&refusing, 1_000);
    let said = read(&tray, 0);
    assert_eq!(said[0]["state"], "refused", "{said:?}");

    let again = started_again(&dir, &tray, as_it_rests);
    again.stand(&refusing, 61_000);
    assert_eq!(read(&again, 0), said, "it stands as it stood");
    assert_eq!(
        (read(&again, 1), again.seq()),
        (Vec::new(), 2),
        "refused at the count it was, the node counting on by one"
    );
}

#[test]
fn a_record_taken_up_again_is_told_what_its_change_holds_now() {
    let (dir, tray) = told_twice();
    // No word to a sense of state and checks, so the record stands
    // where it stood while the change moves on.
    found(&tray, &[line(12, json!({"comments": 4}))], 4);
    let told = read(&tray, 0);
    assert_eq!(
        told[0]["told"][0]["fields"].get("comments"),
        None,
        "{told:?}"
    );
    let (record, count) = (told[0]["seq"].clone(), tray.seq());

    let again = started_again(&dir, &tray, as_it_rests);
    again.stand(&one(&[&sense()]), 61_000);
    let stood = read(&again, 0);
    assert_eq!(
        (&stood[0]["seq"], again.seq()),
        (&record, count + 1),
        "it moved at no count, though the node counted on"
    );
    assert_eq!(
        (&stood[0]["told"][0]["at"], &stood[0]["told"][0]["changed"]),
        (&told[0]["told"][0]["at"], &told[0]["told"][0]["changed"]),
        "told when it was, of what moved then"
    );
    assert_eq!(
        stood[0]["told"][0]["fields"],
        json!({"state": "open", "checks": "passing", "comments": "4"}),
        "with what the change rests as holding, which no cell's record rests"
    );
}

#[test]
fn a_record_that_went_rests_no_longer() {
    let (dir, tray) = told_twice();
    tray.rest().expect("it rests");
    tray.stand(&BTreeMap::new(), 4_000);
    assert!(
        tray.unrested(),
        "a sense no longer said leaves what rests of its record to be written away"
    );
    let count = tray.seq();
    let again = started_again(&dir, &tray, as_it_rests);
    again.stand(&one(&[&sense()]), 61_000);
    assert_eq!(
        read(&again, count).len(),
        1,
        "said again after the node started, it is newly taken and its cell told"
    );
}

#[test]
fn a_sense_said_again_within_ten_minutes_takes_its_record_up() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let again = started_again(&dir, &tray, as_it_rests);
    // Senses wait their turn to be taken, so a first gathering may
    // hold none of a cell's.
    again.stand(&BTreeMap::new(), 61_000);
    again.stand(&one(&[&sense()]), 61_000 + RESTED_FOR - 1);
    assert_eq!(
        (read(&again, count), again.seq()),
        (Vec::new(), count + 1),
        "a record waits for its sense as long as senses wait their turn"
    );
}

#[test]
fn a_move_of_what_a_sense_isnt_of_leaves_its_record_to_be_taken_up() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let again = started_again(&dir, &tray, as_it_rests);
    // Another cell's sense is taken first, of another change, and
    // that change moves before AAAAAA's turn comes.
    let beside = other(&format!("{TERN}/13"));
    again.stand(&cells(std::slice::from_ref(&beside)), 61_000);
    let opened = found(&again, &[line(13, json!({"state": "open"}))], 62);
    assert_eq!((opened.moved, again.seq()), (1, count + 2));
    again.stand(
        &cells(&[beside, ("aaaaaa", cell("AAAAAA", &[&sense()]))]),
        63_000,
    );
    assert_eq!(
        read(&again, count),
        [json!(null); 0],
        "a move its sense holds nothing of is no reason to tell a cell again"
    );
    assert_eq!(
        read(&again, 0)[0]["seq"],
        json!(count),
        "it stands as it stood"
    );
}

#[test]
fn a_record_no_sense_took_up_rests_on_through_the_next_start() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let second = started_again(&dir, &tray, as_it_rests);
    // Another cell's sense, of another change, is newly taken, so
    // this node counts past the one that rested the record.
    let beside = other(&format!("{TERN}/13"));
    second.stand(&cells(std::slice::from_ref(&beside)), 61_000);
    assert_eq!(second.seq(), count + 1, "the node counted on");
    let rests = resting(&dir, &second);
    let waiting: Vec<&Value> = rests
        .iter()
        .filter(|one| one["session"] == "aaaaaa")
        .collect();
    assert_eq!(waiting.len(), 1, "it rests on while it waits: {rests:?}");
    assert_eq!(
        (&waiting[0]["untaken"], &waiting[0]["as"]),
        (&json!(61_000), &json!(count)),
        "with when it was first left untaken, and the count the node that held it had \
         reached, not the count of the node it waits in"
    );
    let third = started_again(&dir, &second, as_it_rests);
    third.stand(&one(&[&sense()]), 61_000 + RESTED_FOR - 1);
    assert_eq!(
        (read(&third, count), third.seq()),
        (Vec::new(), count + 2),
        "the node after takes it up as it stood, within the ten minutes it had"
    );
}

#[test]
fn a_record_let_go_untaken_leaves_the_file_it_rested_in() {
    let (dir, tray) = told_twice();
    let again = started_again(&dir, &tray, as_it_rests);
    again.stand(&BTreeMap::new(), 61_000);
    assert_eq!(resting(&dir, &again).len(), 1, "it rests on while it waits");
    again.stand(&BTreeMap::new(), 61_000 + RESTED_FOR);
    assert!(again.unrested(), "one let go is yet to be written away");
    assert_eq!(
        resting(&dir, &again),
        [json!(null); 0],
        "and rests no longer once ten minutes passed"
    );
}

/// How many records AAAAAA, having read all it was told, is told of
/// once it says [`of_all`] again to a node that starts where
/// [`told_apart`] rested, the one record that rests first changed by
/// `planted`: none where its record is taken up, one where its sense
/// is newly taken.
fn told_anew_apart(planted: fn(&mut Value)) -> usize {
    let (dir, tray) = told_apart();
    let count = tray.seq();
    let again = started_again(&dir, &tray, |rested| {
        let record = rested.get_mut("records").and_then(|all| all.get_mut(0));
        planted(record.expect("a record rests"));
    });
    again.stand(&one(&[&of_all()]), 61_000);
    read(&again, count).len()
}

#[test]
fn a_record_planted_as_no_node_rests_one_is_newly_taken() {
    type Planted = (&'static str, fn(&mut Value));
    let told = told_anew_apart(as_it_rests);
    assert_eq!(told, 0, "as it rests, the record is taken up");
    let planted: [Planted; 12] = [
        ("a count past the node's", |record| {
            record["seq"] = json!(99);
        }),
        ("no count", |record| {
            record["seq"] = json!("3");
        }),
        ("a count of none", |record| {
            record["seq"] = json!(0);
        }),
        ("a unit told past the node's count", |record| {
            record["told"][0]["seq"] = json!(99);
        }),
        (
            "a unit told past the record's count, at one the node reached",
            |record| {
                record["told"][0]["seq"] = json!(4);
            },
        ),
        ("a time that is none", |record| {
            record["told"][0]["at"] = json!("yesterday");
        }),
        ("a time not to the second", |record| {
            record["told"][0]["at"] = json!("1970-01-01T00:00:02.5Z");
        }),
        ("a field moved that the change doesn't hold", |record| {
            record["told"][0]["changed"] = json!(["title"]);
        }),
        ("a unit the sense isn't of", |record| {
            record["told"][0]["unit"] = json!("changes/git.example/jsama/skiff/3");
        }),
        (
            "a node that had reached less than the record's count",
            |record| {
                record["as"] = json!(2);
            },
        ),
        ("a node that had reached past this node's count", |record| {
            record["as"] = json!(99);
        }),
        ("no count its node had reached", |record| {
            record["as"] = json!(null);
        }),
    ];
    for (what, plant) in planted {
        assert_eq!(
            told_anew_apart(plant),
            1,
            "{what}: the sense is newly taken"
        );
    }
}

/// A record no node rested, going by `want`, its text padded to
/// about `takes` bytes.
fn padded(want: &str, takes: usize) -> Value {
    json!({
        "session": "000000",
        "want": want,
        "ours": "",
        "seq": 1,
        "as": 1,
        "told": [],
        "pad": "x".repeat(takes),
    })
}

#[test]
fn a_record_that_doesnt_fit_keeps_none_after_it_from_resting() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    // More than rests at once, each within what one record takes,
    // and one past that; all sort before the cell's own.
    let second = started_again(&dir, &tray, |rested| {
        let records = rested["records"].as_array_mut().expect("its records");
        records.extend((0..70).map(|at| padded(&format!("w{at:02}"), 63_000)));
        records.push(padded("long", 70_000));
    });
    second.stand(&BTreeMap::new(), 61_000);
    let rests = resting(&dir, &second);
    let wants: Vec<&str> = rests
        .iter()
        .filter_map(|one| one["want"].as_str())
        .collect();
    assert!(
        (60..70).contains(&wants.len()) && !wants.contains(&"w69"),
        "what the records take is bounded, so some are passed over: {wants:?}"
    );
    assert!(
        !wants.contains(&"long"),
        "one past a record's most never rests"
    );
    assert_eq!(
        wants.last(),
        Some(&"sense@1"),
        "and one that fits rests though those before it didn't"
    );
    let third = started_again(&dir, &second, as_it_rests);
    third.stand(&one(&[&sense()]), 62_000);
    assert_eq!(
        (read(&third, count), third.seq()),
        (Vec::new(), count + 1),
        "so it is taken up as it stood"
    );
}
