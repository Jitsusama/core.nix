//! That a cell whose senses come to be kept under another key from one
//! gathering to the next is newly taken only where it must be: a second
//! key of the cell while the first still stands, or another sense under
//! the same want's id.

use super::*;

/// What the cell at AAAAAA kept by `session` reads after `after`.
fn read_by(tray: &Tray, session: &str, after: u64) -> Vec<Value> {
    tray.of(session, "AAAAAA", after, Proof::Alone)
}

#[test]
fn a_record_of_a_key_that_still_stands_or_of_another_sense_is_not_moved() {
    let tray = tray();
    tray.stand(&one(&[TERN]), 1_000);
    let seq = tray.seq();
    let both = cells(&[
        ("aaaaaa", cell("AAAAAA", &[TERN])),
        ("aaaaaa#2", cell("AAAAAA", &[TERN])),
    ]);

    tray.stand(&both, 3_000);

    assert_eq!(
        tray.seq(),
        seq + 1,
        "a second key of the same cell, the first still standing, is newly taken"
    );
    assert_eq!(read_by(&tray, "aaaaaa", seq), [json!(null); 0]);
    let other = format!("{TERN}/12");
    tray.stand(&cells(&[("bbbbbb", cell("AAAAAA", &[&other]))]), 5_000);
    assert_eq!(
        tray.seq(),
        seq + 2,
        "and one of another sense under the same want's id is newly taken"
    );
}
