//! What a record does as it stands again, by whether its cell read
//! it: at its count where it did, and told as it was at the node's
//! next count where it didn't, so a cell that read on meanwhile
//! reads it.

use super::again::{resting_tray, started_again};
use super::*;

/// The senses these cases say: of change 12's state, and of change
/// 13's.
fn senses() -> [String; 2] {
    [12, 13].map(|number| format!("{TERN}/{number} on=state"))
}

/// AAAAAA saying both senses, and saying its second alone, as a cell
/// does whose first is yet to be taken: each by the id it goes by.
fn both_and_second() -> [BTreeMap<String, Cell>; 2] {
    let [first, second] = senses();
    let both = cell("AAAAAA", &[&first, &second]);
    let mut alone = both.clone();
    alone.taken.remove(0);
    [both, alone].map(|cell| cells(&[("aaaaaa", cell)]))
}

/// A tray that rests, whose one cell said both senses and was told
/// that change 12 opened, at the count 3, and then that change 13
/// did, at 4; with its folder.
fn told_of_both() -> (tempfile::TempDir, Tray) {
    let (dir, tray) = resting_tray();
    let [both, _] = both_and_second();
    tray.stand(&both, 1_000);
    found(&tray, &[line(12, json!({"state": "open"}))], 2);
    found(&tray, &[line(13, json!({"state": "open"}))], 3);
    assert_eq!(tray.seq(), 4, "two senses taken and two moves");
    (dir, tray)
}

/// The count AAAAAA's record of its first sense stands at.
fn first_at(tray: &Tray) -> Value {
    let told = read(tray, 0);
    let first = told.iter().find(|record| record["want"] == "sense@1");
    first.expect("its first sense's record")["seq"].clone()
}

#[test]
fn a_record_that_rested_read_stands_at_its_count_though_its_cell_reads_on_meanwhile() {
    let (dir, tray) = told_of_both();
    let [both, second] = both_and_second();
    assert_eq!(read(&tray, 0).len(), 2, "its cell read both");

    let again = started_again(&dir, &tray, |_| {});
    again.stand(&second, 61_000);
    found(&again, &[line(13, json!({"state": "closed"}))], 62);
    let on = read(&again, 4);
    assert_eq!(on.len(), 1, "its cell reads on, past its first: {on:?}");
    again.stand(&both, 63_000);
    assert_eq!(
        first_at(&again),
        json!(3),
        "a record its cell read is no word to it: it stands at its count"
    );
}

#[test]
fn a_record_that_rested_under_a_node_that_said_no_read_of_it_stands_at_its_count() {
    let (dir, tray) = told_of_both();
    let [both, _] = both_and_second();
    let unsaid = |rested: &mut Value| {
        for record in rested["records"].as_array_mut().expect("its records") {
            record.as_object_mut().expect("a record").remove("read");
        }
    };
    let again = started_again(&dir, &tray, unsaid);
    again.stand(&both, 61_000);
    assert_eq!(
        first_at(&again),
        json!(3),
        "what an older node rested stands as that node would have had it"
    );
}
