//! The end of a link another machine dialled is a process apart
//! with a store of its own, and keeps the sessions its machine
//! carries here by giving each file the time now. Each case here
//! has a file given a time by another than the store that reads
//! it, whose watch stands: by an end's own store on the same
//! folders, by a program that gives the written time alone as an
//! end built before did, or by the case's own hand with the word
//! the watch would say of it handed to the store.
//!
//! The measure these hold: on a worker machine of 533 presences the
//! ends of 32 such links gave 508 files a time in one minute, and
//! the node opened a copy to read 1,050 times for them, of 1,501
//! opens in all, with no byte of any moved. Here an end keeps
//! twelve far sessions through one minute: each file is opened
//! once, by the look after the watch's word, on the code before,
//! twelve opens in all, and by nothing where a keep gives both
//! times and the watch takes the system's word that no byte moved.
//!
//! Each case says beside it the fault of its own that turns it red.
//! They are a Linux's alone, as the count of opens and the words
//! said of a time given are its inotify's.

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use notify::event::{DataChange, Flag, MetadataKind, ModifyKind};
use notify::{Event, EventKind};
use serde_json::json;

use super::super::super::{Folders, hears};
use super::super::{age, aged, leases_moved, own_leases, scanned, shared, store, time};
use super::closed::{holds, watched};
use super::opened::{Opens, told_after};
use super::{put, sessions, standing, title, until};
use crate::store::Store;
use crate::store::reading::Watching;

/// The far sessions an end keeps through a minute.
const FAR: usize = 12;

/// A session written after the far ones, whose file is not counted.
const AFTER: &str = "s-after";

/// A session written alone, whose file is not counted.
const ALONE: &str = "s-alone";

/// A session written after the keeps, whose file is not counted.
const LAST: &str = "s-last";

/// What a watch says of a file given both its times.
const TIMES: EventKind = EventKind::Modify(ModifyKind::Metadata(MetadataKind::Any));

/// What a watch says of a file written in place, or given its
/// written time alone.
const WRITTEN: EventKind = EventKind::Modify(ModifyKind::Data(DataChange::Any));

/// The store of an end apart on the folders under `dir`: another
/// store of the same account's, as the end of a link another
/// machine dialled opens.
fn end_on(dir: &tempfile::TempDir) -> Folders {
    let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
    Folders::open(&mesh, &claims).expect("the end's own store opens")
}

/// The names of the far sessions.
fn far_ones() -> Vec<String> {
    (0..FAR).map(|n| format!("s-far-{n}")).collect()
}

/// Has `node` read its presence folder, empty yet, for the first
/// time. That reading lists the folder whole whatever its watch has
/// told, and each after it reads what the watch named: so a file
/// read from then on is one the watch has told of, with all that
/// was done before it, and no word of what came before is heard
/// late, to move a generation a case counts.
fn first_read(node: &Folders) {
    assert!(sessions(node).is_empty(), "the first reading, of none");
}

/// How often a far session's file in `counted` is opened to be read
/// through a minute in which nothing changes, and how far the
/// node's generation moves through it, beside how far one file
/// written alone moves it: `end` writes [`FAR`] sessions of tern's
/// into `presence`, `node`, whose watch stands over it, reads each,
/// and `end` reads each, so its keep opens none to learn which
/// machine carries it; then `end` keeps each, `node`'s watch tells
/// of each keep, the node reads on, and the folder is listed whole
/// as it is each minute.
fn kept_by_an_end(
    node: &Folders,
    end: &Folders,
    presence: &Path,
    counted: &Path,
) -> (usize, u64, u64) {
    let far_ones = far_ones();
    first_read(node);
    for session in &far_ones {
        put(end, session, "first");
    }
    told_after(node, presence, AFTER);
    assert_eq!(sessions(node).len(), FAR + 1, "the node reads each");
    assert_eq!(sessions(end).len(), FAR + 1, "the end reads each");
    let before = node.presence_generation();
    told_after(node, presence, ALONE);
    let alone = node.presence_generation() - before;
    let opens = Opens::of(&[counted]);
    let before = node.presence_generation();
    for session in &far_ones {
        end.keep_presence(session, "tern").expect("kept");
    }
    // A watch tells in the order things were done, so it has told
    // of each keep by then.
    told_after(node, presence, LAST);
    let moved = node.presence_generation() - before;
    assert_eq!(sessions(node).len(), FAR + 3, "each stands, kept");
    let (read, whole) = scanned(node, Instant::now(), 61);
    assert!(
        whole && read.len() == FAR + 3,
        "the minute's listing reads each: {read:?}, whole {whole}"
    );
    (opens.counted(), moved, alone)
}

