//! What reading the machines costs the node. Its cells and its
//! networks are made of the machines' records and its `machine`
//! kind serves them, so a word that wakes the three has each built
//! of them: these hold the node to reading them once for the kinds
//! built as of one moment, and anew for all else.

use tokio::time::Instant;

use super::told_lost::started;
use super::*;
use crate::node::machines_read::READ;

/// The kinds made of the machines' records, or serving them.
const OF_MACHINES: [&str; 3] = [cell::KIND, network::KIND, "machine"];

/// Skiff's node over `dir`, which knows tern beside itself.
fn knows_tern(dir: &Path) -> Shared<Memory> {
    let store = Memory::default();
    let tern = facts::measure("tern", &facts::Sources::nowhere());
    store.put_machine(&tern).expect("what it said is kept");
    started(dir, &store)
}

/// Has `skiff`'s store keep what `machine` says it is, as a link
/// that brought it would, with no word of it told to a watch.
fn comes_untold(skiff: &Shared<Memory>, machine: &str) {
    let said = facts::measure(machine, &facts::Sources::nowhere());
    let kept = skiff.store.put_machine(&said);
    kept.expect("what it said is kept");
}

/// The machines `skiff`'s `machine` kind names to a watch that
/// waited until `as_of`, or to any asker where none is given.
fn named(skiff: &Shared<Memory>, as_of: Option<Instant>) -> Vec<String> {
    let machines = daemon::Holds::records_at(skiff, "machine", as_of).expect("its machines");
    machines.into_keys().collect()
}

/// How many times this thread read the machines' records whole
/// while `read` ran.
fn read_whole(read: impl FnOnce()) -> usize {
    let before = READ.get();
    read();
    READ.get() - before
}

/// What `skiff`'s `machine` kind says of tern where a watch that
/// waited until `as_of` asks, or any asker where none is given.
fn tern_said(skiff: &Shared<Memory>, as_of: Option<Instant>) -> Value {
    let machines = daemon::Holds::records_at(skiff, "machine", as_of).expect("its machines");
    machines["machine:tern"].value()
}

// A node of 37 links, as a profile reads it: each second a word
// wakes its cells', its networks' and its machines' watches, they
// wait to one moment and each kind is built there of its own
// reading of the machines, a moment apart: every row its store
// answers copied and marked, and each machine said as a record,
// three times over.
#[tokio::test]
async fn the_kinds_built_as_of_one_moment_read_the_machines_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knows_tern(dir.path());
    let as_of = Some(Instant::now());
    let mut said = Value::Null;
    let read = read_whole(|| {
        for kind in OF_MACHINES {
            drop(daemon::Holds::records_at(&skiff, kind, as_of).expect("its records"));
        }
        said = tern_said(&skiff, as_of);
    });
    assert_eq!(read, 1, "the four builds as of one moment share a reading");
    assert_eq!(
        said,
        tern_said(&skiff, None),
        "and say of tern what a reading made anew says"
    );
}

// A reading is shared by the kinds built as of one moment alone:
// a machine come since, of which a watch was told, is in what the
// next kind built as of that moment reads.
#[tokio::test]
async fn a_machine_told_of_since_is_read_as_of_the_same_moment() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knows_tern(dir.path());
    let as_of = Some(Instant::now());
    assert_eq!(named(&skiff, as_of), ["machine:tern"]);
    skiff.keep_measured(&skiff.measure());
    assert_eq!(
        named(&skiff, as_of),
        ["machine:skiff", "machine:tern"],
        "its own measure, told to the machines' watches, is read at once"
    );
}

// A machine's coming is counted by the link that brought it and
// not by the store that keeps it, so one may stand in the store
// with no word of it told yet: the kinds built as of the next
// moment read it, whatever was told.
#[tokio::test]
async fn a_machine_come_untold_is_read_as_of_the_next_moment() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knows_tern(dir.path());
    let as_of = Instant::now();
    assert_eq!(named(&skiff, Some(as_of)), ["machine:tern"]);
    comes_untold(&skiff, "osprey");
    let next = as_of + daemon::BETWEEN_SENDS;
    assert_eq!(
        named(&skiff, Some(next)),
        ["machine:osprey", "machine:tern"],
        "a watch that waited to a later moment reads the machines anew"
    );
}

// A get, a list and a watch's first answer wait to no moment, and
// read the machines as they stand.
#[tokio::test]
async fn an_asker_that_waited_to_no_moment_reads_the_machines_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = knows_tern(dir.path());
    assert_eq!(named(&skiff, Some(Instant::now())), ["machine:tern"]);
    comes_untold(&skiff, "osprey");
    let mut names = Vec::new();
    let read = read_whole(|| names = named(&skiff, None));
    assert_eq!(names, ["machine:osprey", "machine:tern"]);
    assert_eq!(read, 1, "of a reading of its own");
}
