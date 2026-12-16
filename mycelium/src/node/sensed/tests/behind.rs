//! What a count covers past a node's start and what it doesn't: how
//! far the node counts on and when, what a cell that asks on after
//! the count it read to isn't told where the file rested behind that
//! count, and that one reading from nought and holding each record
//! whole reads it, where count and time alone tell it nothing. And
//! the bounds a record is held to as it is read and as it rests.

use super::again::{
    of_all, other, padded, refusing, resting, resting_tray, sense, started_again, told_anew_apart,
    told_apart, told_twice,
};
use super::*;

/// Ten minutes, in milliseconds: how long a record that rested waits
/// for its sense to be said again.
const RESTED_FOR: i64 = 10 * 60 * 1000;

/// The most a record takes, in bytes.
const RECORD_TAKES: usize = 64 << 10;

/// What rests in `dir` now, to be put back once more was told.
fn rested_now(dir: &tempfile::TempDir, tray: &Tray) -> Vec<u8> {
    tray.rest().expect("it rests");
    fs::read(dir.path().join("receptors/sensed.json")).expect("read")
}

/// What BBBBBB's records say after the count `after`, to a reader
/// that has what it is shown, as [`read`] is.
fn of_other(tray: &Tray, after: u64) -> Vec<Value> {
    let shown = tray.of("bbbbbb", "BBBBBB", after, Proof::Alone);
    let on = tray.of("bbbbbb", "BBBBBB", tray.seq(), Proof::Alone);
    assert_eq!(on, [json!(null); 0], "nothing is past the node's count");
    shown
}

/// The tray of a node that starts in `dir` with `behind` resting
/// there, as one does whose last moves never rested.
fn started_behind(dir: &tempfile::TempDir, behind: &[u8]) -> Tray {
    fs::write(dir.path().join("receptors/sensed.json"), behind).expect("written");
    let (again, why) = Tray::at(Some(&dir.path().join("receptors")));
    assert_eq!(why, None, "what rested is a tray's");
    again
}

#[test]
fn a_start_counts_on_once_for_each_record_it_takes_up() {
    let (dir, tray) = resting_tray();
    let both = cells(&[("aaaaaa", cell("AAAAAA", &[&sense()])), other(&sense())]);
    tray.stand(&both, 1_000);
    found(&tray, &[line(12, json!({"state": "open"}))], 2);
    let rested = [read(&tray, 0), of_other(&tray, 0)].map(|told| told[0]["seq"].clone());
    let behind = rested_now(&dir, &tray);
    let count = tray.seq();
    // One move more is told both cells, each at a count of its own,
    // and the node is stopped before it rests.
    found(&tray, &[line(12, json!({"checks": "failing"}))], 3);
    let read_to = tray.seq();
    assert_eq!(read_to, count + 2, "a count for each record");
    let again = started_behind(&dir, &behind);
    again.stand(&both, 61_000);
    let taken = [read(&again, 0), of_other(&again, 0)].map(|told| told[0]["seq"].clone());
    assert_eq!(
        taken, rested,
        "each record is taken up at the count it rested at, where one newly taken \
         would stand past the node's"
    );
    assert_eq!(
        again.seq(),
        read_to,
        "two records taken up in one gathering count the node on by two, not by one"
    );
    found(&again, &[line(12, json!({"state": "merged"}))], 62);
    let told = (read(&again, read_to).len(), of_other(&again, read_to).len());
    assert_eq!(
        told,
        (1, 1),
        "so with every record taken up before it, the next move is past the count \
         either cell read to"
    );
}

