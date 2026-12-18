//! The file of what moved in the claims as it lies on the disk. A
//! write lays at its end what moved since the write before, so it
//! costs what moved and not what the file holds, and a store apart
//! that read the file reads on from where it stood. The file is
//! made anew once it would end past twice what it held whole. A
//! file found torn, as a writer that died laying into it leaves it,
//! says each entry whole before the fault. And the file under the
//! name it went by while each write made it anew is read where it
//! was written later, and taken away at this one's first write.

use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::let_go::{measured, measured_at};
use super::{apart, held, hold, killed, linked, marked_twice, moved, sent, text, together};
use crate::store::Store;

// The file says one mark, some hundred bytes, and each move of it
// lays forty more: the third or so would end the file past twice
// what it held whole.
#[test]
fn the_file_is_made_anew_once_it_would_end_past_twice_what_it_held_whole() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.write_together().expect("written out");
    let first = fs::metadata(moved(&claims)).expect("the file stands");
    let (mut laid, mut until) = (0, 2_000);
    loop {
        until += 1_000;
        store.mark_linked("tern", until).expect("marked again");
        store.write_together().expect("written out again");
        let now = fs::metadata(moved(&claims)).expect("the file stands");
        if now.ino() != first.ino() {
            break;
        }
        laid += 1;
        assert!(
            laid < 100 && now.len() <= 2 * first.len(),
            "a write lays what moved while the file ends within twice its whole: {}",
            now.len()
        );
    }
    assert!(laid > 0, "a write lays what moved in the file that stands");
    let said = text(&claims, "moved.since");
    assert_eq!(
        said.matches("\"tern.linked\"").count(),
        1,
        "and the file made anew names each record once: {said}"
    );
    assert_eq!(
        apart(&dir).linked_until("tern"),
        Some(until),
        "which a store apart reads"
    );
}

// A machine's record is said by the text that closes it, the keys
// that moved since its whole: of those, the one that moved since
// the write before is the one laid.
#[test]
fn what_moved_in_a_machines_record_is_laid_by_the_keys_that_moved_since_the_write_before() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    for minute in 1..=3 {
        store.put_machine(&measured(minute)).expect("measured");
    }
    store.write_together().expect("written out");
    let first = fs::metadata(moved(&claims)).expect("the file stands");
    store.put_machine(&measured(4)).expect("measured again");
    store.write_together().expect("written out again");
    let now = fs::metadata(moved(&claims)).expect("the file stands");
    assert_eq!(now.ino(), first.ino(), "laid in the file that stood");
    let said = text(&claims, "moved.since");
    let laid = r#""tern.machine":{"moved":{"closes":{"measured_at":"2026-10-29T06:04:00Z"}}}"#;
    assert!(
        said.contains(laid),
        "the entry laid says the key that moved: {said}"
    );
    assert_eq!(
        measured_at(&apart(&dir)),
        Some(measured(4).measured_at),
        "and a store apart reads the record with it laid over"
    );
}

/// The folders a node killed now leaves, its claims folder, and how
/// long the file of what moved was as it was last made anew: it
/// said the marks of `tern` and `kestrel` then, each as linked
/// until 2,000 over a record that says 1,000, and `tern`'s moved to
/// 3,000 is laid at its end.
fn laid_once() -> (tempfile::TempDir, PathBuf, usize) {
    let (dir, store, claims) = together();
    let _links = (linked(&store, "tern"), linked(&store, "kestrel"));
    marked_twice(&store, &claims);
    store.mark_linked("kestrel", 1_000).expect("marked");
    store.mark_linked("kestrel", 2_000).expect("marked again");
    store.write_together().expect("written out");
    let whole = fs::read(moved(&claims)).expect("the file is read").len();
    store.mark_linked("tern", 3_000).expect("marked once more");
    store.write_together().expect("written out again");
    let left = killed(&dir);
    let claims = left.path().join("claims");
    (left, claims, whole)
}

/// The marks of `tern` and `kestrel` as a store apart reads them
/// over `left`, and as one that starts to write there does.
fn marks(left: &tempfile::TempDir) -> [(Option<i64>, Option<i64>); 2] {
    let stores = [apart(left), apart(left).writing_together()];
    stores.map(|store| (store.linked_until("tern"), store.linked_until("kestrel")))
}