// Its own fault: a keep that gives the written time alone, which
// the system tells a watch of as of a write; a watch that takes a
// file given both its times for one that may hold other words; or
// a store's watch that asks for no word of a file's standing, so
// the minute's listing finds each moved: a node then opens every
// presence an end apart keeps, each minute.
#[tokio::test]
async fn a_minute_of_an_end_aparts_keeps_opens_no_presence_to_read_it() {
    let (dir, node, _changes) = watched();
    let presence = dir.path().join("mesh/presence");
    let (opened, moved, alone) = kept_by_an_end(&node, &end_on(&dir), &presence, &presence);
    assert_eq!(
        opened, 0,
        "twelve files another store gave a time and nothing else, none opened \
         to be read, where the look after the watch's word opened each"
    );
    assert_eq!(
        moved, alone,
        "twelve keeps and a file written after them move the generation as far \
         as the file alone does"
    );
}

// Its own fault: the same of a folder other accounts may write in,
// which is read from this account's copies: an end gives its copy
// the time and then the file, and a watch that takes either word
// for a write opens the copy, as a worker machine's node did.
#[tokio::test]
async fn a_minute_of_an_end_aparts_keeps_opens_no_copy_of_a_closed_folders_to_read_it() {
    let (dir, node, presence, own) = shared();
    let _changes = node.changes().expect("the store tells its changes");
    let (opened, moved, alone) = kept_by_an_end(&node, &end_on(&dir), &presence, &own);
    assert_eq!(
        opened, 0,
        "twelve copies another store gave a time and nothing else, none opened \
         to be read, where the look after the watch's word opened each"
    );
    assert_eq!(
        moved, alone,
        "twelve keeps and a file written after them move the generation as far \
         as the file alone does"
    );
}

/// Gives `file` the time now as both its times, as a keep does.
fn given_times(file: &Path) {
    let now = SystemTime::now();
    let times = fs::FileTimes::new().set_accessed(now).set_modified(now);
    (fs::File::options().append(true).open(file))
        .and_then(|file| file.set_times(times))
        .expect("its times are given");
}

/// Writes `file`, which holds the title `first`, in place with the
/// title `other`, the very length, until its written time is no
/// longer `was`: only its time tells such a file from the one kept.
fn written_in_place(file: &Path, was: Option<SystemTime>) {
    let kept = fs::read_to_string(file).expect("its file reads");
    let other = kept.replace("first", "other");
    assert_eq!(other.len(), kept.len(), "written to the very length");
    until("a write in place moves the file's time", || {
        fs::write(file, &other).expect("written in place");
        time(file) != was
    });
}

/// A store whose watch stands and says nothing, with tern's session
/// `s-far` kept in it under the title `first` and read once, so a
/// look has kept its file; the file; and its folder. Each word of
/// the watch is the case's own to hand it ([`heard_of`]).
fn kept_standing() -> (tempfile::TempDir, Folders, Watching, PathBuf) {
    let (dir, store, watch) = standing();
    put(&store, "s-far", "first");
    assert_eq!(sessions(&store), ["s-far"], "the first reading keeps it");
    let file = dir.path().join("mesh/presence/s-far.json");
    (dir, store, watch, file)
}

/// Hands `store` a `word` of its presences, as its own watch does.
fn heard(store: &Folders, word: &notify::Result<Event>) {
    hears(store, &store.presence(), &store.copies(), word);
}

/// Hands `store` the word `kind` of `file`, a presence of its, as
/// its own watch does: named under the folder as the store opened
/// it, which a temporary folder reached by a link isn't.
fn heard_of(store: &Folders, kind: EventKind, file: &Path) {
    let name = file.file_name().expect("a file's name");
    let word = Ok(Event::new(kind).add_path(store.presence().join(name)));
    heard(store, &word);
}

