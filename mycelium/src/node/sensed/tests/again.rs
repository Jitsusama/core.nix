//! What a node that starts again takes up of the records the node
//! before it held: each as it stood, so a node's start is no word to
//! a cell, and nothing of one that is another cell's or sense's, or
//! that a move was made past while it waited.

use super::*;

/// Ten minutes, in milliseconds: how long a record that rested waits
/// for its sense to be said again.
const RESTED_FOR: i64 = 10 * 60 * 1000;

/// A tray that rests in a folder of its own, and the folder.
pub(super) fn resting_tray() -> (tempfile::TempDir, Tray) {
    let dir = tempfile::tempdir().expect("a folder");
    let (tray, why) = Tray::at(Some(&dir.path().join("receptors")));
    assert_eq!(why, None, "nothing rested there");
    (dir, tray)
}

/// The tray of a node that starts where `tray` rested, once
/// `planted` has had its way with what rests there.
pub(super) fn started_again(
    dir: &tempfile::TempDir,
    tray: &Tray,
    planted: impl Fn(&mut Value),
) -> Tray {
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
pub(super) fn resting(dir: &tempfile::TempDir, tray: &Tray) -> Vec<Value> {
    tray.rest().expect("it rests");
    let rested = fs::read(dir.path().join("receptors/sensed.json")).expect("read");
    let rested: Value = serde_json::from_slice(&rested).expect("an object");
    rested["records"].as_array().expect("its records").clone()
}

/// The sense these cases say, of change 12's state and checks.
pub(super) fn sense() -> String {
    format!("{TERN}/12 on=state,checks")
}

/// BBBBBB, kept by `bbbbbb`, sensing `said`.
pub(super) fn other(said: &str) -> (&'static str, Cell) {
    ("bbbbbb", cell("BBBBBB", &[said]))
}

/// A tray whose one cell said [`sense`] and was told twice of the
/// change, the second time that its checks moved, and read it; with
/// its folder.
pub(super) fn told_twice() -> (tempfile::TempDir, Tray) {
    let (dir, tray) = resting_tray();
    tray.stand(&one(&[&sense()]), 1_000);
    let opened = json!({"state": "open", "checks": "pending"});
    found(&tray, &[line(12, opened)], 2);
    found(&tray, &[line(12, json!({"checks": "passing"}))], 3);
    assert_eq!(read(&tray, 0).len(), 1, "which its cell read");
    (dir, tray)
}

/// The sense of all of tern's changes, by their state and checks.
pub(super) fn of_all() -> String {
    format!("{TERN} on=state,checks")
}

/// A tray whose one cell said [`of_all`] and whose counts stand
/// apart: the record told of change 12 at 2 and of 13 at 3, where
/// it last moved, and the node at 4 by a move no record took; with
/// its folder.
pub(super) fn told_apart() -> (tempfile::TempDir, Tray) {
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
        "the node counts on by one, as it did where it took the sense newly, so it gives \
         no count sooner than it did, which with the file at the count read is none again"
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
        fence: crate::declared::Kind::Strict,
        untold: None,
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
pub(super) fn told_anew_apart(planted: fn(&mut Value)) -> usize {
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
pub(super) fn padded(want: &str, takes: usize) -> Value {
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

/// The tray of a node that starts where [`told_twice`] rested, the
/// file first changed by `planted`, once it holds the cells of
/// `said`; and the count AAAAAA had read to as it started.
fn started_saying(said: &BTreeMap<String, Cell>, planted: impl Fn(&mut Value)) -> (Tray, u64) {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let again = started_again(&dir, &tray, planted);
    again.stand(said, 61_000);
    (again, count)
}

/// How many records `tray` tells the cell at `address`, kept by
/// `session`, past `count`: one where its sense was newly taken and
/// none where a record was taken up as it stood, whatever the node
/// counted to.
fn told_anew(tray: &Tray, session: &str, address: &str, count: u64) -> usize {
    tray.of(session, address, count, Proof::Alone).len()
}

#[test]
fn a_record_that_rested_is_taken_up_by_no_other_cell_or_sense() {
    let other = cells(&[("aaaaaa", cell("BBBBBB", &[&sense()]))]);
    let (again, count) = started_saying(&other, as_it_rests);
    assert_eq!(
        told_anew(&again, "aaaaaa", "BBBBBB", count),
        1,
        "another cell kept by that session, its want going by that id, is newly taken"
    );
    let narrowed = one(&[&format!("{TERN}/12 on=state")]);
    let (again, count) = started_saying(&narrowed, as_it_rests);
    assert_eq!(
        told_anew(&again, "aaaaaa", "AAAAAA", count),
        1,
        "and so is another sense of that cell"
    );
    let kept_by_another = cells(&[("bbbbbb", cell("AAAAAA", &[&sense()]))]);
    let (again, count) = started_saying(&kept_by_another, as_it_rests);
    assert_eq!(
        told_anew(&again, "bbbbbb", "AAAAAA", count),
        1,
        "and that cell kept by another session"
    );
}

#[test]
fn a_record_no_sense_takes_up_in_ten_minutes_is_let_go() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let again = started_again(&dir, &tray, as_it_rests);
    again.stand(&BTreeMap::new(), 61_000);
    again.stand(&one(&[&sense()]), 61_000 + RESTED_FOR);
    assert_eq!(
        read(&again, count).len(),
        1,
        "a sense said ten minutes after the node's first gathering is newly taken"
    );
}

#[test]
fn a_start_renews_no_records_ten_minutes() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let second = started_again(&dir, &tray, as_it_rests);
    second.stand(&BTreeMap::new(), 61_000);
    let third = started_again(&dir, &second, as_it_rests);
    third.stand(&BTreeMap::new(), 400_000);
    third.stand(&one(&[&sense()]), 61_000 + RESTED_FOR);
    assert_eq!(
        read(&third, count).len(),
        1,
        "ten minutes after the first node that left it untaken gathered, whichever node \
         holds it then, the sense is newly taken"
    );
}

#[test]
fn a_record_left_untaken_after_now_is_let_go() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let again = started_again(&dir, &tray, as_it_rests);
    again.stand(&BTreeMap::new(), 61_000);
    // A clock set back says the record was first left after now,
    // which keeps it no longer than being left now would.
    again.stand(&one(&[&sense()]), 60_000);
    assert_eq!(read(&again, count).len(), 1, "its sense is newly taken");
}

#[test]
fn a_move_made_while_a_record_waited_its_turn_is_told_its_cell() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let again = started_again(&dir, &tray, as_it_rests);
    // Another cell's sense of the change is taken first and holds
    // it, so what a receptor says of it moves it before AAAAAA's
    // turn comes.
    let beside = other(&sense());
    again.stand(&cells(std::slice::from_ref(&beside)), 61_000);
    let merged = found(&again, &[line(12, json!({"state": "merged"}))], 62);
    assert_eq!(merged.moved, 1);
    again.stand(
        &cells(&[beside, ("aaaaaa", cell("AAAAAA", &[&sense()]))]),
        63_000,
    );
    let told = read(&again, count);
    assert_eq!(
        told.len(),
        1,
        "a cell that read all it was told is told again: {told:?}"
    );
    assert_eq!(
        (&told[0]["state"], &told[0]["told"][0]["fields"]["state"]),
        (&json!("ended"), &json!("merged")),
        "how the change stands now, which its record was never told: {told:?}"
    );
}