#[test]
fn a_file_cut_short_in_the_entry_laid_last_says_each_entry_before_it() {
    let (left, claims, whole) = laid_once();
    assert_eq!(
        marks(&left),
        [(Some(3_000), Some(2_000)); 2],
        "the file as it was laid says the mark that moved"
    );
    let laid = fs::read(moved(&claims)).expect("the file is read");
    fs::write(moved(&claims), &laid[..whole + 10]).expect("the file is cut short");
    assert_eq!(
        marks(&left),
        [(Some(2_000), Some(2_000)); 2],
        "cut ten bytes into the entry laid, it says each mark as the entries before do"
    );
    let started = apart(&left).writing_together();
    let _link = linked(&started, "kestrel");
    started.mark_linked("kestrel", 5_000).expect("marked");
    started.write_together().expect("written out");
    let said = text(&claims, "moved.since");
    let anew: Result<serde_json::Value, _> = serde_json::from_str(&said);
    assert!(
        anew.is_ok() && !said.contains('\n'),
        "and the first write of a store that starts over it makes the file anew: {said}"
    );
    assert_eq!(
        apart(&left).linked_until("kestrel"),
        Some(5_000),
        "which is read"
    );
}

// A machine that resets in a write may leave the file as long as
// it was to be, with nothing where the bytes were to lie.
#[test]
fn a_file_that_ends_in_bytes_that_are_no_words_says_each_entry_before_them() {
    let (left, claims, whole) = laid_once();
    let mut laid = fs::read(moved(&claims)).expect("the file is read");
    laid[whole - 1..].fill(0);
    fs::write(moved(&claims), &laid).expect("the file ends in nothing");
    assert_eq!(
        marks(&left),
        [(Some(2_000), Some(2_000)); 2],
        "it says each mark as the entries before the entry laid do"
    );
}

// The entry of `tern`'s mark that the file was made anew with is
// cut out, so the entry laid says what moved in nothing.
#[test]
fn an_entry_of_what_moved_with_nothing_before_it_leaves_its_record_as_it_was_written_whole() {
    let (left, claims, whole) = laid_once();
    let laid = fs::read(moved(&claims)).expect("the file is read");
    let anew = [&laid[..whole - 1], b"}".as_slice()].concat();
    let mut said: serde_json::Map<String, serde_json::Value> =
        serde_json::from_slice(&anew).expect("the file as it was made anew is an object");
    said.remove("tern.linked").expect("it said the mark");
    let mut alone = serde_json::to_vec(&said).expect("it is written");
    alone.pop();
    alone.extend_from_slice(&laid[whole - 1..]);
    fs::write(moved(&claims), &alone).expect("the file is written without it");
    assert_eq!(
        marks(&left),
        [(Some(1_000), Some(2_000)); 2],
        "the mark reads as its record says, and the other as the file says"
    );
}

/// Sets when the file at `path` was last written to `at`.
fn written_at(path: &Path, at: SystemTime) {
    let file = fs::File::options().write(true).open(path);
    let file = file.expect("the file opens");
    file.set_modified(at).expect("its time is set");
}

// A build that knows the older name alone writes the file whole
// there, as this build makes it anew: so the file this build left
// is put under that name as such a node would leave it.
#[test]
fn a_file_under_the_older_name_is_read_and_taken_away_at_the_first_write() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.write_together().expect("written out");
    let left = killed(&dir);
    let claims = left.path().join("claims");
    let older = claims.join("moved.together");
    fs::rename(moved(&claims), &older).expect("the file goes under the older name");
    assert_eq!(
        apart(&left).linked_until("tern"),
        Some(2_000),
        "a store apart reads the file under the older name"
    );
    let started = apart(&left).writing_together();
    assert_eq!(
        (started.linked_until("tern"), older.exists()),
        (Some(2_000), true),
        "and so does a store that starts, which writes nothing yet"
    );
    let _link = linked(&started, "tern");
    started.mark_linked("tern", 3_000).expect("marked");
    started.write_together().expect("written out");
    assert!(
        !older.exists() && moved(&claims).exists(),
        "its first write makes the file under its name and takes the older away"
    );
    assert_eq!(
        apart(&left).linked_until("tern"),
        Some(3_000),
        "which is read"
    );
}

