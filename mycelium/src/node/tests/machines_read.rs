//! What reading the machines costs the node. Its cells and its
//! networks are made of the machines' records and its `machine`
//! kind serves them, so a word that wakes the three has each built
//! of them: these hold the node to reading them once for the kinds
//! built as of one moment, and anew for all else.

use tokio::time::Instant;

use super::told_lost::started;
use super::*;

/// The kinds made of the machines' records, or serving them.
const OF_MACHINES: [&str; 3] = [cell::KIND, network::KIND, "machine"];

/// Skiff's node over `dir`, which knows tern beside itself.
fn knows_tern(dir: &Path) -> Shared<Memory> {
    let store = Memory::default();
    let tern = facts::measure("tern", &facts::Sources::nowhere());
    store.put_machine(&tern).expect("what it said is kept");
    started(dir, &store)
}

/// How many times `skiff` reads its store's machines while `read`
/// runs: its store tells each read as it begins and holds none.
fn store_read(skiff: &Shared<Memory>, read: impl FnOnce()) -> usize {
    let (begun, reads) = std::sync::mpsc::channel();
    drop(skiff.store.hold_machines(begun));
    read();
    reads.try_iter().count()
}

/// How many times `skiff` reads its store's machines for its cells,
/// its networks and its machines, the last built twice, each asked
/// as of `as_of`.
fn read_for_four(skiff: &Shared<Memory>, as_of: Option<Instant>) -> usize {
    store_read(skiff, || {
        for kind in OF_MACHINES.into_iter().chain(["machine"]) {
            drop(daemon::Holds::records_at(skiff, kind, as_of).expect("its records"));
        }
    })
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
    let anew = read_for_four(&skiff, None);
    let as_of = Some(Instant::now());
    assert_eq!(
        read_for_four(&skiff, as_of) + 3,
        anew,
        "four builds as of one moment share the reading that four waiting to none each make"
    );
    assert_eq!(
        tern_said(&skiff, as_of),
        tern_said(&skiff, None),
        "and say of tern what a reading made anew says"
    );
}
