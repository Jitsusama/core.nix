//! What moves in the claims folder each minute, held by a store told
//! to write it together and written out in one file: a link's mark,
//! its tally and what it holds back are each kept again each minute,
//! and each keep made a file anew. Such a store leaves the records
//! as they lie, reads what it holds in memory, writes all that moved
//! out together once the oldest of it has waited its time and when
//! it is asked to, and writes a machine's records whole as its claim
//! is taken and as it is let go, and at each keep while it holds no
//! claim of that machine; a store apart reads the records
//! with what the file says of them laid over, and so reads late
//! until the file is written; and a node that starts over what a
//! killed one left reads the records as the file last said them.
//! The file is held to a bound: past it, once it is written, the
//! records of what is held back that it says most of are written
//! whole, most first and each alone, where the store holds their
//! machine's claim and a whole takes enough out of the file.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::held::{MINUTE, kept, kept_sent, now};
use crate::link::tally::Tally;
use crate::store::Store;
use crate::store::folders::Folders;
use crate::store::folders::together::{holds_here, older_here, unwritten_for_here};

/// A store that writes what moves in its claims together, over
/// folders of its own, and its claims folder.
pub(super) fn together() -> (tempfile::TempDir, Folders, PathBuf) {
    let (dir, store, claims, _) = kept();
    (dir, store.writing_together(), claims)
}

/// Another store over the folders in `dir`, as a process apart from
/// the node opens one.
pub(super) fn apart(dir: &tempfile::TempDir) -> Folders {
    let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
    Folders::open(&mesh, &claims).expect("the folders open again")
}

/// The claim of `machine` taken by `store`, as a link with that
/// machine holds it for as long as it runs.
pub(super) fn linked(store: &Folders, machine: &str) -> crate::store::Claim {
    let claim = store.claim(machine).expect("the claim is asked");
    claim.expect("the claim is free")
}

/// A copy of the folders in `dir` as they lie now, which is what a
/// node killed now leaves: nothing of the store over them is
/// dropped, and no claim is held over the copy.
fn killed(dir: &tempfile::TempDir) -> tempfile::TempDir {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).expect("a folder is made");
        for entry in fs::read_dir(from).expect("a folder is listed") {
            let entry = entry.expect("an entry is read");
            let (from, to) = (entry.path(), to.join(entry.file_name()));
            if entry.file_type().expect("its kind is read").is_dir() {
                copy(&from, &to);
            } else {
                fs::copy(&from, &to).expect("a file is copied");
            }
        }
    }
    let left = tempfile::tempdir().expect("a folder of its own");
    copy(dir.path(), left.path());
    left
}

/// Where what moved in `claims` is written out.
pub(super) fn moved(claims: &Path) -> PathBuf {
    claims.join("moved.together")
}

/// What the file `name` of `claims` holds, as text.
fn text(claims: &Path, name: &str) -> String {
    let bytes = fs::read(claims.join(name)).expect("the file is read");
    String::from_utf8(bytes).expect("it is text")
}

/// Which file holds what moved in `claims`, and when it was last
/// written: another write of it makes another file.
fn written(claims: &Path) -> Option<(u64, SystemTime)> {
    let found = fs::metadata(moved(claims)).ok()?;
    Some((found.ino(), found.modified().ok()?))
}

/// A tally of a link made at `since`.
fn tally(since: i64) -> Tally {
    Tally {
        since,
        ..Tally::default()
    }
}

/// Has `store` mark `tern` linked until 1,000 and then until 2,000:
/// the first mark makes the record, and the second is held to
/// leaving it as it lies.
fn marked_twice(store: &Folders, claims: &Path) {
    store.mark_linked("tern", 1_000).expect("marked");
    store.mark_linked("tern", 2_000).expect("marked again");
    assert_eq!(
        text(claims, "tern.linked"),
        "1000",
        "a mark made again leaves its record as it lies"
    );
}

