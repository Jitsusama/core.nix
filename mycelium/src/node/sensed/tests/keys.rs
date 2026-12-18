//! That a cell whose senses come to be kept under another key from one
//! gathering to the next keeps each record at its count. A row of 10
//! December 2026: a seat going from idle to busy had its six senses
//! lowered and taken again in one gathering, each at a new count and
//! as word to its wait, of nothing that moved.

use super::*;

/// What the cell at AAAAAA kept by `session` reads after `after`.
fn read_by(tray: &Tray, session: &str, after: u64) -> Vec<Value> {
    tray.of(session, "AAAAAA", after, Proof::Alone)
}

#[test]
fn a_cell_kept_under_another_key_keeps_each_record_at_its_count() {
    let tray = tray();
    let mut sensing = cell("AAAAAA", &[TERN]);
    sensing.refused.push(Refused {
        id: "sense@9".to_owned(),
        why: "not a sense".to_owned(),
        named: None,
        shut: false,
    });
    tray.stand(&cells(&[("aaaaaa", sensing.clone())]), 1_000);
    let (seq, before) = (tray.seq(), read_by(&tray, "aaaaaa", 0));
    assert_eq!(before.len(), 2, "a sense taken and one refused: {before:?}");

    tray.stand(&cells(&[("aaaaaa#2", sensing)]), 3_000);

    assert_eq!(tray.seq(), seq, "the node counts on not at all");
    assert_eq!(
        read_by(&tray, "aaaaaa#2", seq),
        [json!(null); 0],
        "so a wait past the count it was told at hears no word"
    );
    assert_eq!(
        read_by(&tray, "aaaaaa#2", 0),
        before,
        "and its records read as they stood, the refusal too"
    );
    assert_eq!(
        read_by(&tray, "aaaaaa", 0),
        [json!(null); 0],
        "nothing stays kept by the key it left"
    );
}

#[test]
fn a_record_kept_under_another_key_rests_under_it() {
    // A row of 10 December 2026: what rested of a move kept the key
    // it left, so a node started again took the record anew.
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    let (tray, _) = Tray::at(Some(&folder));
    tray.stand(&cells(&[("aaaaaa", cell("AAAAAA", &[TERN]))]), 1_000);
    let seq = tray.seq();
    read_by(&tray, "aaaaaa", 0);
    read_by(&tray, "aaaaaa", seq);
    tray.rest().expect("it rests");
    let moved = cells(&[("aaaaaa#2", cell("AAAAAA", &[TERN]))]);

    tray.stand(&moved, 3_000);

    assert!(tray.unrested(), "the move is yet to rest");
    tray.rest().expect("it rests");
    let (again, _) = Tray::at(Some(&folder));
    again.stand(&moved, 5_000);
    assert_eq!(
        read_by(&again, "aaaaaa#2", seq),
        [json!(null); 0],
        "a node started again takes it up as read, no word to a wait"
    );
}

#[test]
fn a_record_kept_under_another_key_unread_wakes_a_wait() {
    let tray = tray();
    tray.stand(&cells(&[("aaaaaa", cell("AAAAAA", &[TERN]))]), 1_000);
    let waits = tray.told.subscribe();

    tray.stand(&cells(&[("aaaaaa#2", cell("AAAAAA", &[TERN]))]), 3_000);

    assert!(
        waits.has_changed().expect("the tray stands"),
        "a cell that waits may wait under the new key for what it never read"
    );
}

#[test]
fn a_record_kept_under_another_key_read_wakes_no_wait() {
    let tray = tray();
    tray.stand(&cells(&[("aaaaaa", cell("AAAAAA", &[TERN]))]), 1_000);
    let seq = tray.seq();
    read_by(&tray, "aaaaaa", 0);
    read_by(&tray, "aaaaaa", seq);
    let waits = tray.told.subscribe();

    tray.stand(&cells(&[("aaaaaa#2", cell("AAAAAA", &[TERN]))]), 3_000);

    assert!(
        !waits.has_changed().expect("the tray stands"),
        "one its cell read is no word to a cell that waits"
    );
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