// The node counts on as each sense is said, not as it begins. A
// move told two records took two counts, so with one of the two
// said again before the next move, that move takes a count the
// cell read to though the file is one move behind.
#[test]
fn a_start_that_takes_one_of_two_records_up_before_a_move_gives_a_count_again() {
    let (dir, tray) = resting_tray();
    let both = cells(&[("aaaaaa", cell("AAAAAA", &[&sense()])), other(&sense())]);
    tray.stand(&both, 1_000);
    found(&tray, &[line(12, json!({"state": "open"}))], 2);
    let behind = rested_now(&dir, &tray);
    let count = tray.seq();
    found(&tray, &[line(12, json!({"checks": "failing"}))], 3);
    let read_to = tray.seq();
    let held = of_other(&tray, 0);
    let first = read(&tray, 0)[0]["seq"].as_u64().expect("a count");
    assert_eq!(
        (first, &held[0]["seq"]),
        (count + 1, &json!(read_to)),
        "the one move, one file write behind, took a count for each cell"
    );
    let again = started_behind(&dir, &behind);
    again.stand(&cells(&[other(&sense())]), 61_000);
    assert_eq!(again.seq(), count + 1, "counted on by the one sense said");
    found(&again, &[line(12, json!({"state": "merged"}))], 62);
    assert_eq!(
        (again.seq(), of_other(&again, read_to)),
        (read_to, vec![]),
        "the move takes the count the cell read to, so asking on tells it nothing"
    );
    let stands = of_other(&again, 0);
    assert_eq!(
        (&stands[0]["seq"], &stands[0]["told"][0]["fields"]["state"]),
        (&held[0]["seq"], &json!("merged")),
        "read from nought, the record holds the move at the count read before: {stands:?}"
    );
    // The other cell's sense is said a gathering later, and its
    // record, behind what its change moved at, is told past any
    // count it read.
    again.stand(&both, 63_000);
    let late = read(&again, first);
    assert_eq!(late.len(), 1, "the cell said later is told: {late:?}");
    assert_eq!(late[0]["told"][0]["fields"]["state"], "merged");
}

#[test]
fn a_start_from_a_file_two_moves_behind_gives_a_count_again_which_a_read_from_nought_tells() {
    let (dir, tray) = told_twice();
    let behind = rested_now(&dir, &tray);
    // Two moves more are told and read, and neither rests.
    found(&tray, &[line(12, json!({"checks": "failing"}))], 4);
    found(&tray, &[line(12, json!({"checks": "pending"}))], 5);
    let read_to = tray.seq();
    let last = read(&tray, 0);
    assert_eq!(last[0]["seq"], json!(read_to), "the cell read both");
    let again = started_behind(&dir, &behind);
    // The clock is where it was: a start within the second, or a
    // clock set back, tells the next move at the second of the last.
    again.stand(&one(&[&sense()]), 5_000);
    assert_eq!(
        read(&again, read_to).len(),
        1,
        "asked before the next move, the node's count is below the one the cell read \
         to, so it is answered its record whole"
    );
    let merged = found(&again, &[line(12, json!({"state": "merged"}))], 5);
    assert_eq!(merged.moved, 1);
    assert_eq!(
        (again.seq(), read(&again, read_to)),
        (read_to, vec![]),
        "the start counts on by one for its one sense, so the move takes the count the \
         cell read to, and asking on after that count tells it nothing"
    );
    let stands = read(&again, 0);
    assert_eq!(
        stands[0]["told"][0]["fields"]["state"], "merged",
        "read from nought, the record holds the move: {stands:?}"
    );
    assert_eq!(
        (&stands[0]["seq"], &stands[0]["told"][0]["at"]),
        (&last[0]["seq"], &last[0]["told"][0]["at"]),
        "at the count and the second of the move last read, so neither tells a reader \
         the two apart and only the record held whole does: {stands:?}"
    );
    assert_eq!(last[0]["told"][0]["fields"]["state"], "open");
}

// A record that tells no unit shows a count and no time. Taken at
// a count that never rested and refused at that count by the node
// that began again where another cell's record rested, it reads
// otherwise only as a whole: it tells no unit, and asking on after
// the count read tells nothing.
#[test]
fn a_sense_refused_at_the_count_it_was_taken_at_differs_only_as_a_whole_record() {
    let (dir, tray) = resting_tray();
    tray.stand(&cells(&[other(&sense())]), 1_000);
    let behind = rested_now(&dir, &tray);
    let both = cells(&[("aaaaaa", cell("AAAAAA", &[&sense()])), other(&sense())]);
    tray.stand(&both, 2_000);
    let held = read(&tray, 0);
    let read_to = held[0]["seq"].as_u64().expect("a count");
    let again = started_behind(&dir, &behind);
    let mut said = refusing("no row of the table opens it", None);
    said.extend(cells(&[other(&sense())]));
    again.stand(&said, 61_000);
    let stands = read(&again, 0);
    assert_eq!(
        (&stands[0]["seq"], &stands[0]["told"]),
        (&json!(read_to), &json!([])),
        "the count read before, and no unit told: {stands:?}"
    );
    assert_eq!(held[0]["told"], json!([]), "as none was told before");
    assert!(
        !stands[0].to_string().contains("\"at\":"),
        "so the record shows no time to hold against the one read: {stands:?}"
    );
    assert_eq!(
        (&held[0]["state"], &stands[0]["state"]),
        (&json!("taken"), &json!("refused")),
        "what moved is said by how the record stands alone"
    );
    assert_eq!(
        (again.seq(), read(&again, read_to)),
        (read_to + 1, vec![]),
        "asking on after the count it read to, the cell is told nothing"
    );
}