#[test]
fn a_mark_and_a_tally_kept_again_leave_their_records_as_they_lie() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.put_tally("tern", &tally(7)).expect("kept");
    let first = text(&claims, "tern.sent");
    store.put_tally("tern", &tally(8)).expect("kept again");
    assert_eq!(
        text(&claims, "tern.sent"),
        first,
        "a tally kept again leaves its record as it lies"
    );
    assert_eq!(
        (store.linked_until("tern"), store.tally("tern")),
        (Some(2_000), Some(tally(8))),
        "the store reads each as it last kept it"
    );
    store.write_together().expect("written out");
    let apart = apart(&dir);
    assert_eq!(
        (apart.linked_until("tern"), apart.tally("tern")),
        (Some(2_000), Some(tally(8))),
        "and a store apart reads them so once they are written out"
    );
    assert_eq!(
        text(&claims, "tern.linked"),
        "1000",
        "with the records still as they lay"
    );
}

#[test]
fn a_store_apart_reads_late_until_what_moved_is_written_out() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    let apart = apart(&dir);
    assert_eq!(
        apart.linked_until("tern"),
        Some(1_000),
        "a store apart reads the record as it was written whole"
    );
    store.write_together().expect("written out");
    assert_eq!(
        apart.linked_until("tern"),
        Some(2_000),
        "and what moved since once that is written out"
    );
}

// The write is armed by a move alone: a store with nothing
// unwritten writes nothing, however long it stands. The time a word
// waits is the store's own here, and this thread reads the word as
// older than the clock says: half a minute, and then a minute.
#[test]
fn what_moved_is_written_out_once_the_oldest_of_it_is_a_minute_old_and_nothing_after() {
    let (_dir, store, claims) = together();
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    older_here(Duration::from_secs(30));
    assert_eq!(store.linked_until("tern"), Some(2_000), "read from memory");
    assert_eq!(
        written(&claims),
        None,
        "what moved half a minute ago is held unwritten"
    );
    older_here(Duration::from_secs(60));
    assert_eq!(store.linked_until("tern"), Some(2_000), "read again");
    let first = written(&claims);
    assert!(
        first.is_some(),
        "the store's next call once it is a minute old wrote it out"
    );
    assert_eq!(store.linked_until("tern"), Some(2_000), "and again");
    assert_eq!(
        written(&claims),
        first,
        "a store with nothing unwritten writes nothing"
    );
}

// A link ends with its claim, and a node that stops ends each link:
// so one that stops in order leaves each record saying everything,
// for a link apart that claims the machine next and for a build
// that knows nothing of the file.
#[test]
fn a_claim_let_go_writes_its_machines_records_whole() {
    let (dir, store, claims) = together();
    let (claim, _other) = (linked(&store, "tern"), linked(&store, "kestrel"));
    marked_twice(&store, &claims);
    store.mark_linked("kestrel", 1_000).expect("marked");
    store.mark_linked("kestrel", 2_000).expect("marked again");
    drop(claim);
    assert_eq!(
        text(&claims, "tern.linked"),
        "2000",
        "the machine's record says everything once its claim is let go"
    );
    let said = text(&claims, "moved.together");
    assert!(
        said.contains("\"kestrel.linked\"") && !said.contains("\"tern.linked\""),
        "and what else moved is written out, with nothing of that machine: {said}"
    );
    assert_eq!(
        apart(&dir).linked_until("kestrel"),
        Some(2_000),
        "which a store apart reads"
    );
}

// A claim is taken for a moment by more than links: each second,
// to look whether a machine's link stands. And a link apart may
// hold a machine's claim and write its records. So only under its
// own claim does the store say what moved, and a claim that nothing
// was said under is let go at the cost of no write.
#[test]
fn a_machine_under_no_claim_of_the_stores_is_kept_whole() {
    unwritten_for_here(Duration::from_secs(3_600));
    let (_dir, store, claims) = together();
    let link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.mark_linked("kestrel", 1_000).expect("marked");
    store.mark_linked("kestrel", 2_000).expect("marked again");
    assert_eq!(
        text(&claims, "kestrel.linked"),
        "2000",
        "a mark of a machine whose claim the store doesn't hold is written whole"
    );
    drop(linked(&store, "kestrel"));
    assert_eq!(
        (written(&claims), text(&claims, "tern.linked").as_str()),
        (None, "1000"),
        "a claim taken and let go that nothing was said under writes nothing"
    );
    drop(link);
    assert_eq!(
        (written(&claims), text(&claims, "tern.linked").as_str()),
        (None, "2000"),
        "and the link's own, let go, leaves its record whole and nothing said"
    );
}