// Its own fault: a file standing on a word of its time that the
// write's own word after it doesn't end, where the stamp it finds
// is the one already seen: a file given a time and then written in
// place to the very length, both before the first word is heard,
// reads as it was kept until its stamp next moves.
#[tokio::test]
async fn a_write_in_place_heard_after_the_word_of_a_time_given_before_it_is_read() {
    let (_dir, store, _watch, file) = kept_standing();
    let was = time(&file);
    given_times(&file);
    written_in_place(&file, was);
    let before = store.presence_generation();
    heard_of(&store, TIMES, &file);
    assert_eq!(
        store.presence_generation() - before,
        0,
        "the word of its times moves no generation: its stamp is of a file \
         given a time alone"
    );
    heard_of(&store, WRITTEN, &file);
    assert!(
        store.presence_generation() > before,
        "the write's own word moves the generation, at the stamp already seen"
    );
    assert_eq!(
        title(&store, "s-far").as_deref(),
        Some("other"),
        "and what was written is read"
    );
}

// Its own fault: a store's own keep that takes a file standing on
// a word of its time for one it doesn't know, so a session an end
// apart kept and this store then keeps is opened to learn which
// machine carries it and told of as a write is.
#[tokio::test]
async fn a_stores_own_keep_of_a_file_an_end_apart_kept_opens_and_moves_nothing() {
    let (dir, store, _watch, file) = kept_standing();
    given_times(&file);
    heard_of(&store, TIMES, &file);
    let given = time(&file);
    let opens = Opens::of(&[&dir.path().join("mesh/presence")]);
    let before = store.presence_generation();
    store.keep_presence("s-far", "tern").expect("kept");
    assert_ne!(time(&file), given, "its link vouches for it by its time");
    heard_of(&store, TIMES, &file);
    assert_eq!(
        title(&store, "s-far").as_deref(),
        Some("first"),
        "it reads as it did"
    );
    assert_eq!(
        (opens.counted(), store.presence_generation() - before),
        (0, 0),
        "a file two stores gave a time and nothing else is opened by neither \
         and moves no generation"
    );
}

// Its own fault: a store's watch that asks for no word of a
// file's standing, so a record given new permissions and nothing
// else is told by no word and found only at the minute's listing;
// or one told twice, by the word and by the listing after it.
#[tokio::test]
async fn a_record_given_new_permissions_alone_moves_its_generation_once() {
    let (dir, node, leases) = own_leases();
    let presence = dir.path().join("mesh/presence");
    let _changes = node.changes().expect("the store tells its changes");
    first_read(&node);
    put(&node, "s-far", "first");
    let lease = json!({"kind": "change", "subject": "core.nix:flake.nix"});
    (node.put_leases("s-far", "tern", std::slice::from_ref(&lease))).expect("held");
    told_after(&node, &presence, AFTER);
    let before = node.presence_generation();
    told_after(&node, &presence, ALONE);
    let alone = node.presence_generation() - before;
    let stood = (node.presence_generation(), leases_moved(&node));
    for file in [presence.join("s-far.json"), leases.join("s-far.json")] {
        let mode = fs::metadata(&file).expect("its file").permissions().mode();
        fs::set_permissions(&file, fs::Permissions::from_mode(mode ^ 0o004)).expect("its mode");
    }
    // A watch tells in the order things were done, so it has told
    // of each file's permissions by then.
    told_after(&node, &presence, LAST);
    let moved = || {
        let presences = node.presence_generation() - stood.0;
        (presences, leases_moved(&node) - stood.1)
    };
    assert_eq!(
        moved(),
        (alone + 1, 1),
        "each is told once, by the watch's word of its standing, beside the \
         file written after"
    );
    let (read, whole) = scanned(&node, Instant::now(), 61);
    assert!(
        whole && read.len() == 4,
        "the minute's listing reads each: {read:?}, whole {whole}"
    );
    assert_eq!(
        moved(),
        (alone + 1, 1),
        "and not again by the minute's listing"
    );
}

