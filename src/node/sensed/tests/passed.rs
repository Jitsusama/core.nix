//! What an answer that passes over a record says of it. An answer
//! made for an asker told only by the name its process gives shows
//! none of a sense of a unit not open to every cell, so the count
//! it gives is no word that the cell's reader has such a record.

use super::again::{resting, resting_tray};
use super::unread::{OSPREY, asked_by_name, shown, tern_open_to_every_cell, told_under_a_table};
use super::*;

/// Whether each of AAAAAA's two records rests as read, in the
/// order of the ids its senses go by, once `tray` has been put to
/// rest in `dir`.
fn rests_read(dir: &tempfile::TempDir, tray: &Tray) -> Vec<Value> {
    let rested = resting(dir, tray);
    rested.iter().map(|record| record["read"].clone()).collect()
}

// A count was a word of every record at or beneath it that an
// answer had shown, whichever answer gave the count. One made for
// the cell's own reader while it was only named passes over a
// record of a fenced unit, yet the count it gave, spent once that
// reader was proved as the cell again, marked the record read.
#[test]
fn a_count_earned_by_name_is_no_word_that_its_reader_has_what_that_answer_passed_over() {
    let (dir, _table, tray, _) = told_under_a_table(false);
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    let named = asked_by_name(&tray, 0);
    assert_eq!(named.len(), 1, "its reader, only named, starts over");
    assert_eq!(named[0]["seq"], json!(4), "and is shown tern's alone");
    assert_eq!(shown(&tray, 4).len(), 0, "proved again, it asks on");

    assert_eq!(
        rests_read(&dir, &tray),
        [json!(true), json!(false)],
        "it has tern's, which that answer showed, and not osprey's, which it passed over"
    );
}

// Pins of what an answer that passes over a record leaves alone.
// One its cell's reader has stays read; and one the ask is not
// beneath, which no answer to it would have shown whoever asked,
// is as it was shown.
#[test]
fn an_answer_by_name_that_passes_over_what_its_reader_has_leaves_it_read() {
    let (dir, _table, tray, _) = told_under_a_table(false);
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    assert_eq!(shown(&tray, 4).len(), 0, "and its reader asks on");
    assert_eq!(asked_by_name(&tray, 0).len(), 1, "one named starts over");

    assert_eq!(
        rests_read(&dir, &tray),
        [json!(true), json!(true)],
        "tern's, shown again, and osprey's, passed over, each stay as its reader has them"
    );
}

#[test]
fn an_answer_by_name_from_the_count_of_a_record_it_may_not_show_leaves_it_as_shown() {
    let (dir, _table, tray, _) = told_under_a_table(false);
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    assert_eq!(asked_by_name(&tray, 3).len(), 1, "one named, by osprey's");
    assert_eq!(shown(&tray, 4).len(), 0, "and then its own reader");

    assert_eq!(
        rests_read(&dir, &tray),
        [json!(true), json!(true)],
        "an ask by osprey's count is not from beneath it, so its reader's ask on confirms it"
    );
}

// An answer that passes over a record left it unread wherever its
// ask was from beneath it, though only a count at or past the
// record can be spent as a word of it, and an answer gives none
// past what it shows. A wait held open by one only named asks
// again at each wake and is shown nothing, so it left unread, each
// time, what the cell's reader had been shown and not yet asked
// past.
#[test]
fn an_answer_by_name_that_shows_nothing_leaves_what_it_passes_over_as_shown() {
    let (dir, _table, tray, _) = told_under_a_table(true);
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    assert_eq!(asked_by_name(&tray, 3).len(), 0, "one named waits on");
    assert_eq!(asked_by_name(&tray, 3).len(), 0, "and wakes to nothing");
    assert_eq!(shown(&tray, 4).len(), 0, "and then its own reader");

    assert_eq!(
        rests_read(&dir, &tray),
        [json!(true), json!(true)],
        "an answer that shows nothing gives no count, so osprey's is as shown and its reader's ask on confirms it"
    );
}

#[test]
fn an_answer_by_name_that_shows_only_beneath_a_record_leaves_it_as_shown() {
    let (dir, _table, tray, _) = told_under_a_table(true);
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    let named = asked_by_name(&tray, 0);
    assert_eq!(named.len(), 1, "one named starts over");
    assert_eq!(named[0]["seq"], json!(3), "and is given tern's count");
    assert_eq!(shown(&tray, 4).len(), 0, "and then its own reader");

    assert_eq!(
        rests_read(&dir, &tray),
        [json!(true), json!(true)],
        "a count beneath osprey's is no word of it, so it is as shown and its reader's ask on confirms it"
    );
}

/// A tray under a read table whose cell says osprey's sense before
/// tern's, so the fenced unit's record goes by the first id and is
/// come to first, told of osprey's change at 3 and tern's at 4.
fn told_with_osprey_said_first() -> (tempfile::TempDir, tempfile::TempDir, Tray) {
    let (dir, tray) = resting_tray();
    let (table, open) = tern_open_to_every_cell();
    tray.opened(&open);
    let osprey = format!("{OSPREY}/13");
    let said = [format!("{osprey} on=state"), format!("{TERN}/12 on=state")];
    let sensing = cells(&[("aaaaaa", cell("AAAAAA", &[&said[0], &said[1]]))]);
    tray.stand(&sensing, 1_000);
    found(
        &tray,
        &[json!({"unit": osprey, "fields": {"state": "open"}})],
        2,
    );
    found(&tray, &[line(12, json!({"state": "open"}))], 3);
    (dir, table, tray)
}

// The count an answer gives is known only once each record has
// taken the ask in, so one passed over is judged after them all: a
// fenced unit's record come to before the one the answer shows is
// unread again all the same.
#[test]
fn a_record_passed_over_before_the_one_an_answer_shows_is_unread_again_too() {
    let (dir, _table, tray) = told_with_osprey_said_first();
    assert_eq!(shown(&tray, 0).len(), 2, "an answer shows both");
    let named = asked_by_name(&tray, 0);
    assert_eq!(named.len(), 1, "its reader, only named, starts over");
    assert_eq!(named[0]["seq"], json!(4), "and is given tern's count");
    assert_eq!(shown(&tray, 4).len(), 0, "proved again, it asks on");

    assert_eq!(
        rests_read(&dir, &tray),
        [json!(false), json!(true)],
        "osprey's, first by its id and passed over, is unread, and tern's is had"
    );
}

// An ask by a count past the node's own is read as one after
// nought, yet the count its asker holds is the one it came by,
// which is at or past every record there is. An answer by name to
// such an ask judged what it passed over by the count it showed
// alone, and so left as shown a record that the count its asker
// held would mark read once the node's own count reached it.
#[test]
fn an_answer_by_name_to_a_count_past_the_nodes_own_leaves_unread_what_it_passes_over() {
    let (dir, _table, tray, _) = told_under_a_table(true);
    assert_eq!(shown(&tray, 9).len(), 2, "read as after nought: both");
    let named = asked_by_name(&tray, 9);
    assert_eq!(named.len(), 1, "its reader, only named, asks by it too");
    assert_eq!(named[0]["seq"], json!(3), "and is shown tern's, beneath");
    assert_eq!(shown(&tray, 4).len(), 0, "an ask at or past them both");

    assert_eq!(
        rests_read(&dir, &tray),
        [json!(true), json!(false)],
        "its asker held a count past osprey's, so osprey's, passed over, is unread"
    );
}
