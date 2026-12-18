//! A claim let go by a store that writes what moved in its claims
//! together, and what a store apart reads after it: each record as
//! it was written whole, whatever the file of what moved holds of
//! the whole before it, and with nothing of that machine in the
//! file where a word it held follows the whole that lies there.
//! The file waits its turn through a claim let go and is taken
//! away once nothing is said of any machine, and a record of what
//! was held back is written whole only where it doesn't lie so,
//! through a link's end and the next link's first write-out.

use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::super::held::{MINUTE, kept_sent};
use super::{
    apart, held_since, hold_since, linked, marked_twice, moved, sent, tally, text, together,
    written,
};
use crate::facts::Machine;
use crate::store::Store;
use crate::store::folders::Folders;
use crate::store::folders::together::older_here;

/// `tern` as it says itself measured at `minute`.
fn measured(minute: u64) -> Machine {
    let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    tern.measured_at = format!("2026-10-29T06:{minute:02}:00Z");
    tern
}

/// When `store` says `tern` was measured.
fn measured_at(store: &Folders) -> Option<String> {
    let machines = store.machines();
    let tern = machines.into_iter().find(|one| one.name == "tern");
    tern.map(|tern| tern.measured_at)
}

/// Which file the record `name` of `claims` is, and when it was
/// last written: another write of it makes another file.
fn file_of(claims: &Path, name: &str) -> (u64, SystemTime) {
    let found = fs::metadata(claims.join(name)).expect("the record is there");
    (found.ino(), found.modified().expect("it says when"))
}

/// Three messages kept in `store`, each sent three hours ago, by
/// their ids: older than the hour of any record kept now.
fn sent_long_ago(store: &Folders) -> Vec<String> {
    (0..3)
        .map(|nth| kept_sent(store, 180 * MINUTE, nth))
        .collect()
}

// The file is put back as it lay before the claim was let go, so it
// holds a word of each of the five records that follows the whole
// before the one lying there: what a file left to its turn holds.
#[test]
fn a_word_the_file_holds_of_a_record_written_whole_since_is_passed_over() {
    let (dir, store, claims) = together();
    let link = linked(&store, "tern");
    let (old, ids) = (sent_long_ago(&store), sent(&store, 5));
    store.mark_linked("tern", 1_000).expect("marked");
    store.put_tally("tern", &tally(7)).expect("tallied");
    store.put_machine(&measured(1)).expect("measured");
    store.put_machine(&measured(2)).expect("measured again");
    hold_since(&store, &[old.clone(), ids.clone()].concat(), 0);
    store.write_together().expect("written out");
    store.mark_linked("tern", 2_000).expect("marked again");
    store.put_tally("tern", &tally(8)).expect("tallied again");
    store
        .put_machine(&measured(3))
        .expect("measured a third time");
    hold_since(&store, &[&old[1..], &ids[1..]].concat(), 0);
    store.write_together().expect("written out again");
    let filed = fs::read(moved(&claims)).expect("the file is read");
    let says = String::from_utf8_lossy(&filed);
    for ending in [".linked", ".sent", ".machine", ".held", ".heldlong"] {
        assert!(
            says.contains(&format!("\"tern{ending}\"")),
            "the file holds a word of tern{ending}: {says}"
        );
    }
    store
        .mark_linked("tern", 3_000)
        .expect("marked a third time");
    store
        .put_tally("tern", &tally(9))
        .expect("tallied a third time");
    store
        .put_machine(&measured(4))
        .expect("measured a fourth time");
    let last = [&old[2..], &ids[2..]].concat();
    hold_since(&store, &last, 0);
    drop(link);
    fs::write(moved(&claims), &filed).expect("the file is put back as it lay");
    let apart = apart(&dir);
    assert_eq!(
        (apart.linked_until("tern"), apart.tally("tern")),
        (Some(3_000), Some(tally(9))),
        "the mark and the tally read as they were written whole"
    );
    assert_eq!(
        measured_at(&apart),
        Some(measured(4).measured_at),
        "and the machine's record"
    );
    assert_eq!(
        held_since(&apart, 0),
        last,
        "and what is held back, with what is older beside it"
    );
}