/// Gives `file` the `time` as when it was last written and nothing
/// else, as the keep of an end built before this does.
fn given_written_time(file: &Path, time: SystemTime) {
    (fs::File::options().append(true).open(file))
        .and_then(|file| file.set_modified(time))
        .expect("its written time is given");
}

// A pin: an end built before this gives the written time alone,
// which the system tells a watch of as of a write, so its keep is
// read as a write is, once a file.
#[tokio::test]
async fn a_keep_that_gives_the_written_time_alone_is_read_as_a_write_is() {
    let (dir, node, _changes) = watched();
    let presence = dir.path().join("mesh/presence");
    let far_ones = far_ones();
    first_read(&node);
    for session in &far_ones {
        put(&node, session, "first");
    }
    told_after(&node, &presence, AFTER);
    assert_eq!(sessions(&node).len(), FAR + 1, "the node reads each");
    let opens = Opens::of(&[&presence]);
    for session in &far_ones {
        given_written_time(&presence.join(format!("{session}.json")), SystemTime::now());
    }
    told_after(&node, &presence, LAST);
    assert_eq!(sessions(&node).len(), FAR + 2, "each stands, kept");
    assert_eq!(
        opens.counted(),
        FAR,
        "twelve files given a written time alone, each told as written and \
         opened once by the look after"
    );
}

// A pin: only the watch's word tells a time given from a write, so
// where no watch stands a file an end apart kept is read at the
// next look, as every file whose stamp moved is.
#[test]
fn a_keep_of_an_end_aparts_is_read_as_a_write_is_where_no_watch_stands() {
    let (dir, node) = store();
    let end = end_on(&dir);
    let far_ones = far_ones();
    for session in &far_ones {
        put(&end, session, "first");
    }
    assert_eq!(sessions(&node).len(), FAR, "the node reads each");
    assert_eq!(sessions(&end).len(), FAR, "the end reads each");
    let opens = Opens::of(&[&dir.path().join("mesh/presence")]);
    for session in &far_ones {
        end.keep_presence(session, "tern").expect("kept");
    }
    assert_eq!(sessions(&node).len(), FAR, "each stands, kept");
    assert_eq!(
        opens.counted(),
        FAR,
        "twelve files given a time with no watch standing, each opened once by \
         the look after"
    );
}

// Its own fault: a file standing on a word of its time that a
// write after it doesn't end, or a stamp that stands for a file at
// another, so what another program writes in place to the very
// length after a keep the watch told of is never read.
#[tokio::test]
async fn a_presence_written_in_place_after_an_end_aparts_keep_is_read() {
    let (dir, node, _changes) = watched();
    let presence = dir.path().join("mesh/presence");
    let (end, file) = (end_on(&dir), presence.join("s-far.json"));
    first_read(&node);
    put(&end, "s-far", "first");
    told_after(&node, &presence, AFTER);
    assert_eq!(sessions(&end).len(), 2, "the end reads it");
    end.keep_presence("s-far", "tern").expect("kept");
    told_after(&node, &presence, LAST);
    assert_eq!(
        title(&node, "s-far").as_deref(),
        Some("first"),
        "kept, it reads as it did"
    );
    written_in_place(&file, time(&file));
    until("the file written in place is read", || {
        title(&node, "s-far").as_deref() == Some("other")
    });
}

// A pin: a session's time is read from its file, by whoever looks
// at it, and from no word of the store's: one whose time stood long
// bears the time now as soon as an end apart keeps it, whether or
// not the node's watch has told of the keep, and the node holds
// the session throughout.
#[tokio::test]
async fn a_session_kept_again_after_its_time_stood_long_bears_the_time_at_once() {
    let (dir, node, _changes) = watched();
    let presence = dir.path().join("mesh/presence");
    let (end, file) = (end_on(&dir), presence.join("s-far.json"));
    first_read(&node);
    put(&end, "s-far", "first");
    age(&file);
    told_after(&node, &presence, AFTER);
    assert_eq!(sessions(&end).len(), 2, "the end reads it, aged");
    assert_eq!(time(&file), Some(aged()), "its time stood long");
    end.keep_presence("s-far", "tern").expect("kept");
    assert_ne!(
        time(&file),
        Some(aged()),
        "its file bears the time once the keep returns"
    );
    told_after(&node, &presence, LAST);
    assert!(holds(&node, "s-far"), "and the node holds its session");
}