#[test]
fn a_whole_another_hand_wrote_is_read_as_it_lies() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.write_together().expect("written out");
    fs::write(claims.join("tern.linked"), "5000").expect("another hand writes the record");
    assert_eq!(
        (store.linked_until("tern"), apart(&dir).linked_until("tern")),
        (Some(5_000), Some(5_000)),
        "what was said of the whole that stood is laid over no other"
    );
    store.mark_linked("tern", 6_000).expect("marked over it");
    assert_eq!(
        store.linked_until("tern"),
        Some(6_000),
        "a mark after it is read"
    );
    assert_eq!(
        text(&claims, "tern.linked"),
        "5000",
        "and is said of the whole that now stands, which lies as it was"
    );
}

/// The ids of `count` messages kept in `store`, each sent a minute
/// ago.
fn sent(store: &Folders, count: usize) -> Vec<String> {
    (0..count)
        .map(|nth| kept_sent(store, MINUTE, nth))
        .collect()
}

/// Has `store` keep `ids` as held back from `tern`, of the messages
/// sent since `since`.
fn hold_since(store: &Folders, ids: &[String], since: i64) {
    let ids: BTreeSet<String> = ids.iter().cloned().collect();
    let kept = store.keep_held_back("tern", &ids, since);
    kept.expect("what is held back is kept");
}

/// Has `store` keep `ids` as held back from `tern`, of the messages
/// of the last hour.
fn hold(store: &Folders, ids: &[String]) {
    hold_since(store, ids, now() - 50 * MINUTE);
}

/// What `store` reads as held back from `tern` of the messages
/// sent since `since`, in the order of the ids.
fn held_since(store: &Folders, since: i64) -> Vec<String> {
    store.held_back("tern", since).into_iter().collect()
}

/// What `store` reads as held back from `tern`, in the order of the
/// ids.
fn held(store: &Folders) -> Vec<String> {
    held_since(store, now() - 50 * MINUTE)
}

// A node's keeps each list the hour for themselves, a minute apart,
// so when the hour was listed moves at each: here eleven seconds lie
// between the two, past what two keeps share a listing for. A
// message sent after the first listing is held back only by a
// reader that takes the second's time with what else moved.
#[tokio::test(start_paused = true)]
async fn what_was_held_back_is_said_by_what_moved_since_its_record() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let mut ids = sent(&store, 2);
    hold(&store, &ids);
    store.write_together().expect("written out");
    let whole = text(&claims, "tern.held");
    tokio::time::advance(Duration::from_secs(11)).await;
    // The clock's own millisecond passes, so the next message says
    // it was sent after the hour was first listed.
    std::thread::sleep(Duration::from_millis(2));
    ids.push(kept_sent(&store, 0, 9));
    hold(&store, &ids);
    assert_eq!(held(&store), ids, "the store reads what it last kept");
    let apart = apart(&dir);
    assert_eq!(
        held(&apart),
        ids[..2],
        "a store apart reads the record as it was written whole"
    );
    store.write_together().expect("written out again");
    assert_eq!(
        text(&claims, "tern.held"),
        whole,
        "a message more held back leaves the record as it lies"
    );
    assert_eq!(
        held(&apart),
        ids,
        "and a store apart reads it with what moved laid over, the listing's time too"
    );
}

// What is older than the hour is kept beside the hour's record, and
// is said by what moved as that is. A store that starts over what a
// killed one left reads both so, and writes neither until the
// machine's claim is taken.
#[test]
fn what_is_older_than_the_hour_is_said_by_what_moved_too() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let old: Vec<String> = (0..3)
        .map(|nth| kept_sent(&store, 180 * MINUTE, nth))
        .collect();
    let ids = sent(&store, 5);
    hold_since(&store, &[old.clone(), ids.clone()].concat(), 0);
    store.write_together().expect("written out");
    let wholes = (text(&claims, "tern.held"), text(&claims, "tern.heldlong"));
    assert!(
        old.iter().all(|id| wholes.1.contains(id)),
        "a message three hours old is kept as older than the hour: {}",
        wholes.1
    );
    let left = [&old[1..], &ids[1..]].concat();
    hold_since(&store, &left, 0);
    store.write_together().expect("written out again");
    assert_eq!(
        (text(&claims, "tern.held"), text(&claims, "tern.heldlong")),
        wholes,
        "one let go of each leaves both records as they lie"
    );
    assert_eq!(
        held_since(&apart(&dir), 0),
        left,
        "and a store apart reads each with what moved laid over"
    );
    let after = killed(&dir);
    let claims = after.path().join("claims");
    let started = apart(&after).writing_together();
    assert_eq!(
        (held_since(&started, 0), text(&claims, "tern.heldlong")),
        (left.clone(), wholes.1),
        "a store that starts reads them so and writes nothing"
    );
    let claim = started.claim("tern").expect("the claim is asked");
    assert!(claim.is_some(), "the claim is taken");
    assert!(
        !text(&claims, "tern.heldlong").contains(&old[0]),
        "the claim taken has what moved written into the records"
    );
    assert_eq!(held_since(&started, 0), left, "which read as they did");
}

