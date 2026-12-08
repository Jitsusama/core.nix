//! What an answer that passes over a record says of it. An answer
//! made for an asker told only by the name its process gives shows
//! none of a sense of a unit not open to every cell, so the count
//! it gives is no word that the cell's reader has such a record.

use super::again::resting;
use super::unread::{asked_by_name, shown, told_under_a_table};
use super::*;

/// Whether each of AAAAAA's two records rests as read, tern's
/// first, once `tray` has been put to rest in `dir`.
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