// Its own fault: a file taken as given a time alone though the
// watch heard of it since the stamp it is kept at: one written in
// place to the very length and then given a time, both told
// before a look reads it, reads as it was kept.
#[tokio::test]
async fn a_write_in_place_heard_before_the_word_of_a_time_given_after_it_is_read() {
    let (_dir, store, _watch, file) = kept_standing();
    let was = time(&file);
    written_in_place(&file, was);
    given_times(&file);
    heard_of(&store, WRITTEN, &file);
    heard_of(&store, TIMES, &file);
    assert_eq!(
        title(&store, "s-far").as_deref(),
        Some("other"),
        "what was written before the time was given is read"
    );
}

// Its own fault: a file taken as given a time alone on the word,
// whatever stamp it is found at: one written in place to another
// length, of which a watch said only that its times moved, reads
// as it was kept.
#[tokio::test]
async fn a_word_of_its_times_leaves_a_file_found_at_another_length_to_be_read() {
    let (_dir, store, _watch, file) = kept_standing();
    let kept = fs::read_to_string(&file).expect("its file reads");
    fs::write(&file, kept.replace("first", "another")).expect("written in place");
    heard_of(&store, TIMES, &file);
    assert_eq!(
        title(&store, "s-far").as_deref(),
        Some("another"),
        "a file whose length moved with its times is read"
    );
}

/// When the standing of `file` last changed, which a file given
/// other permissions moves and a file written needn't.
fn changed(file: &Path) -> (i64, i64) {
    let found = fs::metadata(file).expect("its file");
    (found.ctime(), found.ctime_nsec())
}

// Its own fault: a stamp taken for one given a time alone though
// its written time stands: a file whose standing changed and
// nothing else of it, as one given other permissions and then its
// own again, is left standing as it was read on the word of it.
#[tokio::test]
async fn a_word_of_a_standing_changed_at_the_written_time_it_had_moves_the_generation() {
    let (_dir, store, _watch, file) = kept_standing();
    let mode = fs::metadata(&file).expect("its file").permissions().mode();
    let (written, was) = (time(&file), changed(&file));
    until("its standing changes at another time", || {
        for mode in [mode ^ 0o004, mode] {
            fs::set_permissions(&file, fs::Permissions::from_mode(mode)).expect("its mode");
        }
        changed(&file) != was
    });
    assert_eq!(time(&file), written, "its written time stands");
    let before = store.presence_generation();
    heard_of(&store, TIMES, &file);
    assert_eq!(
        store.presence_generation() - before,
        1,
        "it is no file given a time alone, so the word of it moves the \
         generation"
    );
}

// Its own fault: a file left standing on a word of its time heard
// once no watch stands, as a watch's last word may be: nothing
// then hears the write that ends it, so a file given a time and
// written in place to the very length reads as it was kept.
#[test]
fn a_word_of_its_times_heard_where_no_watch_stands_leaves_a_file_to_be_read() {
    let (dir, store) = store();
    put(&store, "s-far", "first");
    assert_eq!(sessions(&store), ["s-far"], "the first reading keeps it");
    let file = dir.path().join("mesh/presence/s-far.json");
    let was = time(&file);
    given_times(&file);
    written_in_place(&file, was);
    heard_of(&store, TIMES, &file);
    assert_eq!(
        title(&store, "s-far").as_deref(),
        Some("other"),
        "with no watch standing the file is read as it is found"
    );
}

// Its own fault: files left standing on a word of their times by a
// watch that may have missed a word since: the write in place it
// missed is never read.
#[tokio::test]
async fn a_watch_that_may_have_missed_a_word_has_each_file_kept_by_another_read() {
    let (_dir, store, _watch, file) = kept_standing();
    let was = time(&file);
    given_times(&file);
    written_in_place(&file, was);
    heard_of(&store, TIMES, &file);
    let overflowed = Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan));
    heard(&store, &overflowed);
    assert_eq!(
        title(&store, "s-far").as_deref(),
        Some("other"),
        "what the watch may have missed is read by the listing after"
    );
}