// A link apart may claim the machine between two of the node's
// links, and keeps each record whole: the node's next link reads
// what that one left, not what the node last held.
#[test]
fn what_another_link_held_back_is_read_once_it_lets_its_claim_go() {
    let (dir, store, claims) = together();
    let ids = sent(&store, 3);
    let claim = store.claim("tern").expect("the claim is asked");
    hold(&store, &ids[..2]);
    store.write_together().expect("written out");
    let whole = text(&claims, "tern.held");
    hold(&store, &ids);
    store.write_together().expect("written out again");
    assert_eq!(
        text(&claims, "tern.held"),
        whole,
        "the record lies as it was while the node holds the claim"
    );
    drop(claim);
    let other = apart(&dir);
    let theirs = other.claim("tern").expect("the claim is asked apart");
    assert!(theirs.is_some(), "a link apart takes the claim let go");
    assert_eq!(held(&other), ids, "and reads all the node held back");
    hold(&other, &ids[..1]);
    drop(theirs);
    let claim = store.claim("tern").expect("the claim is asked again");
    assert!(claim.is_some(), "the node takes the claim again");
    assert_eq!(
        held(&store),
        ids[..1],
        "the node reads what the link apart kept"
    );
    hold(&store, &ids[1..]);
    store.write_together().expect("written out a third time");
    assert_eq!(
        held(&apart(&dir)),
        ids[1..],
        "and what it keeps after is read by a store apart"
    );
}

// A folder that isn't empty stands where the record is written, so
// the write over it fails: what the keep made stays held, and is
// written once the folder is gone.
#[test]
fn a_record_that_cant_be_written_out_stays_held_and_is_written_next() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let ids = sent(&store, 2);
    hold(&store, &ids);
    let record = claims.join("tern.held");
    assert!(
        !record.exists(),
        "what is held back is kept in memory until it is written out"
    );
    fs::create_dir(&record).expect("a folder where the record is written");
    fs::write(record.join("kept"), "").expect("a file in it");
    assert!(
        store.write_together().is_err(),
        "a record that can't be written over what stands there is said so"
    );
    assert_eq!(held(&store), ids, "the store still reads what it kept");
    fs::remove_dir_all(&record).expect("the folder taken away");
    store.write_together().expect("written out once it can be");
    assert_eq!(
        held(&apart(&dir)),
        ids,
        "and what was kept is written, none of it lost"
    );
}

// Held all, the record names none as not held back; with 700 of
// 1,200 held it names 500, which is more than may be said of it
// since its whole.
#[test]
fn what_moved_past_its_bound_has_the_held_back_record_written_whole() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let ids = sent(&store, 1_200);
    hold(&store, &ids);
    store.write_together().expect("written out");
    let whole = text(&claims, "tern.held");
    hold(&store, &ids[1..]);
    store.write_together().expect("written out again");
    assert_eq!(
        text(&claims, "tern.held"),
        whole,
        "one message let go leaves the record as it lies"
    );
    hold(&store, &ids[..700]);
    store.write_together().expect("written out a third time");
    assert_ne!(
        text(&claims, "tern.held"),
        whole,
        "500 let go have the record written whole"
    );
    assert!(
        !moved(&claims).exists(),
        "and nothing is said of it since, so the file is gone"
    );
    assert_eq!(held(&apart(&dir)), ids[..700], "which a store apart reads");
}

