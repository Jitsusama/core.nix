//! A ledger as a link's look is answered it: the copy this process
//! keeps as read while the table of what moved under its state
//! heard nothing of the ledger move, and the disk's once it did,
//! where the table can't say, and for whatever is no link's look.
//! What this process itself keeps or ends, a look finds at once.

use super::*;
use crate::share::moved::Moved;
use crate::stand_in::ledgers::kept_by_another;

/// A folder of state whose folder of ledgers is made, its ledgers,
/// and a table of it that is told by hand.
fn told_by_hand() -> (tempfile::TempDir, Ledgers, Arc<Moved>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    fs::create_dir_all(dir.path().join("shared")).expect("its folder of ledgers");
    let ledgers = Ledgers::in_state(dir.path());
    let table = Moved::by_hand(dir.path());
    (dir, ledgers, table)
}

/// The same, with the quest's ledger kept by this process as
/// holding its notes at their first text.
fn kept_and_told_by_hand() -> (tempfile::TempDir, Ledgers, Arc<Moved>) {
    let (dir, ledgers, table) = told_by_hand();
    kept_notes(&ledgers, "one");
    (dir, ledgers, table)
}

/// What the quest's ledger holds of its notes, as a link's look by
/// `table` is answered it.
fn looked(ledgers: &Ledgers, table: &Arc<Moved>) -> Option<Entry> {
    let _looking = table.looking();
    let read = ledgers.look(QUEST).expect("looked");
    read.files.get(NOTES).cloned()
}

/// Whether the quest's ledger is there, as a link's look by `table`
/// is answered it.
fn shared(ledgers: &Ledgers, table: &Arc<Moved>) -> bool {
    let _looking = table.looking();
    ledgers.shares(QUEST)
}

/// Has another process keep the quest's notes as holding `text`
/// in the ledger under `dir`, which tells no table.
fn kept_elsewhere(dir: &Path, text: &str) {
    kept_by_another(dir, QUEST, |ledger| {
        ledger.files.insert(NOTES.to_owned(), holding(text));
    });
}

// Each link's look asked the disk of every ledger it shares, for
// the stamps of its whole, of its lines and of the node's journal,
// though the table of what moved under its state had heard none
// move: a third of what a whole look asked of the disk on a rig
// shaped as a person's node. A ledger is asked of again once the
// table hears it move, and another process's keep that tells the
// table nothing stands for a watch that has yet to tell.
#[test]
fn a_look_asks_the_disk_of_a_ledger_again_only_once_its_table_heard_it_move() {
    let (dir, ledgers, table) = kept_and_told_by_hand();
    let first = looked(&ledgers, &table);
    assert_eq!(first, Some(holding("one")), "the first look asks the disk");
    kept_elsewhere(dir.path(), "two");
    assert_eq!(
        looked(&ledgers, &table),
        Some(holding("one")),
        "told of no ledger that moved, a look asks the disk of none"
    );
    table.hear(&whole_at(dir.path()));
    assert_eq!(
        looked(&ledgers, &table),
        Some(holding("two")),
        "told that the ledger moved, the next look reads what the disk holds"
    );
}

// The journal is one file for every ledger, and one the table first
// hears of, or that isn't the one it last heard, names no hypha.
#[test]
fn a_look_asks_the_disk_of_each_ledger_once_its_table_heard_a_journal_it_cant_read_on() {
    let (dir, ledgers, table) = kept_and_told_by_hand();
    looked(&ledgers, &table);
    kept_elsewhere(dir.path(), "two");
    assert_eq!(
        looked(&ledgers, &table),
        Some(holding("one")),
        "told of no ledger that moved, a look asks the disk of none"
    );
    table.hear(&journal_at(dir.path()));
    assert_eq!(
        looked(&ledgers, &table),
        Some(holding("two")),
        "told of a journal that names no hypha, the next look asks the disk of each"
    );
}

// Whether a hypha is shared was asked of the disk beside each look
// at its ledger, some three times a whole look.
#[test]
fn a_look_asks_the_disk_whether_a_ledger_is_there_again_only_once_its_table_heard_it_move() {
    let (dir, ledgers, table) = kept_and_told_by_hand();
    looked(&ledgers, &table);
    fs::remove_file(whole_at(dir.path())).expect("taken away, as another process ends it");
    assert!(
        shared(&ledgers, &table),
        "told of no ledger that moved, a look asks the disk of none"
    );
    assert!(
        !ledgers.shares(QUEST),
        "whatever asks outside a link's look asks the disk"
    );
    table.hear(&whole_at(dir.path()));
    assert!(
        !shared(&ledgers, &table),
        "told that the ledger moved, the next look finds it gone"
    );
    assert_eq!(
        looked(&ledgers, &table),
        None,
        "and looks at it as one that holds nothing"
    );
}

