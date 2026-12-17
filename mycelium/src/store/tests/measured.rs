//! A machine's record and what moves of it each time the machine is
//! measured, as a store told to write what moves in its claims
//! together keeps the two: a link says its machine again each
//! minute, and nearly all the record says stands from one minute to
//! the next. So the record is written whole only where something
//! moved that hadn't when it was last written whole, and what moved
//! then is said alone, since that whole, and written out with what
//! else moved. A reader lays that over the record it follows and
//! over no other. A key that moved once and has rested since is said
//! no more once the file of what moved is past its bound.

use std::fs;
use std::path::{Path, PathBuf};

use super::PATIENCE;
use super::together::{apart, linked, moved, together};
use crate::facts::Machine;
use crate::store::folders::Folders;
use crate::store::folders::together::holds_here;
use crate::store::{Change, Changes, Store};

/// Where `tern`'s record lies in `claims`.
fn record(claims: &Path) -> PathBuf {
    claims.join("tern.machine")
}

/// `tern` as it says itself measured at `minute`: when it was measured
/// and how much of its disk is free are that minute's own.
fn measured(minute: u64) -> Machine {
    let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    tern.measured_at = format!("2026-10-29T06:{minute:02}:00Z");
    tern.disk_free = Some((1 << 39) - minute);
    tern
}

/// When a machine was measured, how much of its disk is free, and
/// the machines that link it.
type Said = (String, Option<u64>, Vec<String>);

/// What `store` says of `tern`.
fn read(store: &Folders) -> Said {
    let machines = store.machines();
    let tern = machines.into_iter().find(|one| one.name == "tern");
    said(&tern.expect("the store lists tern"))
}

/// What `machine` says of the three things [`read`] answers.
fn said(machine: &Machine) -> Said {
    (
        machine.measured_at.clone(),
        machine.disk_free,
        machine.links.clone(),
    )
}

/// What the record at `path` says by itself, as a build that knows
/// nothing of what is said since reads it.
fn alone(path: &Path) -> Said {
    let bytes = fs::read(path).expect("the record is read");
    let tern: Machine = serde_json::from_slice(&bytes).expect("the record parses");
    said(&tern)
}

/// Has `store` keep `tern` as measured at the first three minutes,
/// and holds it to leaving the record at the third as the second
/// wrote it: the first put knows nothing of what moves, the second
/// finds what moved and writes the record whole with that set last,
/// and the third moves nothing else. Answers the record's bytes.
fn settled(store: &Folders, claims: &Path) -> Vec<u8> {
    store.put_machine(&measured(1)).expect("kept");
    store.put_machine(&measured(2)).expect("kept again");
    let second = fs::read(record(claims)).expect("the record is read");
    store.put_machine(&measured(3)).expect("kept a third time");
    let third = fs::read(record(claims)).expect("the record is read again");
    assert_eq!(
        String::from_utf8_lossy(&third),
        String::from_utf8_lossy(&second),
        "a machine measured again, nothing else of it moved, leaves its record as it lies"
    );
    second
}

/// The machine `changes` next tells of, none where it tells of none
/// in time.
async fn told(changes: &mut Changes) -> Option<String> {
    let heard = async {
        while let Some(change) = changes.changes.recv().await {
            if let Change::Machine(name) = change {
                return Some(name);
            }
        }
        None
    };
    tokio::time::timeout(PATIENCE, heard).await.ok().flatten()
}

#[test]
fn a_machine_measured_again_leaves_its_record_as_it_lies() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let whole = settled(&store, &claims);
    assert_eq!(
        (read(&store), alone(&record(&claims))),
        (said(&measured(3)), said(&measured(2))),
        "the store reads it as last measured, and the record by itself as written whole"
    );
    store.write_together().expect("written out");
    let written = fs::read_to_string(moved(&claims)).expect("what moved is written out");
    assert!(
        written.contains("\"tern.machine\"") && written.len() < whole.len(),
        "what moved of the record is written out, in less than the record: {written}"
    );
    assert_eq!(
        read(&apart(&dir)),
        said(&measured(3)),
        "and a store apart reads the machine as last measured"
    );
}