#[test]
fn a_cell_that_reads_from_nought_after_a_start_reads_what_a_lost_move_came_back_to() {
    let (dir, tray) = told_twice();
    let behind = rested_now(&dir, &tray);
    // A move is told and read, never rests, and is taken back while
    // no node runs.
    found(&tray, &[line(12, json!({"checks": "failing"}))], 4);
    let lost = read(&tray, 0);
    assert_eq!(lost[0]["told"][0]["fields"]["checks"], "failing");
    let again = started_behind(&dir, &behind);
    again.stand(&one(&[&sense()]), 61_000);
    let passing = found(&again, &[line(12, json!({"checks": "passing"}))], 62);
    assert_eq!(passing.same, 1, "what the file holds is what is said");
    let read_to = lost[0]["seq"].as_u64().expect("a count");
    assert_eq!(
        read(&again, read_to),
        [json!(null); 0],
        "asking on after the count it read to, the cell is told nothing"
    );
    // No count tells that cell, so it is by reading from nought, as
    // a reader that is to miss no move does, that it learns.
    let stands = read(&again, 0);
    assert_eq!(
        stands[0]["told"][0]["fields"]["checks"], "passing",
        "the record reads as the change stands: {stands:?}"
    );
    assert_eq!(
        stands[0]["seq"],
        json!(read_to - 1),
        "taken up at the count it rested at, one below the lost move's, where one \
         newly taken would stand past it: {stands:?}"
    );
    // Asking on, the cell learns of it only as the change next moves.
    found(&again, &[line(12, json!({"state": "merged"}))], 63);
    let next = read(&again, read_to);
    assert_eq!(next.len(), 1, "the next move is past the count: {next:?}");
    assert_eq!(next[0]["told"][0]["fields"]["checks"], "passing");
}

#[test]
fn a_record_that_counts_past_its_node_hands_its_cell_no_such_count() {
    let (dir, tray) = told_apart();
    let count = tray.seq();
    // Its own node had reached as far, so what refuses it is this
    // node's count and nothing of the record's own.
    let again = started_again(&dir, &tray, |rested| {
        rested["records"][0]["seq"] = json!(99);
        rested["records"][0]["as"] = json!(99);
    });
    again.stand(&one(&[&of_all()]), 61_000);
    let told = read(&again, 0);
    assert_eq!(
        told[0]["seq"],
        json!(count + 1),
        "its sense is newly taken at the node's next count, so its cell is handed no \
         count past the node's, which every later read would take as nought: {told:?}"
    );
    // Its own node as it rested, and the record's count alone past
    // it: what refuses it is the record's own count. Told afresh,
    // since what the first planted rests on where nothing moved.
    let (dir, tray) = told_apart();
    let count = tray.seq();
    let again = started_again(&dir, &tray, |rested| {
        let reached = rested["records"][0]["as"].as_u64();
        assert!(
            reached.is_some_and(|reached| reached <= count),
            "its node rested within this one's count: {reached:?}"
        );
        rested["records"][0]["seq"] = json!(99);
    });
    again.stand(&one(&[&of_all()]), 61_000);
    let told = read(&again, 0);
    assert_eq!(
        told[0]["seq"],
        json!(count + 1),
        "a count past what its own node had reached is handed on no more: {told:?}"
    );
}

