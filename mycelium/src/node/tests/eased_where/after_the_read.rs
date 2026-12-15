//! When a node's looks to ease its own machine begin: once it has
//! read the sessions it holds, and not before.
//!
//! A look that comes before that reading finds no session read. Of
//! a machine told to empty it names none there and keeps that as
//! what the machine says of emptying, which a program about to stop
//! the machine reads as leave to.

use std::collections::BTreeSet;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use super::super::*;
use crate::store::memory::ReadsHeld;

/// How long a look is waited for while the reading is held. A node
/// that begins its looks beside the reading keeps its first within a
/// few of its ten milliseconds; one that waits keeps none however
/// long this is.
const HELD: Duration = Duration::from_secs(1);

/// How many of the two reads waited for `begins` was told of, each
/// within [`PATIENCE`], and whether a look is kept in `folder` within
/// [`HELD`] of the second, letting `reads` go once a look is kept or
/// that long has passed. A look kept is any file there, whatever day
/// names it, so a wait that crosses midnight reads no absence in a
/// file no look writes. A read is waited for as long as a loaded
/// machine may need, and the look's absence alone is read of a short
/// clock, which load can't turn red. Asked off the test's thread,
/// which is the node's and has to run for a look to be kept.
fn kept_while_held(folder: &Path, reads: ReadsHeld, begins: &Receiver<()>) -> (usize, bool) {
    let told = (0..2)
        .filter(|_| begins.recv_timeout(PATIENCE).is_ok())
        .count();
    let until = Instant::now() + HELD;
    let mut kept = false;
    while !kept && Instant::now() < until {
        std::thread::park_timeout(Duration::from_millis(5));
        kept = fs::read_dir(folder).is_ok_and(|mut files| files.next().is_some());
    }
    drop(reads);
    (told, kept)
}

// The node's first reading of its sessions is held before the node
// starts, as a disk too busy to open their folder holds it. No look
// is kept while it is held, and the first is kept once it is let go.
//
// A node reads its store on its own thread too, as it starts, to
// mark the machines none claims, and for the fences its sessions
// show. Those reads pass, so that thread runs what it would: only
// the reading it makes away from it, of its sessions, waits. A
// second read begun while held says the thread ran: held at its
// first, it would begin no second, and a node that stood still
// would keep no look whenever its looks begin.
#[tokio::test]
async fn a_node_begins_no_look_to_ease_before_it_has_read_its_sessions() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let folder = dir.path().join("eases");
    let store = Memory::default();
    Memory::pass_reads_here();
    let (begin, begins) = std::sync::mpsc::channel();
    let reads = store.hold_presences(begin);
    let given = Given {
        eases: Some(Eases {
            folder: folder.clone(),
            every: Duration::from_millis(10),
            carries: false,
            sleeps: None,
            onto: BTreeSet::new(),
            daily: ease::DAILY,
        }),
        carries: dir.path().join("carries.jsonl"),
        ..bare(dir.path().join("steer"), None)
    };
    let (stop, node) = alone_with(&store, &socket, given);

    let eases = folder.clone();
    let early = tokio::task::spawn_blocking(move || kept_while_held(&eases, reads, &begins));
    let (told, kept) = early.await.expect("the wait runs to its end");
    assert_eq!(
        told, 2,
        "the node's own thread reads on while its first reading of its sessions is held"
    );
    assert!(
        !kept,
        "a look was kept while the node's first reading of its sessions was held"
    );
    let line = first_easing(&folder).await;
    assert!(
        line["at"].is_string(),
        "and its first look is kept once the reading is let go: {line}"
    );
    stop.send(()).expect("the node still runs");
    node.await.expect("the node ends").expect("the node ran");
}
