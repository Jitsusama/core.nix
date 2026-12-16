//! A ledger read where its whole stands as this process last read
//! or kept it: the copy kept is answered and the whole is opened by
//! none, at a look, a read and a hold; a line added since is read
//! from the lines alone; and a whole another process wrote, one
//! never read here, one gone and one whose path can't be asked of
//! are each found by asking of the path.

use std::cell::Cell;

use super::*;
use crate::stand_in::ledgers::kept_by_another;

/// How many times this thread has opened a ledger's whole, or tried
/// to.
fn opened() -> usize {
    read::OPENED.with(Cell::get)
}

/// A folder of state whose quest's ledger this process kept, whole
/// and then with a line, and its ledgers.
fn kept_here() -> (tempfile::TempDir, Ledgers) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    (dir, ledgers)
}

#[test]
fn a_ledger_that_stands_as_it_was_kept_is_looked_at_and_opened_by_none() {
    let (_dir, ledgers) = kept_here();
    let before = opened();
    for look in 1..=3 {
        let read = ledgers.look(QUEST).expect("looked");
        assert_eq!(
            read.files.get(NOTES),
            Some(&holding("two")),
            "look {look} holds what was kept"
        );
    }
    assert_eq!(
        opened(),
        before,
        "and none of the three opened the whole, which stands as it was kept"
    );
}

#[test]
fn a_ledger_never_read_here_is_opened_by_its_first_look_and_by_none_after() {
    let (dir, _ledgers) = kept_here();
    let other = copied(dir.path());
    let ledgers = Ledgers::in_state(other.path());
    let before = opened();
    let first = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        first.files.get(NOTES),
        Some(&holding("two")),
        "a process that never read the ledger reads it from the disk"
    );
    assert_eq!(opened(), before + 1, "opening its whole once");
    let second = ledgers.look(QUEST).expect("looked again");
    let third = ledgers.look(QUEST).expect("looked a third time");
    assert!(
        Arc::ptr_eq(&first, &second) && Arc::ptr_eq(&second, &third),
        "each look after is handed the copy the first kept"
    );
    assert_eq!(
        opened(),
        before + 1,
        "and opens no whole, which stands as the first read it"
    );
}

#[test]
fn a_line_added_since_is_read_from_the_lines_and_the_whole_is_opened_by_none() {
    let (dir, ledgers) = kept_here();
    line_added(dir.path(), "three");
    let before = opened();
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("three")),
        "what another process kept as a line is read"
    );
    assert_eq!(
        opened(),
        before,
        "from the lines alone: the whole stands as it was kept, and is opened by none"
    );
}

#[test]
fn a_whole_another_process_wrote_is_opened_once_and_read() {
    let (dir, ledgers) = kept_here();
    kept_by_another(dir.path(), QUEST, |ledger| {
        ledger.scratch.insert("handover".to_owned());
    });
    let before = opened();
    let read = ledgers.look(QUEST).expect("looked");
    assert!(
        read.scratch.contains("handover"),
        "the whole another process wrote is the one read: {:?}",
        read.scratch
    );
    assert_eq!(
        opened(),
        before + 1,
        "opened once, as its path's stamp moved"
    );
    let again = ledgers.look(QUEST).expect("looked again");
    assert!(
        again.scratch.contains("handover"),
        "the next look holds it still: {:?}",
        again.scratch
    );
    assert_eq!(opened(), before + 1, "and opens no whole");
}

#[test]
fn a_ledger_taken_away_is_found_gone_by_its_path_and_opened_by_none() {
    let (dir, ledgers) = kept_here();
    fs::remove_file(whole_at(dir.path())).expect("the whole taken away");
    fs::remove_file(lines_at(dir.path())).expect("its lines taken away");
    let before = opened();
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files.get(NOTES),
        None,
        "a ledger that is gone is looked at as one that holds nothing"
    );
    assert_eq!(opened(), before, "and no whole is opened to find it gone");
}

#[test]
fn a_hold_of_a_ledger_that_stands_as_it_was_kept_opens_no_whole() {
    let (_dir, ledgers) = kept_here();
    let before = opened();
    let held = ledgers.hold(QUEST).expect("held");
    assert_eq!(
        held.ledger.files.get(NOTES),
        Some(&holding("two")),
        "a hold holds what was kept"
    );
    drop(held);
    assert_eq!(opened(), before, "and opened no whole to hold it");
}

#[test]
fn a_read_of_a_ledger_that_stands_as_it_was_kept_opens_no_whole() {
    let (_dir, ledgers) = kept_here();
    let before = opened();
    let read = ledgers.read(QUEST).expect("read");
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("two")),
        "a read holds what was kept"
    );
    assert_eq!(opened(), before, "and opened no whole for it");
}

#[test]
fn a_ledger_whose_path_cant_be_asked_of_fails_its_look_and_is_opened_by_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A file where the ledgers' folder would stand: nothing under it
    // can be asked of, and nothing says the ledger is gone.
    fs::write(dir.path().join("shared"), "no folder").expect("a file laid");
    let ledgers = Ledgers::in_state(dir.path());
    let before = opened();
    let looked = ledgers.look(QUEST);
    assert!(
        looked.is_err(),
        "a path that can't be asked of fails the look, and is taken as no ledger gone: {looked:?}"
    );
    assert_eq!(opened(), before, "and no whole is opened after it");
}