// What a link does again over records a minute old: a message
// let go in the time lost is held back again, so its link judges it
// again and may send it twice, and the mark is the one written out,
// so its link takes the catch-up to have stood no longer than that.
#[test]
fn a_store_started_over_what_a_killed_one_left_reads_it_as_last_written_out() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let ids = sent(&store, 3);
    marked_twice(&store, &claims);
    hold(&store, &ids);
    store.write_together().expect("written out");
    store
        .mark_linked("tern", 3_000)
        .expect("marked a third time");
    hold(&store, &ids[..2]);
    let after = killed(&dir);
    let claims = after.path().join("claims");
    let started = apart(&after).writing_together();
    assert_eq!(
        started.linked_until("tern"),
        Some(2_000),
        "the mark reads as it was last written out"
    );
    assert_eq!(
        held(&started),
        ids,
        "and a message let go since then is held back again"
    );
    assert_eq!(
        text(&claims, "tern.linked"),
        "1000",
        "the store that starts writes nothing: a node may stand beside it"
    );
    let claim = started.claim("tern").expect("the claim is asked");
    assert!(claim.is_some(), "the claim is taken");
    assert_eq!(
        (text(&claims, "tern.linked").as_str(), held(&started)),
        ("2000", ids),
        "the claim taken has what the file said written into the machine's records"
    );
}

/// Has `store` keep `ids` as held back from `machine`, of the
/// messages of the last hour.
fn hold_from(store: &Folders, machine: &str, ids: &[String]) {
    let ids: BTreeSet<String> = ids.iter().cloned().collect();
    let kept = store.keep_held_back(machine, &ids, now() - 50 * MINUTE);
    kept.expect("what is held back is kept");
}

// Each message let go is said in some forty bytes, so ninety of two
// hundred come to more than three thousand: under what may be said
// of one record since its whole, and over the thousand the file is
// held to here. A mark and a tally are said whole each time they
// move, so a whole of either takes nothing out of the file for
// longer than a minute, and one message let go is said in less than
// a whole costs: those stay said, whatever the bound. The record is
// written whole once the file is, so the file says what moved of it
// until it is written next, and a reader passes that by.
#[test]
fn a_file_past_its_bound_has_the_record_it_says_most_of_written_whole() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let ids = sent(&store, 200);
    hold(&store, &ids);
    store.write_together().expect("written out");
    let whole = text(&claims, "tern.held");
    marked_twice(&store, &claims);
    store.put_tally("tern", &tally(7)).expect("kept");
    let first = text(&claims, "tern.sent");
    store.put_tally("tern", &tally(8)).expect("kept again");
    holds_here(1_000);
    hold(&store, &ids[90..]);
    store.write_together().expect("written out again");
    let bound = text(&claims, "tern.held");
    assert_ne!(
        bound, whole,
        "ninety let go take the file past its bound, so the record is written whole"
    );
    assert_eq!(
        (
            text(&claims, "tern.linked").as_str(),
            text(&claims, "tern.sent")
        ),
        ("1000", first),
        "the mark and the tally lie as they were"
    );
    assert_eq!(
        held(&apart(&dir)),
        ids[90..],
        "and a store apart reads the record as it was written whole"
    );
    holds_here(1);
    hold(&store, &ids[91..]);
    store.write_together().expect("written out a third time");
    assert_eq!(
        text(&claims, "tern.held"),
        bound,
        "one more let go is said in too little for a whole, whatever the bound"
    );
    let written = text(&claims, "moved.together");
    assert!(
        !written.contains(&ids[0]) && written.contains("\"tern.sent\""),
        "and the file says the tally and none of the ninety: {written}"
    );
    let apart = apart(&dir);
    assert_eq!(
        (apart.linked_until("tern"), held(&apart)),
        (Some(2_000), ids[91..].to_vec()),
        "and a store apart reads the mark and what is held back as last kept"
    );
}