#[test]
fn a_look_finds_a_ledger_another_process_first_kept_only_once_its_table_heard_it() {
    let (dir, ledgers, table) = told_by_hand();
    assert_eq!(looked(&ledgers, &table), None, "none is there yet");
    kept_elsewhere(dir.path(), "one");
    assert!(
        !shared(&ledgers, &table),
        "told of no ledger that moved, a look asks the disk of none"
    );
    table.hear(&whole_at(dir.path()));
    assert!(
        shared(&ledgers, &table),
        "told that the ledger moved, the next look finds it there"
    );
    assert_eq!(
        looked(&ledgers, &table),
        Some(holding("one")),
        "and reads it"
    );
}

// What this process keeps of a ledger it keeps as read in the same
// act, and what it ends it lets go of, so a look finds each at
// once, before any watch could tell of it.
#[test]
fn a_look_finds_what_this_process_kept_of_a_ledger_though_its_table_heard_nothing() {
    let (_dir, ledgers, table) = kept_and_told_by_hand();
    looked(&ledgers, &table);
    kept_notes(&ledgers, "two");
    assert_eq!(
        looked(&ledgers, &table),
        Some(holding("two")),
        "kept by this process, which keeps it as read"
    );
}

#[test]
fn a_look_finds_what_this_process_holds_back_of_a_ledger_though_its_table_heard_nothing() {
    let (_dir, ledgers, table) = kept_and_told_by_hand();
    looked(&ledgers, &table);
    kept_soon(&ledgers, QUEST, "handover");
    let _looking = table.looking();
    let read = ledgers.look(QUEST).expect("looked");
    assert!(
        read.scratch.contains("handover"),
        "held back unwritten by this process, which keeps it as read: {:?}",
        read.scratch
    );
}

#[test]
fn a_look_finds_a_ledger_this_process_ended_gone_though_its_table_heard_nothing() {
    let (_dir, ledgers, table) = kept_and_told_by_hand();
    looked(&ledgers, &table);
    ledgers.end(QUEST).expect("ended");
    assert!(
        !shared(&ledgers, &table),
        "ended by this process, which keeps it as read no longer"
    );
    assert_eq!(
        looked(&ledgers, &table),
        None,
        "and it is looked at as one that holds nothing"
    );
}

#[test]
fn a_look_finds_a_ledger_this_process_first_kept_though_its_table_heard_nothing() {
    let (_dir, ledgers, table) = told_by_hand();
    assert_eq!(looked(&ledgers, &table), None, "none is there yet");
    assert!(!shared(&ledgers, &table), "so the quest is not shared");
    kept_notes(&ledgers, "one");
    assert!(
        shared(&ledgers, &table),
        "first kept by this process, which keeps it as read"
    );
    assert_eq!(
        looked(&ledgers, &table),
        Some(holding("one")),
        "and the look reads it"
    );
}

// Only a look is answered from the copy kept as read with no ask
// of the disk: a hold changes the ledger, and a read is made by
// what must not lag a watch.
#[test]
fn a_hold_and_a_read_made_within_a_look_ask_the_disk_of_a_ledger() {
    let (dir, ledgers, table) = kept_and_told_by_hand();
    looked(&ledgers, &table);
    kept_elsewhere(dir.path(), "two");
    let _looking = table.looking();
    let read = ledgers.read(QUEST).expect("read");
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("two")),
        "a read asks the disk, whatever its thread's look was told"
    );
    kept_elsewhere(dir.path(), "three");
    let held = ledgers.hold(QUEST).expect("held");
    assert_eq!(
        held.ledger.files.get(NOTES),
        Some(&holding("three")),
        "and so does a hold"
    );
}

#[test]
fn whatever_asks_outside_a_links_look_asks_the_disk_of_a_ledger() {
    let (dir, ledgers, table) = kept_and_told_by_hand();
    looked(&ledgers, &table);
    kept_elsewhere(dir.path(), "two");
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("two")),
        "a look at a ledger that no link's look makes asks the disk"
    );
}

// A look is answered of a ledger without the disk only while its
// table can say what moved under the state the ledger is kept in.
#[test]
fn a_look_whose_table_hears_no_watch_asks_the_disk_of_each_ledger() {
    let (dir, ledgers, _) = kept_and_told_by_hand();
    let table = Moved::of(dir.path());
    looked(&ledgers, &table);
    kept_elsewhere(dir.path(), "two");
    assert_eq!(
        looked(&ledgers, &table),
        Some(holding("two")),
        "a table that watches nothing can't say that no ledger moved"
    );
}

#[test]
fn a_look_by_the_table_of_another_state_asks_the_disk_of_each_ledger() {
    let (dir, ledgers, _) = kept_and_told_by_hand();
    let other = tempfile::tempdir().expect("another folder of state");
    let table = Moved::by_hand(other.path());
    looked(&ledgers, &table);
    kept_elsewhere(dir.path(), "two");
    assert_eq!(
        looked(&ledgers, &table),
        Some(holding("two")),
        "a table hears nothing of a state that isn't its own"
    );
}