// The record's file lies as it was and reads as long written, so
// only what is laid over it says it moved: the asks here come ten
// seconds later than the clock says, and no row is opened for
// having been just written.
#[test]
fn a_machine_measured_again_is_read_again_by_the_store_that_read_it() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    settled(&store, &claims);
    crate::store::folders::rows::tests::settled();
    assert_eq!(read(&store), said(&measured(3)), "read once");
    store.put_machine(&measured(4)).expect("kept a fourth time");
    assert_eq!(
        read(&store),
        said(&measured(4)),
        "the store reads the measure made since it last read"
    );
    let apart = apart(&dir);
    store.write_together().expect("written out");
    assert_eq!(read(&apart), said(&measured(4)), "a store apart reads it");
    store.put_machine(&measured(5)).expect("kept a fifth time");
    store.write_together().expect("written out again");
    assert_eq!(
        read(&apart),
        said(&measured(5)),
        "and reads the next once that is written out"
    );
}

// A key that moved before a whole and reads at the next whole as
// the one before said it is still written last, so it moves again
// at the cost of no whole.
#[test]
fn a_key_that_moved_before_costs_no_whole_when_it_moves_again() {
    let (_dir, store, claims) = together();
    let _link = linked(&store, "tern");
    settled(&store, &claims);
    let mut fourth = measured(4);
    fourth.links = vec!["osprey".to_owned()];
    store.put_machine(&fourth).expect("kept with a link more");
    store
        .put_machine(&measured(5))
        .expect("kept with that link gone");
    let mut sixth = measured(6);
    sixth.links.clone_from(&fourth.links);
    sixth.memory = Some(7 << 30);
    store
        .put_machine(&sixth)
        .expect("kept with the link back and other memory");
    let whole = fs::read(record(&claims)).expect("the record is read");
    assert_eq!(
        alone(&record(&claims)),
        said(&sixth),
        "memory hadn't moved, so the record is written whole"
    );
    let mut seventh = measured(7);
    seventh.memory = sixth.memory;
    store
        .put_machine(&seventh)
        .expect("kept with the link gone again");
    assert_eq!(
        fs::read(record(&claims)).expect("the record is read again"),
        whole,
        "the link moved before, so its going leaves the record as it lies"
    );
    assert_eq!(read(&store), said(&seventh), "and reads as last said");
}

/// `tern` as measured at `minute`, linked by two hundred machines:
/// some three thousand bytes of its record.
fn much_linked(minute: u64) -> Machine {
    let mut tern = measured(minute);
    tern.links = (0..200).map(|nth| format!("kestrel-{nth:04}")).collect();
    tern
}

// The links come at the fourth minute and stand from there, so each
// minute after says them again with what was measured. Six minutes
// on the file is held to a thousand bytes, which they alone pass.
#[test]
fn a_key_that_moved_once_is_said_no_more_once_the_file_is_past_its_bound() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    settled(&store, &claims);
    for minute in 4..=10 {
        store.put_machine(&much_linked(minute)).expect("kept");
    }
    assert_eq!(
        alone(&record(&claims)),
        said(&much_linked(4)),
        "the record lies as the minute the links came wrote it"
    );
    holds_here(1_000);
    store.write_together().expect("written out");
    assert_eq!(
        alone(&record(&claims)),
        said(&much_linked(10)),
        "past its bound the record is written whole as last measured"
    );
    assert!(
        !moved(&claims).exists(),
        "and nothing is said of it since, so the file is gone"
    );
    let whole = fs::read(record(&claims)).expect("the record is read");
    store.put_machine(&much_linked(11)).expect("kept again");
    store.write_together().expect("written out again");
    let written = fs::read_to_string(moved(&claims)).expect("what moved is written out");
    assert!(
        written.contains("\"tern.machine\"") && !written.contains("kestrel-0199"),
        "the next measuring says what was measured and no link: {written}"
    );
    assert_eq!(
        fs::read(record(&claims)).expect("the record is read again"),
        whole,
        "and leaves the record as it lies"
    );
    assert_eq!(
        read(&apart(&dir)),
        said(&much_linked(11)),
        "and a store apart reads the machine as last measured, links and all"
    );
}