// Both lie where a node of each build has written: the one written
// later is the one its node keeps, and the other says what stood
// when that node stopped. The times are set an hour apart.
#[test]
fn of_a_file_under_each_name_the_one_written_later_is_read() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.write_together().expect("written out");
    let left = killed(&dir);
    let claims = left.path().join("claims");
    let older = claims.join("moved.together");
    let said = text(&claims, "moved.since");
    let other = said.replace(r#""is":"2000""#, r#""is":"3000""#);
    assert_ne!(other, said, "the file says the mark as text");
    fs::write(&older, other).expect("a file under the older name says another mark");
    let hour = Duration::from_secs(3_600);
    let at = fs::metadata(moved(&claims)).expect("the file stands");
    let at = at.modified().expect("it says when it was written");
    let reads = || {
        let stores = [apart(&left), apart(&left).writing_together()];
        stores.map(|store| store.linked_until("tern"))
    };
    written_at(&older, at + hour);
    assert_eq!(
        reads(),
        [Some(3_000); 2],
        "the file under the older name, written an hour later, is the one read"
    );
    written_at(&older, at - hour);
    assert_eq!(
        reads(),
        [Some(2_000); 2],
        "and written an hour before, it is passed over"
    );
}

// Near the most that may be said of an hour's record: 1,000 of
// 2,300 were named as not held back when it was written whole, and
// 500 others are named in their place, so what moved names all
// 1,500, some fifty-four thousand bytes, within four times the
// fifteen thousand the record would be written in. A store that
// starts over what a node killed here left holds back what was last
// kept. One that finds the line laid after it torn loses that line
// alone, whether the file was cut short in it, as a writer that
// died leaves it, or stands at its length with the line unwritten,
// as a drive that lost power may.
#[test]
fn a_record_said_at_its_most_is_read_by_a_store_that_starts_over_it() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    let ids = sent(&store, 2_300);
    hold(&store, &ids[1_000..]);
    store.write_together().expect("written out");
    let whole = text(&claims, "tern.held");
    let kept = [&ids[..1_000], &ids[1_500..]].concat();
    hold(&store, &kept);
    store.write_together().expect("written out again");
    assert_eq!(
        text(&claims, "tern.held"),
        whole,
        "the record lies as it was"
    );
    let said = text(&claims, "moved.since").len();
    assert!(
        said > 50_000,
        "with more than fifty thousand bytes said of it: {said}"
    );
    marked_twice(&store, &claims);
    store.write_together().expect("written out a third time");
    let left = killed(&dir);
    let started = apart(&left).writing_together();
    assert_eq!(
        (held(&started), started.linked_until("tern")),
        (kept.clone(), Some(2_000)),
        "a store that starts over what a node killed here left holds back what was last kept"
    );
    let file = moved(&left.path().join("claims"));
    let laid = fs::read(&file).expect("the file is read");
    let mut unwritten = laid.clone();
    unwritten[said - 1..].fill(0);
    for (torn, how) in [
        (&laid[..laid.len() - 10], "cut short in the line laid last"),
        (&unwritten[..], "at its length with that line unwritten"),
    ] {
        fs::write(&file, torn).expect("the file is torn");
        let started = apart(&left).writing_together();
        assert_eq!(
            (held(&started), started.linked_until("tern")),
            (kept.clone(), Some(1_000)),
            "{how}, it loses that line alone"
        );
    }
}

// A node that starts reads the file under one name or the other,
// so the line it says of one it can't read names the one that lay
// there: whoever reads the line looks at that file.
#[test]
fn a_file_that_cant_be_read_as_the_node_starts_is_said_by_the_name_it_lies_under() {
    let (dir, store, claims) = together();
    let _link = linked(&store, "tern");
    marked_twice(&store, &claims);
    store.write_together().expect("written out");
    for (name, why) in [
        ("moved.together", ""),
        ("moved.since", ": it reads as no JSON object"),
    ] {
        let left = killed(&dir);
        let claims = left.path().join("claims");
        fs::remove_file(moved(&claims)).expect("the file written is taken away");
        let file = claims.join(name);
        fs::write(&file, "torn").expect("a file no node wrote lies there");
        let before = crate::lines::said().len();
        let _started = apart(&left).writing_together();
        let said: Vec<String> = (crate::lines::said().into_iter().skip(before)).collect();
        let opens = format!("{} can't be read as the node starts", file.display());
        assert!(
            (said.iter()).any(|line| line.starts_with(&opens) && line.ends_with(why)),
            "the line names {name} and says why: {said:?}"
        );
    }
}
