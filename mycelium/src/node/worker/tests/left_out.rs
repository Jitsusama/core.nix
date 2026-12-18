//! A quest a look of its node's index left out for a fault of the
//! disk under it, read through the worker socket by a worker's session:
//! refused as this node's own store's to answer, its record and a document
//! alike, and asked of no machine until a look reads its folder again.

use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rustix::io::Errno;
use serde_json::json;

use super::super::super::document;
use super::super::super::hyphae::tests::faults::{Step, faulty};
use super::far::{LATER, OSPREY, PLAN, SKIFF, asking, dialled, first_handed, hanging};
use crate::link::starts::Asks;

// KP0L6A 9773fc1e, our council 000039 (F2, F13, F17, F23, F32): the
// rule of a store unread, in `far`, held for one quest. A quest a
// look left out for a fault of the disk under it is one this node
// can't say it holds none of, so no machine is asked for it, and it
// is no quest the index lacks.
#[tokio::test]
async fn a_quest_a_look_left_out_is_asked_of_no_machine_until_a_look_reads_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = hanging(dir.path(), "\"fence\"");
    // The machine's store holds a second quest, which its disk faults
    // under.
    let store = dir.path().join("quests");
    fs::create_dir_all(store.join(OSPREY)).expect("the quest's folder");
    fs::write(store.join(OSPREY).join("README.md"), "# Osprey, Here\n").expect("its README");
    let (index, disk) = faulty(store.clone());
    disk.fault(OSPREY, Step::Folder, Errno::IO);
    let index = Arc::new(index);
    let documents = document::Documents::of(Some(store.clone()), Arc::clone(&index));
    machine.documents = Arc::new(documents);
    machine.hyphae = Arc::clone(&index);
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = dialled(&machine, &carry).await;
    let mut alone = machine.clone();
    alone.lends_from = None;

    // The look went on past it, so the quest beside it is read.
    let own = asking(&machine, json!({"Hyphae": {"quest": SKIFF}})).await;
    let own = own.expect("the reader's run");
    assert_eq!(own["Ok"]["Hypha"]["record"]["id"], json!(SKIFF), "{own}");
    let ask = json!({"Hyphae": {"quest": OSPREY}});
    for (machine, ask) in [
        (&machine, ask.clone()),
        (
            &machine,
            json!({"Hyphae": {"quest": OSPREY, "document": PLAN}}),
        ),
        // A node that hangs from no machine says the same, never
        // that its index holds no such quest, of the record and of
        // a document alike (our council 000043, F2, F7, F17, F23).
        (&alone, ask.clone()),
        (
            &alone,
            json!({"Hyphae": {"quest": OSPREY, "document": PLAN}}),
        ),
    ] {
        let refused = asking(machine, ask.clone())
            .await
            .expect("the reader's run");
        assert_eq!(
            refused,
            json!({"Err": "this node can't read its store of hyphae now; ask again"}),
            "{ask} is refused as its own store's to answer"
        );
    }
    assert_eq!(
        first_handed(&machine, &mut lines).await,
        json!(0),
        "unasked"
    );
    // Only the quest left out is refused so: one the store has no
    // folder of is still one the index lacks (council 000043, F10),
    // as a node no link reaches says at once.
    let mut unlinked = alone.clone();
    unlinked.asks = Asks::default();
    let lacked = asking(&unlinked, json!({"Hyphae": {"quest": LATER}})).await;
    assert_eq!(
        lacked.expect("the reader's run"),
        json!({"Err": "this node's index holds no such hypha"}),
        "a quest beside the one left out"
    );

    // It is let go at the first look that reads its folder again.
    disk.mend();
    let began = Instant::now();
    let look = |minutes: u64| {
        let (index, asked) = (
            Arc::clone(&index),
            began + Duration::from_secs(60 * minutes),
        );
        tokio::task::spawn_blocking(move || index.ready(asked))
    };
    look(1).await.expect("the look's run");
    let read = asking(&machine, ask.clone())
        .await
        .expect("the reader's run");
    assert_eq!(
        read["Ok"]["Hypha"]["record"]["title"],
        json!("Osprey, Here"),
        "this node's own record of it, asked of no machine: {read}"
    );
    // And where that look finds no quest in the folder, the index
    // holds none of it: left out once more, its README gone when
    // the folder next reads.
    disk.fault(OSPREY, Step::Folder, Errno::STALE);
    look(2).await.expect("the look's run");
    let again = asking(&alone, ask.clone()).await.expect("the reader's run");
    assert_eq!(
        again,
        json!({"Err": "this node can't read its store of hyphae now; ask again"}),
        "left out once more"
    );
    fs::remove_file(store.join(OSPREY).join("README.md")).expect("its README gone");
    disk.mend();
    look(3).await.expect("the look's run");
    let unheld = asking(&unlinked, ask).await.expect("the reader's run");
    assert_eq!(
        unheld,
        json!({"Err": "this node's index holds no such hypha"}),
        "one let go is no longer a store that can't be read"
    );
}

