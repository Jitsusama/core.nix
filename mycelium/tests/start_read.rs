//! The messages a store holds, read as a node reads them when it
//! starts: what stands in memory while they are read is what is made
//! of them and little more. A message's file is read as the whole of
//! what it says and a message is made of that, so a read that kept
//! every file's whole until the last message was made held a day of
//! messages twice over. The files are laid in the shape a busy realm's
//! are, some 1,200 bytes each and most of that their text, and the
//! test says what it measured:
//!
//! ```sh
//! nix develop -c cargo test --release --test start_read -- --nocapture
//! ```
//!
//! The memory is counted by an allocator of this test's own, which only
//! a program of its own may hold, so this is a test of its own.

use std::sync::atomic::Ordering;

use mycelium::mesh;
use mycelium::node::abreast;
use mycelium::store::Store;
use mycelium::store::folders::Folders;
use serde_json::json;

use counting::{HELD, PEAK, thread_time};

/// How many messages are read: enough that several readers read them
/// at once, as a node's read at its start is made.
const MANY: usize = 10_000;

/// How many of them are read again to be timed: few enough that their
/// asker reads them alone, so its own thread's time is the whole of
/// the read's.
const FEW: usize = 500;

/// How many bytes a message's text holds: 980 of the 1,183 a file came
/// to, counted over the three thousand newest of a busy realm's.
const TEXT: usize = 980;

/// The system's allocator, counting what is held and the most held.
#[path = "realm/counting.rs"]
mod counting;

#[test]
fn a_starts_read_of_ten_thousand_messages_holds_little_more_than_what_it_makes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    let (ids, bytes) = laid(&store);

    let before = HELD.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let made = abreast::made(&store, &ids, |_, said| mesh::message(&said));
    let most = PEAK.load(Ordering::Relaxed).saturating_sub(before);
    let held = HELD.load(Ordering::Relaxed).saturating_sub(before);

    let few = ids.get(..FEW).expect("more than a few were laid");
    let begun = thread_time();
    let again = abreast::made(&store, few, |_, said| mesh::message(&said));
    let took = thread_time().saturating_sub(begun);
    assert_eq!(again.len(), FEW, "each file read again makes a message");
    eprintln!(
        "{MANY} messages of {} bytes a file: {most} bytes at most while read, {held} held \
         once read, {} and {} a message; one read and made in {:?} of its reader's time",
        bytes / MANY,
        most / MANY,
        held / MANY,
        took / u32::try_from(FEW).expect("a few"),
    );

    assert_eq!(made.len(), MANY, "a message is made of each file");
    assert!(
        made.iter().map(|message| &message.id).eq(ids.iter()),
        "the messages are answered in the order of their ids"
    );
    assert!(
        most <= held + held / 2,
        "{most} bytes stood while {MANY} messages were read, over half as much again as the \
         {held} the read answers: a file's whole is to stand only while its message is made"
    );
}

/// Lays [`MANY`] messages in `store`, each sent a millisecond after the
/// one before and answering it, as a realm's talk does: their ids, in
/// the order they were sent, and how many bytes their files come to.
/// An id opens with when its message was sent, in milliseconds since
/// the epoch.
fn laid(store: &Folders) -> (Vec<String>, usize) {
    let text = "word ".repeat(TEXT / 5);
    let mut bytes = 0;
    let mut ids: Vec<String> = Vec::with_capacity(MANY);
    for nth in 0..MANY {
        let id = format!("18{nth:011}-OSPREY01-1-{nth:08x}");
        let said = json!({
            "v": 1, "id": id, "at": "2027-01-15T08:00:00.000Z", "from": "OSPREY01",
            "to": ["@4UHC5Q"], "intent": "fyi", "text": text, "pid": 1, "re": ids.last(),
        });
        bytes += said.to_string().len();
        assert!(store.put_message(&id, &said).expect("put"), "newly put");
        ids.push(id);
    }
    (ids, bytes)
}
