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
//! The file is held to no length of its own: a record of what is
//! held back is written whole where more is said of it than may be
//! said of one, and lies as it was however long the file is. How
//! the file itself lies, and what a write of it costs, is held by
//! the cases under `together/`.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::held::{MINUTE, kept, kept_sent, now};
use crate::link::tally::Tally;
use crate::store::Store;
use crate::store::folders::Folders;
use crate::store::folders::together::{older_here, unwritten_for_here};

#[cfg(target_os = "linux")]
mod by_count;
mod entries;
mod let_go;
mod older_build;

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
    claims.join("moved.since")
}

/// The records the file of what moved in `claims` says a word of,
/// by their names in order: of one named twice, as its last entry
/// says.
fn says(claims: &Path) -> Vec<String> {
    let said: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&text(claims, "moved.since")).expect("the file is one object");
    let said = said.into_iter().filter(|(_, word)| !word.is_null());
    said.map(|(file, _)| file).collect()
}

/// What the file `name` of `claims` holds, as text.
fn text(claims: &Path, name: &str) -> String {
    let bytes = fs::read(claims.join(name)).expect("the file is read");
    String::from_utf8(bytes).expect("it is text")
}

/// Which file holds what moved in `claims`, how long it is and
/// when it was last written: another write of it makes another
/// file, or a longer one.
fn written(claims: &Path) -> Option<(u64, u64, SystemTime)> {
    let found = fs::metadata(moved(claims)).ok()?;
    Some((found.ino(), found.len(), found.modified().ok()?))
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
// that knows nothing of the file. What else moved waits its turn.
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
    assert_eq!(written(&claims), None, "and the file waits its turn");
    store.write_together().expect("written out");
    assert_eq!(
        says(&claims),
        ["kestrel.linked"],
        "where what else moved is written out, with nothing of that machine"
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

// Held 700 of 1,200, the record names 500 as not held back; held
// all, it names none, in a few dozen bytes. What moved since its
// whole names the 500, some eighteen thousand bytes: past sixteen
// thousand, and hundreds of times the record as it would be
// written, so a whole takes all of it out of the file.
#[test]
fn what_moved_past_its_bound_has_the_held_back_record_written_whole() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let ids = sent(&store, 1_200);
    hold(&store, &ids[..700]);
    store.write_together().expect("written out");
    let whole = text(&claims, "tern.held");
    hold(&store, &ids[..699]);
    store.write_together().expect("written out again");
    assert_eq!(
        text(&claims, "tern.held"),
        whole,
        "one message let go leaves the record as it lies"
    );
    hold(&store, &ids);
    store.write_together().expect("written out a third time");
    assert_ne!(
        text(&claims, "tern.held"),
        whole,
        "500 held again have the record written whole"
    );
    assert!(
        !moved(&claims).exists(),
        "and nothing is said of it since, so the file is gone"
    );
    assert_eq!(held(&apart(&dir)), ids, "which a store apart reads");
}

// Held all, the record names none as not held back; with 700 of
// 1,200 held it names 500. What moved since its whole names the
// 500, some eighteen thousand bytes, past sixteen thousand; and the
// record written whole would name them too, in some fifteen
// thousand. A whole would take nothing out of what the next keeps
// say, and each of them would be said over it again.
#[test]
fn what_moved_within_four_times_its_record_leaves_the_record_as_it_lies() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let ids = sent(&store, 1_200);
    hold(&store, &ids);
    store.write_together().expect("written out");
    let whole = text(&claims, "tern.held");
    hold(&store, &ids[..700]);
    store.write_together().expect("written out again");
    assert_eq!(
        text(&claims, "tern.held"),
        whole,
        "500 let go leave the record as it lies"
    );
    assert_eq!(
        says(&claims),
        ["tern.held"],
        "and are said in the file of what moved"
    );
    let said = text(&claims, "moved.since").len();
    assert!(
        said > 16 * 1024,
        "in more than sixteen thousand bytes: {said}"
    );
    assert_eq!(
        held(&apart(&dir)),
        ids[..700],
        "which a store apart reads laid over the record"
    );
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

// Forty machines each let go 450 of a thousand held, and one of
// three that are older: some sixteen thousand bytes said of each
// hour's record, within what may be said of one since its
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