// Of tern 190 are let go and of osprey 70: some seven thousand
// bytes and under three thousand. The file is held to five
// thousand, which tern's record written whole brings the next
// within.
#[test]
fn a_file_past_its_bound_has_no_more_written_whole_than_brings_it_within() {
    let (dir, store, claims) = together();
    let _links = (linked(&store, "tern"), linked(&store, "osprey"));
    let ids = sent(&store, 400);
    hold(&store, &ids);
    hold_from(&store, "osprey", &ids[..200]);
    store.write_together().expect("written out");
    let wholes = (text(&claims, "tern.held"), text(&claims, "osprey.held"));
    holds_here(5_000);
    hold(&store, &ids[190..]);
    hold_from(&store, "osprey", &ids[70..200]);
    store.write_together().expect("written out again");
    assert_ne!(
        text(&claims, "tern.held"),
        wholes.0,
        "the record the file says most of is written whole"
    );
    assert_eq!(
        text(&claims, "osprey.held"),
        wholes.1,
        "and the one beside it lies as it was, what is said next being within the bound"
    );
    hold_from(&store, "osprey", &ids[71..200]);
    store.write_together().expect("written out a third time");
    let written = text(&claims, "moved.together");
    assert!(
        written.contains("\"osprey.held\"") && !written.contains("\"tern.held\""),
        "so the file next says what moved of the one alone: {written}"
    );
    assert_eq!(
        text(&claims, "osprey.held"),
        wholes.1,
        "which lies as it was still"
    );
    let apart = apart(&dir);
    let theirs: Vec<String> = (apart.held_back("osprey", now() - 50 * MINUTE))
        .into_iter()
        .collect();
    assert_eq!(
        (held(&apart), theirs),
        (ids[190..].to_vec(), ids[71..200].to_vec()),
        "and a store apart reads both as last kept"
    );
}

// A node that starts writes nothing of a machine until it takes that
// machine's claim, since a node may stand beside it. The file the
// one that starts here found says ninety let go of tern, whose claim
// it holds none of, and it comes to say eighty let go of osprey,
// which it links: past the bound osprey's record is written whole
// and tern's stays said.
#[test]
fn a_file_past_its_bound_has_no_record_written_of_a_machine_the_store_holds_no_claim_of() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let ids = sent(&store, 200);
    hold(&store, &ids);
    store.write_together().expect("written out");
    let whole = text(&claims, "tern.held");
    hold(&store, &ids[90..]);
    store.write_together().expect("written out again");
    let after = killed(&dir);
    let claims = after.path().join("claims");
    let started = apart(&after).writing_together();
    let _theirs = linked(&started, "osprey");
    hold_from(&started, "osprey", &ids);
    started.write_together().expect("written out by the one");
    let theirs = text(&claims, "osprey.held");
    holds_here(1_000);
    hold_from(&started, "osprey", &ids[80..]);
    started.write_together().expect("written out by it again");
    assert_ne!(
        text(&claims, "osprey.held"),
        theirs,
        "the record of the machine it links is written whole"
    );
    assert_eq!(
        text(&claims, "tern.held"),
        whole,
        "and that of a machine whose claim it holds none of lies as it was"
    );
    let written = text(&claims, "moved.together");
    assert!(
        written.contains("\"tern.held\""),
        "so the file says of that one what it said: {written}"
    );
}

// Ninety of the hour's two hundred are let go, and one of the three
// that are older: past the bound the hour's record is written whole
// and what is older, which a whole would take little out of the
// file for, lies as it was. The file was written first, and says
// what moved in what is older: so a node killed here leaves the
// older one let go named in neither record's whole and said gone by
// the file, and none of those still held named nowhere.
#[test]
fn a_record_written_whole_past_the_bound_leaves_what_is_older_beside_it_as_it_lies() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let old: Vec<String> = (0..3)
        .map(|nth| kept_sent(&store, 180 * MINUTE, nth))
        .collect();
    let ids = sent(&store, 200);
    hold_since(&store, &[old.clone(), ids.clone()].concat(), 0);
    store.write_together().expect("written out");
    let wholes = (text(&claims, "tern.held"), text(&claims, "tern.heldlong"));
    let left = [&old[1..], &ids[90..]].concat();
    holds_here(1_000);
    hold_since(&store, &left, 0);
    store.write_together().expect("written out again");
    assert_ne!(
        text(&claims, "tern.held"),
        wholes.0,
        "the hour's record, which the file says most of, is written whole"
    );
    assert_eq!(
        text(&claims, "tern.heldlong"),
        wholes.1,
        "and what is older beside it lies as it was"
    );
    assert_eq!(
        held_since(&apart(&dir), 0),
        left,
        "a store apart reads each as last kept, the file laid over what is older"
    );
    let after = killed(&dir);
    let started = apart(&after).writing_together();
    assert_eq!(
        held_since(&started, 0),
        left,
        "and so does a store that starts over what a node killed here left"
    );
}