#[test]
fn what_else_moves_has_the_record_written_whole() {
    let (_dir, store, claims) = together();
    let _link = linked(&store, "tern");
    settled(&store, &claims);
    let mut fourth = measured(4);
    fourth.links = vec!["osprey".to_owned()];
    store.put_machine(&fourth).expect("kept with a link more");
    assert_eq!(
        alone(&record(&claims)),
        said(&fourth),
        "a link that came is in the record itself"
    );
    let mut fifth = measured(5);
    fifth.links.clone_from(&fourth.links);
    store.put_machine(&fifth).expect("kept a fifth time");
    assert_eq!(
        (alone(&record(&claims)), read(&store)),
        (said(&fourth), said(&fifth)),
        "the next measuring leaves that record as it lies, and reads as it says"
    );
}

#[test]
fn what_moved_since_another_record_is_passed_over() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    settled(&store, &claims);
    store.write_together().expect("written out");
    // A record of another length, so its file reads as another however
    // close on the store's own write this lands.
    let mut other = measured(9);
    other.os = Some("a system no fixture says".to_owned());
    let written = serde_json::to_vec(&other).expect("JSON");
    fs::write(record(&claims), written).expect("another hand writes the record");
    assert_eq!(
        (read(&store), read(&apart(&dir))),
        (said(&other), said(&other)),
        "what moved since the record that stood there is laid over no other"
    );
    store.put_machine(&measured(10)).expect("kept over it");
    assert_eq!(
        alone(&record(&claims)),
        said(&measured(10)),
        "and a record this store didn't write is written whole by its next put"
    );
}

#[test]
fn a_machine_taken_away_takes_what_moved_with_it() {
    let (_dir, store, claims) = together();
    let _link = linked(&store, "tern");
    settled(&store, &claims);
    store.write_together().expect("written out");
    assert_eq!(
        store.remove_machine("tern").ok(),
        Some(true),
        "the record goes"
    );
    store.write_together().expect("written out again");
    assert!(
        !record(&claims).exists() && !moved(&claims).exists(),
        "and nothing is said of it since"
    );
    store.put_machine(&measured(4)).expect("kept anew");
    assert_eq!(
        alone(&record(&claims)),
        said(&measured(4)),
        "a put after it writes the record whole"
    );
}

// The changes are asked for after the record settled, so the one
// change heard is of what moved alone, which wakes no watch of the
// store that holds it in memory.
#[tokio::test]
async fn what_moved_alone_is_told_by_its_machines_name() {
    let (_dir, store, claims) = together();
    let _link = linked(&store, "tern");
    settled(&store, &claims);
    let mut changes = store.changes().expect("the store tells its changes");
    store.put_machine(&measured(4)).expect("kept a fourth time");
    assert_eq!(
        told(&mut changes).await.as_deref(),
        Some("tern"),
        "a machine whose measure alone moved is told as one whose record was written"
    );
    assert_eq!(
        read(&store),
        said(&measured(4)),
        "and a reader it wakes reads what was measured"
    );
}

// A store apart hears of the file alone, which may speak of any
// machine: it tells each the file speaks of.
#[tokio::test]
async fn a_store_apart_tells_a_machine_whose_measure_was_written_out() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    settled(&store, &claims);
    let apart = apart(&dir);
    let mut changes = apart.changes().expect("the store apart tells its changes");
    store.put_machine(&measured(4)).expect("kept a fourth time");
    store.write_together().expect("written out");
    assert_eq!(
        told(&mut changes).await.as_deref(),
        Some("tern"),
        "the machine is told once what moved of it is written out"
    );
    assert_eq!(
        read(&apart),
        said(&measured(4)),
        "and a reader it wakes reads what was measured"
    );
}