// Our council 000047 and its judge 000048 (F13, F14, F17), KP0L6A
// 777ca5d1: a look that stops writes no id it left out, so where a
// quest's record was refused a document of it was still sent, by
// the record from before, or refused in the store's other words;
// and no ask proved the look a document's refusal rests on. A
// room's node whose every folder faults asks no machine for any
// quest, as one that can't read its store asks none.
#[tokio::test]
async fn a_document_is_refused_as_its_record_is_where_the_index_cant_say_its_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = hanging(dir.path(), "\"fence\"");
    let store = dir.path().join("quests");
    fs::create_dir_all(store.join(OSPREY)).expect("the quest's folder");
    fs::write(store.join(OSPREY).join("README.md"), "# Osprey, Here\n").expect("its README");
    let (index, disk) = faulty(store.clone());
    // Before any look, so the one that leaves it out is the first
    // ask's own.
    disk.fault(OSPREY, Step::Folder, Errno::IO);
    let index = Arc::new(index);
    let documents = document::Documents::of(Some(store.clone()), Arc::clone(&index));
    machine.documents = Arc::new(documents);
    machine.hyphae = Arc::clone(&index);
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, _writing) = dialled(&machine, &carry).await;
    let mut alone = machine.clone();
    alone.lends_from = None;
    let cant = json!({"Err": "this node can't read its store of hyphae now; ask again"});
    let document = json!({"Hyphae": {"quest": OSPREY, "document": "README.md"}});

    let first = asking(&alone, document.clone()).await;
    assert_eq!(
        first.expect("the reader's run"),
        cant,
        "a document, a node's first ask, is refused by a look of its own"
    );

    // Every quest is read, and the disk then fails under each: the
    // look stops, the records it held standing.
    disk.mend();
    let began = Instant::now();
    let look = |minutes: u64| {
        let (index, asked) = (
            Arc::clone(&index),
            began + Duration::from_secs(60 * minutes),
        );
        tokio::task::spawn_blocking(move || index.ready(asked))
    };
    look(1).await.expect("the look's run");
    let read = asking(&alone, document.clone()).await;
    let read = read.expect("the reader's run");
    assert_eq!(
        read["Ok"]["Hypha"]["record"]["title"],
        json!("Osprey, Here"),
        "a document of a quest the index holds: {read}"
    );
    disk.fault(SKIFF, Step::Documents, Errno::IO);
    disk.fault(OSPREY, Step::Documents, Errno::IO);
    look(2).await.expect("the look's run");
    for (node, ask) in [
        (&alone, document.clone()),
        (&alone, json!({"Hyphae": {"quest": OSPREY}})),
        // A worker's node asks no machine either, for a quest of its own or
        // for one only that machine holds.
        (&machine, document),
        (&machine, json!({"Hyphae": {"quest": LATER}})),
    ] {
        let refused = asking(node, ask.clone()).await.expect("the reader's run");
        assert_eq!(refused, cant, "{ask} is refused, by no record from before");
    }
    assert_eq!(
        first_handed(&machine, &mut lines).await,
        json!(0),
        "unasked"
    );
}