// Twenty machines each let go 380 of a thousand held: some fourteen
// thousand bytes said of each, under what may be said of one record
// since its whole, and more than a quarter of a million in all,
// which is within the file's own bound.
#[test]
fn a_file_within_its_bound_has_no_record_written_whole() {
    let (_dir, store, claims) = together();
    let machines: Vec<String> = (0..20).map(|nth| format!("tern-{nth:02}")).collect();
    let _links: Vec<_> = (machines.iter())
        .map(|machine| linked(&store, machine))
        .collect();
    let ids = sent(&store, 1_000);
    for machine in &machines {
        hold_from(&store, machine, &ids);
    }
    store.write_together().expect("written out");
    let record = |machine: &String| text(&claims, &format!("{machine}.held"));
    let wholes: Vec<String> = machines.iter().map(record).collect();
    for machine in &machines {
        hold_from(&store, machine, &ids[380..]);
    }
    store.write_together().expect("written out again");
    let said = fs::metadata(moved(&claims)).expect("the file stands").len();
    assert!(
        (250_000..384 * 1024).contains(&said),
        "the file says a quarter of a million bytes and more, within its bound: {said}"
    );
    assert_eq!(
        machines.iter().map(record).collect::<Vec<String>>(),
        wholes,
        "so each record lies as it was"
    );
}

// Forty machines each let go 450 of a thousand held, and one of
// three that are older: some sixteen thousand bytes said of each
// hour's record, just under what may be said of one since its
// whole, and two thirds of a million in all. The file is held to no
// length of its own, so each record lies as it was, and the file is
// as long as what is said of each comes to: under eighteen thousand
// bytes a record, the quotes in it marked. A store apart reads each
// with the file laid over it, and so does one that starts over what
// a node killed here left.
#[test]
fn a_record_said_within_its_own_bound_stays_said_however_long_the_file_is() {
    let (dir, store, claims) = together();
    let machines: Vec<String> = (0..40).map(|nth| format!("tern-{nth:02}")).collect();
    let _links: Vec<_> = (machines.iter())
        .map(|machine| linked(&store, machine))
        .collect();
    let old: Vec<String> = (0..3)
        .map(|nth| kept_sent(&store, 180 * MINUTE, nth))
        .collect();
    let ids = sent(&store, 1_000);
    let keep = |held: &[String]| {
        let held: BTreeSet<String> = held.iter().cloned().collect();
        for machine in &machines {
            let kept = store.keep_held_back(machine, &held, 0);
            kept.expect("what is held back is kept");
        }
    };
    keep(&[old.clone(), ids.clone()].concat());
    store.write_together().expect("written out");
    let records = || -> Vec<(String, String)> {
        let record = |machine: &String| {
            let (held, long) = (format!("{machine}.held"), format!("{machine}.heldlong"));
            (text(&claims, &held), text(&claims, &long))
        };
        machines.iter().map(record).collect()
    };
    let wholes = records();
    let left = [&old[1..], &ids[450..]].concat();
    keep(&left);
    store.write_together().expect("written out again");
    let said = fs::metadata(moved(&claims)).expect("the file stands").len();
    assert!(
        (40 * 15 * 1024..40 * 18 * 1024).contains(&said),
        "the file says fifteen to eighteen thousand bytes of each machine: {said}"
    );
    let rewritten = (records().iter().zip(&wholes))
        .filter(|(now, was)| now != was)
        .count();
    assert_eq!(
        rewritten, 0,
        "and each record lies as it was, however long the file is"
    );
    let reads_as_kept = |from: &Folders| {
        let held = |machine: &String| from.held_back(machine, 0).into_iter();
        machines
            .iter()
            .all(|machine| held(machine).eq(left.iter().cloned()))
    };
    assert!(
        reads_as_kept(&apart(&dir)),
        "a store apart reads each as last kept, the file laid over its records"
    );
    let after = killed(&dir);
    let started = apart(&after).writing_together();
    assert!(
        reads_as_kept(&started),
        "and so does a store that starts over what a node killed here left"
    );
}
