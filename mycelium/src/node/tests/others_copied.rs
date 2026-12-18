//! What reading the other machines costs a node whose store keeps a
//! row for each. A row outlives its machine, so a node that lends
//! machines by the day keeps many more rows of machines that left
//! than of machines that stay, and it reads the others many times a
//! second. So a row is judged where it is kept: the node's own row
//! and the row of a machine that left, by its own word or by the
//! node's, are copied for nobody, and the others read as they did.

use super::*;
use crate::store::folders::Folders;
use crate::store::folders::rows::COPIED;
use crate::store::folders::rows::tests::store;

/// Skiff's node in the work realm over `store`, with nothing given it
/// but a folder to keep its own under.
fn skiff_over(dir: &Path, store: Folders) -> Shared<Folders> {
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let node = (membership.hello(), dir.join("node.sock"));
    let (shared, _) = Shared::of(store, node, bare(dir.join("steer"), None), to_dial);
    shared
}

/// Keeps in `store` what a machine named `name` says of itself, which
/// leaves at `leaves`.
fn said(store: &Folders, name: &str, leaves: Option<jiff::Timestamp>) {
    let mut machine = placement::tests::machine(name, "linux", 32, &[]);
    machine.declared.as_mut().expect("declared").leaves_at = leaves;
    store.put_machine(&machine).expect("its word is kept");
}

/// The name of each of `machines`, in their order.
fn names(machines: &[facts::Machine]) -> Vec<&str> {
    machines.iter().map(|one| one.name.as_str()).collect()
}

/// How many machines tell skiff's node of a carry, in the cases of
/// what its carries cost it to read.
const TELLERS: usize = 12;

/// Keeps in `store` a row for each of [`TELLERS`] machines and a carry
/// each told skiff's node of, ordered now, and a row for three more
/// that told it of none. The names of those that told.
fn tellers(store: &Folders) -> Vec<String> {
    let at = jiff::Timestamp::now().to_string();
    for told_none in ["gull", "heron", "wren"] {
        said(store, told_none, None);
    }
    let teller = |n: usize| {
        let name = format!("tern-{n:02}");
        said(store, &name, None);
        let told = json!({
            "at": at, "by": "QN3P7B", "session": format!("s-{n:02}"), "address": "QN3P7B",
            "quest": "QEST-20261115-HARBOR", "from": name, "to": "skiff",
            "why": "it needs the camera", "left": true,
        });
        (store.put_told_carries(&name, &[told])).expect("what it told is kept");
        name
    };
    (0..TELLERS).map(teller).collect()
}

// A node listed every other machine anew for each machine that told
// it of a carry, to ask whether a link carries that one, at every
// build of its carries: a quarter of what one node spent on all its
// records, by a profile of it.
#[tokio::test]
async fn a_build_of_the_carries_copies_the_row_of_each_that_told_one_once() {
    let (dir, store, _claims) = store();
    let told = tellers(&store);
    let shared = skiff_over(dir.path(), store.clone());

    let copied = COPIED.get();
    let carries = shared.carry_records();
    assert_eq!(
        carries.len(),
        told.len(),
        "the carry each told of is shown, its link standing"
    );
    assert_eq!(
        COPIED.get() - copied,
        told.len(),
        "and the row of each is copied once, and no row of one that told none"
    );
}

// The minute's telling of the carries asks the same of each machine
// that told one, to let go of what one no link carried for a day
// told.
#[tokio::test]
async fn a_telling_of_the_carries_copies_the_row_of_each_that_told_one_once() {
    let (dir, store, _claims) = store();
    let told = tellers(&store);
    let shared = skiff_over(dir.path(), store.clone());

    let copied = COPIED.get();
    shared.tell_carries();
    assert_eq!(
        store.told_carries().len(),
        told.len(),
        "what each told stands, its link standing"
    );
    assert_eq!(
        COPIED.get() - copied,
        told.len(),
        "and the row of each is copied once, and no row of one that told none"
    );
}

// K205V7's read of home's node, 16 December: its store kept 216
// rows and it served 36 of them, and every ask for the others
// copied all 216 to drop 180.
#[tokio::test]
async fn a_row_the_others_leave_out_is_copied_for_nobody() {
    let (dir, store, _claims) = store();
    let now = jiff::Timestamp::now();
    let hour = jiff::SignedDuration::from_hours(1);
    said(&store, "skiff", None);
    said(&store, "kestrel", None);
    said(&store, "wren", Some(now + hour));
    // Osprey left by its own word, and tern by the node's, whatever
    // its own says.
    said(&store, "osprey", Some(now - hour));
    said(&store, "tern", Some(now + hour));
    store.mark_left("tern", now - hour);
    let shared = skiff_over(dir.path(), store.clone());

    let copied = COPIED.get();
    let others = shared.others();
    assert_eq!(names(&others), ["kestrel", "wren"], "those that stay");
    assert_eq!(
        COPIED.get() - copied,
        2,
        "and no row is copied but theirs: not the node's own, nor one that left"
    );
    let leaves = |name: &str| {
        let one = others.iter().find(|one| one.name == name);
        one.and_then(|one| one.declared.as_ref()?.leaves_at)
    };
    assert_eq!(
        (leaves("kestrel"), leaves("wren")),
        (None, Some(now + hour)),
        "each leaving when its own row says"
    );
}

// The node's word that a machine left is laid on what is answered
// and never on the row kept, so a row is judged by the word as it
// stands at each ask.
#[tokio::test]
async fn a_row_is_judged_by_the_nodes_word_as_it_stands_at_each_ask() {
    let (dir, store, _claims) = store();
    let now = jiff::Timestamp::now();
    let hour = jiff::SignedDuration::from_hours(1);
    said(&store, "kestrel", None);
    said(&store, "tern", Some(now + hour));
    // Gull declares nothing, so it has no leaving to read left by.
    let mut gull = placement::tests::machine("gull", "linux", 32, &[]);
    gull.declared = None;
    store.put_machine(&gull).expect("its word is kept");
    let shared = skiff_over(dir.path(), store.clone());
    assert_eq!(names(&shared.others()), ["gull", "kestrel", "tern"]);

    store.mark_left("tern", now - hour);
    store.mark_left("gull", now - hour);
    let copied = COPIED.get();
    let others = shared.others();
    assert_eq!(
        (names(&others), COPIED.get() - copied),
        (vec!["gull", "kestrel"], 2),
        "one the node said left is copied no more, but where it declares nothing"
    );
    assert_eq!(
        others[0].state,
        Readiness::Unreachable,
        "and that one reads out of reach, as it did"
    );

    store.forget_left("tern");
    let copied = COPIED.get();
    let others = shared.others();
    assert_eq!(
        (names(&others), COPIED.get() - copied),
        (vec!["gull", "kestrel", "tern"], 3),
        "and one whose leaving the node let go of is copied again"
    );
    let tern = others[2].declared.as_ref().expect("declared");
    assert_eq!(tern.leaves_at, Some(now + hour), "as its row says it");
}