#[test]
fn a_change_first_said_while_a_record_waited_its_turn_is_told_its_cell() {
    let (dir, tray) = told_apart();
    let count = tray.seq();
    let again = started_again(&dir, &tray, as_it_rests);
    let beside = other(&format!("{TERN}/14"));
    again.stand(&cells(std::slice::from_ref(&beside)), 61_000);
    let opened = found(&again, &[line(14, json!({"state": "open"}))], 62);
    assert_eq!(opened.moved, 1);
    again.stand(
        &cells(&[beside, ("aaaaaa", cell("AAAAAA", &[&of_all()]))]),
        63_000,
    );
    let told = read(&again, count);
    let new = json!(format!("{TERN}/14"));
    let tells = |record: &Value| {
        let told = record["told"].as_array();
        told.is_some_and(|told| told.iter().any(|one| one["unit"] == new))
    };
    assert!(
        told.iter().any(tells),
        "a change its sense holds that no record of it was told of: {told:?}"
    );
}

/// AAAAAA refused its one sense, `why` and as any reader may be told.
pub(super) fn refusing(why: &str, named: Option<&str>) -> BTreeMap<String, Cell> {
    let refused = Refused {
        id: "sense@1".to_owned(),
        why: why.to_owned(),
        named: named.map(str::to_owned),
    };
    let cell = Cell {
        address: "AAAAAA".to_owned(),
        taken: Vec::new(),
        refused: vec![refused],
        unshown: Vec::new(),
        fence: crate::declared::Kind::Strict,
        untold: None,
    };
    cells(&[("aaaaaa", cell)])
}

#[test]
fn a_refusal_that_rested_stands_for_no_other_refusal_and_no_sense() {
    let shut = "no row of the table opens it";
    let said_again = |first: &BTreeMap<String, Cell>, then: &BTreeMap<String, Cell>| {
        let (dir, tray) = resting_tray();
        tray.stand(first, 1_000);
        let count = tray.seq();
        let again = started_again(&dir, &tray, as_it_rests);
        again.stand(then, 61_000);
        (read(&again, count).len(), again.seq() - count)
    };
    let told_anew = (1, 1);
    assert_eq!(
        said_again(&refusing(shut, None), &refusing("it names no unit", None)),
        told_anew,
        "refused for another reason, its cell is told so"
    );
    assert_eq!(
        said_again(
            &refusing(shut, None),
            &refusing(shut, Some("a row is shut"))
        ),
        told_anew,
        "and where any reader is told another thing of it"
    );
    assert_eq!(
        said_again(&refusing(shut, None), &one(&[&sense()])),
        told_anew,
        "a sense refused before the start and taken after it is newly taken"
    );
    assert_eq!(
        said_again(&one(&[&sense()]), &refusing(shut, None)),
        told_anew,
        "and one taken before it and refused after is newly refused"
    );
}

