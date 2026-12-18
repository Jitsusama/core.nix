//! What a write of the file of what moved in the claims costs, and
//! what a store apart reads of it after, by the system's own count
//! of the bytes a thread writes and reads: a write lays what moved
//! since the write before, and a reader reads on from where it last
//! stood, where each cost the file whole. A system that keeps no
//! such count for a thread runs none of these.

use std::collections::BTreeSet;
use std::fs;

use super::{apart, linked, marked_twice, moved, sent, together};
use crate::store::Store;
use crate::store::folders::Folders;

/// How many bytes this thread has asked its system to read, as
/// `rchar`, or to write, as `wchar`: the system's own count for the
/// thread, which a store's calls read and write on.
fn counted(which: &str) -> u64 {
    let counts = fs::read_to_string("/proc/thread-self/io").expect("the thread's counts are read");
    let named = |line: &str| Some(line.strip_prefix(which)?.strip_prefix(": ")?.to_owned());
    let count = counts.lines().find_map(named).expect("the count is named");
    count.parse().expect("it is a number")
}

/// Has `store` say some seven thousand bytes of each of twenty
/// machines under links of their own, which this answers with the
/// ids each holds back: each held back 400 messages as its record
/// was written whole, and has let half of them go since.
fn long(store: &Folders) -> (Vec<crate::store::Claim>, Vec<String>) {
    let machines: Vec<String> = (0..20).map(|nth| format!("tern-{nth:02}")).collect();
    let links = machines.iter().map(|machine| linked(store, machine));
    let links = links.collect();
    let ids = sent(store, 400);
    let keep = |held: &[String]| {
        let held: BTreeSet<String> = held.iter().cloned().collect();
        for machine in &machines {
            let kept = store.keep_held_back(machine, &held, 0);
            kept.expect("what is held back is kept");
        }
    };
    keep(&ids);
    store.write_together().expect("each record written whole");
    keep(&ids[200..]);
    (links, ids[200..].to_vec())
}

// A hundred and forty thousand bytes are said of twenty machines,
// and a minute moves one mark, and then one message of one machine:
// each write is held to a thousand bytes, where the file made anew
// cost all it holds.
#[test]
fn a_write_of_what_moved_costs_what_moved_since_the_write_before() {
    let (dir, store, claims) = together();
    let (_links, ids) = long(&store);
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.write_together().expect("written out");
    store.mark_linked("tern", 3_000).expect("marked once more");
    let before = counted("wchar");
    store.write_together().expect("written out again");
    let wrote = counted("wchar") - before;
    assert!(
        wrote < 1_000,
        "a mark that moved is written out in its own bytes: {wrote}"
    );
    let held: BTreeSet<String> = ids[1..].iter().cloned().collect();
    let kept = store.keep_held_back("tern-00", &held, 0);
    kept.expect("one message more is let go");
    let before = counted("wchar");
    store.write_together().expect("written out a third time");
    let wrote = counted("wchar") - before;
    assert!(
        wrote < 1_000,
        "and one message let go in the bytes that say it went: {wrote}"
    );
    let whole = fs::metadata(moved(&claims)).expect("the file stands");
    assert!(
        whole.len() > 100_000,
        "with the file as long as what it says of each machine: {}",
        whole.len()
    );
    let apart = apart(&dir);
    assert_eq!(
        (apart.linked_until("tern"), apart.held_back("tern-00", 0)),
        (Some(3_000), held),
        "and a store apart reads each as it was last kept"
    );
}

// The same file, read once by a store apart: what it reads after
// one mark moves is held to four thousand bytes, the entry laid and
// the few bytes before it that it knows the file by, where a file
// made anew was read whole.
#[test]
fn a_store_apart_reads_on_from_where_it_last_read_the_file() {
    let (dir, store, claims) = together();
    let (_links, ids) = long(&store);
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.write_together().expect("written out");
    let apart = apart(&dir);
    assert_eq!(
        apart.linked_until("tern"),
        Some(2_000),
        "a store apart reads the file"
    );
    store.mark_linked("tern", 3_000).expect("marked once more");
    store.write_together().expect("written out again");
    let before = counted("rchar");
    let read = apart.linked_until("tern");
    let cost = counted("rchar") - before;
    assert_eq!(read, Some(3_000), "and the mark that moved since");
    assert!(
        cost < 4_000,
        "for the bytes laid since it last read, not the file's: {cost}"
    );
    let held: BTreeSet<String> = ids.into_iter().collect();
    assert_eq!(
        apart.held_back("tern-19", 0),
        held,
        "with what it read before still laid over each record"
    );
}
