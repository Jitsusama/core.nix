//! When a node's looks to ease its own machine begin: once it has
//! read the sessions it holds, and not before.
//!
//! Until 15 December 2026 the looks began as the node started,
//! beside its first reading of its sessions, so a look could come
//! first. Such a look of a machine told to empty named no session
//! there and kept that as what the machine says of emptying, which
//! a program about to stop the machine reads as leave to.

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

/// Whether a look is kept in the file `day` within [`HELD`] of now,
/// and how many reads `begins` was told of by then, letting `reads`
/// go once a look is kept or that long has passed. Asked off the
/// test's thread, which is the node's and has to run for a look to
/// be kept.
fn kept_while_held(day: &Path, reads: ReadsHeld, begins: &Receiver<()>) -> (bool, usize) {
    let until = Instant::now() + HELD;
    let mut kept = false;
    while !kept && Instant::now() < until {
        std::thread::park_timeout(Duration::from_millis(5));
        kept = day.exists();
    }
    let told = begins.try_iter().count();
    drop(reads);
    (kept, told)
}

// The node's first reading of its sessions is held before the node
// starts, as a disk too busy to open their folder holds it. No look
// is kept while it is held, and the first is kept once it is let go.
//
// A node reads its store on its own thread too, as it starts, to
// mark the machines none claims, and for the fences its sessions
// show. Those reads pass, so that thread runs what it would: only
// the reading it makes away from it, of its sessions, waits. More
// than one read begun while held says the thread ran: held at its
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

    let today = jiff::Timestamp::now().strftime("%Y-%m-%d");
    let day = folder.join(format!("{today}.jsonl"));
    let early = tokio::task::spawn_blocking(move || kept_while_held(&day, reads, &begins));
    let (kept, told) = early.await.expect("the wait runs to its end");
    assert!(
        !kept,
        "a look was kept while the node's first reading of its sessions was held"
    );
    assert!(
        told > 1,
        "the node's own thread read on while that reading was held: {told} begun"
    );
    let line = first_easing(&folder).await;
    assert!(
        line["at"].is_string(),
        "and its first look is kept once the reading is let go: {line}"
    );
    stop.send(()).expect("the node still runs");
    node.await.expect("the node ends").expect("the node ran");
}