#[test]
fn a_record_past_the_most_that_rest_is_newly_taken() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let again = started_again(&dir, &tray, |rested| {
        let own = rested.get("records").and_then(Value::as_array);
        let own = own.cloned().unwrap_or_default();
        let before = (0..4096).map(|at| padded(&format!("w{at}"), 0));
        rested["records"] = before.chain(own).collect();
    });
    again.stand(&one(&[&sense()]), 61_000);
    assert_eq!(
        read(&again, count).len(),
        1,
        "a node reads the first 4,096 records of a file and no more"
    );
}

#[test]
fn a_start_from_a_file_one_move_behind_counts_on_past_what_its_one_cell_read() {
    let (dir, tray) = told_twice();
    tray.rest().expect("it rests");
    let file = dir.path().join("receptors/sensed.json");
    let behind = fs::read(&file).expect("read");
    // The node tells one more move, which its cell reads, and is
    // stopped before that move rests.
    found(&tray, &[line(12, json!({"checks": "failing"}))], 4);
    let read_to = tray.seq();
    assert_eq!(read(&tray, read_to - 1).len(), 1, "the cell read the move");
    fs::write(&file, behind).expect("written");
    let (again, why) = Tray::at(Some(&dir.path().join("receptors")));
    assert_eq!(why, None, "what rested is a tray's");
    again.stand(&one(&[&sense()]), 61_000);
    let merged = found(&again, &[line(12, json!({"state": "merged"}))], 62);
    assert_eq!(merged.moved, 1);
    let told = read(&again, read_to);
    assert_eq!(
        told.len(),
        1,
        "the start counted on, so the next move is past the count its cell read to: {told:?}"
    );
}

#[test]
fn a_move_made_while_a_record_waited_through_a_second_start_is_told_its_cell() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let second = started_again(&dir, &tray, as_it_rests);
    let beside = other(&sense());
    second.stand(&cells(std::slice::from_ref(&beside)), 61_000);
    let merged = found(&second, &[line(12, json!({"state": "merged"}))], 62);
    assert_eq!(merged.moved, 1);
    // The node starts once more before AAAAAA's turn comes, so its
    // record rests a second time, by a node past the move.
    let third = started_again(&dir, &second, as_it_rests);
    third.stand(
        &cells(&[beside, ("aaaaaa", cell("AAAAAA", &[&sense()]))]),
        63_000,
    );
    let told = read(&third, count);
    assert_eq!(
        told.len(),
        1,
        "a record that waits keeps the count of the node that held it, so a move made \
         past that is told whichever node takes the sense: {told:?}"
    );
    assert_eq!(
        (&told[0]["state"], &told[0]["told"][0]["fields"]["state"]),
        (&json!("ended"), &json!("merged")),
        "{told:?}"
    );
}

#[test]
fn a_change_that_ended_before_a_start_reads_as_ended_after_it() {
    let (dir, tray) = told_twice();
    found(&tray, &[line(12, json!({"state": "merged"}))], 4);
    assert_eq!(read(&tray, 0)[0]["state"], "ended");
    let again = started_again(&dir, &tray, as_it_rests);
    again.stand(&one(&[&sense()]), 61_000);
    let told = read(&again, 0);
    assert_eq!(
        (&told[0]["state"], &told[0]["told"][0]["fields"]["state"]),
        (&json!("ended"), &json!("merged")),
        "a cell that reads from nought reads it as it ended: {told:?}"
    );
}

#[test]
fn a_move_of_a_field_a_sense_isnt_on_made_while_its_record_waited_tells_its_cell() {
    let (dir, tray) = told_twice();
    let count = tray.seq();
    let again = started_again(&dir, &tray, as_it_rests);
    let beside = other(&sense());
    again.stand(&cells(std::slice::from_ref(&beside)), 61_000);
    // Which unit moved is known and which field isn't, so a move
    // the sense takes no word of errs toward telling.
    let commented = found(&again, &[line(12, json!({"comments": 5}))], 62);
    assert_eq!(commented.moved, 1);
    again.stand(
        &cells(&[beside, ("aaaaaa", cell("AAAAAA", &[&sense()]))]),
        63_000,
    );
    let told = read(&again, count);
    assert_eq!(
        told.len(),
        1,
        "its sense is newly taken and its cell told how the change stands: {told:?}"
    );
}