#[test]
fn a_record_planted_in_a_shape_no_node_rests_is_newly_taken() {
    type Planted = (&'static str, fn(&mut Value));
    let told = told_anew_apart(|record| {
        record["pad"] = json!("x".repeat(100));
    });
    assert_eq!(told, 0, "a word more than a node rests keeps none from it");
    let planted: [Planted; 4] = [
        ("more than a record takes", |record| {
            record["pad"] = json!("x".repeat(70_000));
        }),
        ("told what is no list", |record| {
            record["told"] = json!("all of it");
        }),
        ("a field moved that is no name", |record| {
            record["told"][0]["changed"] = json!([7]);
        }),
        (
            "a whole second not written as a node writes one",
            |record| {
                record["told"][0]["at"] = json!("1970-01-01T00:00:02+00:00");
            },
        ),
    ];
    let written: [jiff::Timestamp; 2] =
        ["1970-01-01T00:00:02+00:00", "1970-01-01T00:00:02Z"].map(|at| at.parse().expect("a time"));
    assert_eq!(written[0], written[1], "the second planted is a time");
    for (what, plant) in planted {
        assert_eq!(
            told_anew_apart(plant),
            1,
            "{what}: the sense is newly taken"
        );
    }
}

// A seam held as it stands, not as wanted: a record is measured as
// it is read before its wait is stamped and as it rests after, so
// one within the stamp's length of the most leaves the file while
// the node holds it yet. A planted file reaches it; whether a
// record a node writes can is not worked out here. Whoever leaves
// room for the stamp is to move this pin.
#[test]
fn a_record_that_waits_at_the_most_one_takes_rests_no_longer_once_its_wait_is_stamped() {
    let (dir, tray) = told_twice();
    let again = started_again(&dir, &tray, |rested| {
        let records = rested["records"].as_array_mut().expect("its records");
        let bare = padded("w0", 0).to_string().len();
        let full = padded("w0", RECORD_TAKES - bare);
        assert_eq!(full.to_string().len(), RECORD_TAKES, "the most one takes");
        records.push(full);
    });
    assert_eq!(again.stand(&BTreeMap::new(), 61_000), [""; 0], "two wait");
    let rests = resting(&dir, &again);
    let wants: Vec<&str> = rests
        .iter()
        .filter_map(|one| one["want"].as_str())
        .collect();
    assert_eq!(
        wants,
        ["sense@1"],
        "when it was first left untaken puts it past the most a record takes, so it is \
         passed over as the rest is written, and the one after it rests"
    );
    let line = again.stand(&BTreeMap::new(), 61_000 + RESTED_FOR);
    let line = line.first().expect("said once none waits");
    let went = "started: 2, of them taken up as rested 0, newly taken 0, let go untaken 2, \
                not ones a node rests 0";
    assert!(
        line.ends_with(went),
        "it was one a node rests as the file was read, at the most and not past it: {line}"
    );
}

#[test]
fn how_the_records_that_rested_went_is_said_once_with_those_no_node_rests() {
    let (dir, tray) = told_twice();
    let again = started_again(&dir, &tray, |rested| {
        let records = rested["records"].as_array_mut().expect("its records");
        records.push(padded("w0", 0));
        records.push(json!({"told": []}));
        records.push(padded("long", 70_000));
    });
    let said = one(&[&sense()]);
    assert_eq!(again.stand(&said, 61_000), [""; 0], "one waits yet");
    let line = again.stand(&said, 61_000 + RESTED_FOR);
    let line = line.first().expect("said once none waits");
    let went = "started: 4, of them taken up as rested 1, newly taken 0, let go untaken 1, \
                not ones a node rests 2";
    assert!(
        line.ends_with(went),
        "one with no name and one past what a record takes are counted as none a node \
         rests: {line}"
    );
    assert_eq!(
        again.stand(&said, 62_000 + RESTED_FOR),
        [""; 0],
        "and it is said no more"
    );
}

// This holds that the words rest in none of plain sight and no more
// than that: the digest is keyed by nothing, which nothing here
// holds, so one that reads the file may try words against it.
#[test]
fn a_refusal_rests_neither_why_nor_what_it_named_in_plain() {
    let (dir, tray) = resting_tray();
    let why = "no row of the table opens it";
    tray.stand(&refusing(why, Some("a row is shut")), 1_000);
    let rests = resting(&dir, &tray);
    assert_eq!(rests.len(), 1, "the refusal rests: {rests:?}");
    let rested = fs::read_to_string(dir.path().join("receptors/sensed.json")).expect("read");
    assert!(
        !rested.contains(why) && !rested.contains("a row is shut") && !rested.contains("AAAAAA"),
        "neither why it was refused, what it named nor its cell rests in plain: {rested}"
    );
}