// The mark comes back to what its whole says once the file holds a
// word of it, so that word follows the very whole that lies there
// and a store apart would lay it over: the file can't wait.
#[test]
fn a_record_let_go_as_its_whole_says_under_a_word_of_the_file_has_the_file_written_at_once() {
    let (dir, store, claims) = together();
    let (link, _other) = (linked(&store, "tern"), linked(&store, "kestrel"));
    marked_twice(&store, &claims);
    store.mark_linked("kestrel", 1_000).expect("marked");
    store.mark_linked("kestrel", 2_000).expect("marked again");
    store.write_together().expect("written out");
    store
        .mark_linked("tern", 1_000)
        .expect("marked as its record says");
    store.put_tally("tern", &tally(7)).expect("tallied");
    store.put_tally("tern", &tally(8)).expect("tallied again");
    drop(link);
    let said = text(&claims, "moved.together");
    assert!(
        said.contains("\"kestrel.linked\"") && !said.contains("\"tern."),
        "the file is written with nothing of that machine: {said}"
    );
    assert_eq!(
        apart(&dir).linked_until("tern"),
        Some(1_000),
        "so a store apart reads the mark as its record says"
    );
}

// Links end together as a node stops, and as a network drops, and
// each ends with its claim. Written for each, the file was made
// anew 64 times in six minutes that ended as one node stopped.
#[test]
fn claims_let_go_one_after_another_leave_the_file_of_what_moved_to_its_turn() {
    let (dir, store, claims) = together();
    let names = ["tern", "kestrel", "osprey", "skiff"];
    let mut links: Vec<_> = names.iter().map(|name| linked(&store, name)).collect();
    for name in names {
        store.mark_linked(name, 1_000).expect("marked");
        store.mark_linked(name, 2_000).expect("marked again");
    }
    store.write_together().expect("written out");
    for name in names {
        store.mark_linked(name, 3_000).expect("marked once more");
    }
    let mut lies = written(&claims);
    assert!(lies.is_some(), "the file holds a word of each of the four");
    let mut writes = 0;
    for _ in 0..3 {
        drop(links.remove(0));
        let now = written(&claims);
        writes += usize::from(now != lies);
        lies = now;
    }
    assert_eq!(writes, 0, "three claims let go write the file for none");
    let apart = apart(&dir);
    let read: Vec<_> = names.iter().map(|name| apart.linked_until(name)).collect();
    assert_eq!(
        read,
        [Some(3_000), Some(3_000), Some(3_000), Some(2_000)],
        "a store apart reads each record let go as it was written whole, and the one \
         linked still as the file last said it"
    );
    older_here(Duration::from_secs(60));
    assert_eq!(store.linked_until("skiff"), Some(3_000), "read by the node");
    let said = text(&claims, "moved.together");
    assert!(
        written(&claims) != lies && said.contains("\"skiff.linked\"") && !said.contains("tern"),
        "the file is written at its turn, with nothing of a machine let go: {said}"
    );
    assert_eq!(apart.linked_until("skiff"), Some(3_000), "and read apart");
    drop(links);
    assert_eq!(
        written(&claims),
        None,
        "the last claim let go takes the file away, as a node that stops leaves none"
    );
}

// What is older than the hour stands as it was through a link's end
// and the next link's beginning, where only the hour's record moved:
// some 70 KB a machine on one node, written twice for each link that
// came again.
#[test]
fn what_is_older_than_the_hour_is_written_whole_only_where_it_doesnt_lie_so() {
    let (dir, store, claims) = together();
    let link = linked(&store, "tern");
    let (old, ids) = (sent_long_ago(&store), sent(&store, 5));
    hold_since(&store, &[old.clone(), ids.clone()].concat(), 0);
    store.write_together().expect("written out");
    let older = file_of(&claims, "tern.heldlong");
    let left = [&old[..], &ids[1..]].concat();
    hold_since(&store, &left, 0);
    drop(link);
    assert_eq!(
        file_of(&claims, "tern.heldlong"),
        older,
        "a claim let go leaves what is older as it lies, only the hour's having moved"
    );
    let _link = linked(&store, "tern");
    assert_eq!(held_since(&store, 0), left, "the next link reads both");
    hold_since(&store, &left, 0);
    store.write_together().expect("written out by the next");
    assert_eq!(
        file_of(&claims, "tern.heldlong"),
        older,
        "and that link's first write-out leaves it too"
    );
    let fewer = [&old[1..], &ids[1..]].concat();
    hold_since(&store, &fewer, 0);
    store.write_together().expect("written out again");
    assert_eq!(
        (
            file_of(&claims, "tern.heldlong"),
            held_since(&apart(&dir), 0)
        ),
        (older, fewer),
        "one of it let go is said of the record found lying, and read apart"
    );
}
