//! What the system itself says of a keep: how often a presence
//! file is opened to be read through a minute in which nothing
//! changes, counted by a watch of this file's own on the folder,
//! and how far the store's watch moves the generation for a file
//! given a time and nothing else.
//!
//! The measure these hold: an idle node on a worker machine of 473
//! presences opened a presence file 1,564 times in twenty seconds
//! and read one 11,777 times, with nothing changed. Here twelve far
//! sessions are kept through one minute: on the code before, each
//! file is opened to be read three times, by the keep, to learn
//! which machine carries its session, by the look after it, and by
//! the store's watch, which the system tells of a file given a time
//! as of one written and which opens it to learn whose process it
//! names, 36 opens in all; a file given its time and nothing else
//! is now opened by none of them. The count is of the far sessions'
//! files alone. It begins once the store's watch has told of each
//! as it was first written and ends once it has told of each keep,
//! since the watch opens a file on a thread of its own.
//! Each case says beside it the fault of its own that turns it red.
//! They are a Linux's alone, as the count is its inotify's.

use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::path::Path;
use std::time::Instant;

use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};
use rustix::io::Errno;
use serde_json::json;

use super::super::super::Folders;
use super::super::{scanned, shared, store, write_over};
use super::closed::{holds, watched};
use super::{far, put, sessions, until};
use crate::store::Store;

/// The far sessions an idle minute keeps.
const FAR: usize = 12;

/// What the name of each far session's file begins with, and of no
/// other file's.
const COUNTED: &[u8] = b"s-far";

/// A session written after the far ones, whose file is not counted.
const AFTER: &str = "s-after";

/// A session written after the keeps, whose file is not counted.
const LAST: &str = "s-last";

/// A count of each time a far session's presence file in the
/// folders it watches is opened to be read, by the system's own
/// word of it: each file closed that was not opened to be written.
/// The system says an open and a close before the call that made
/// each returns, so what is counted is all there was.
pub(super) struct Opens(OwnedFd);

impl Opens {
    /// Begins the count in each of `folders`.
    pub(super) fn of(folders: &[&Path]) -> Self {
        let flags = CreateFlags::NONBLOCK | CreateFlags::CLOEXEC;
        let heard = inotify::init(flags).expect("a watch of the count's own");
        // An open is asked for as well, so that two closes of one
        // file are never told as one.
        let told = WatchFlags::OPEN | WatchFlags::CLOSE_NOWRITE;
        for folder in folders {
            inotify::add_watch(&heard, *folder, told).expect("the folder is watched");
        }
        Self(heard)
    }

    /// How often a far session's file was opened to be read since
    /// the count began or was last asked.
    pub(super) fn counted(&self) -> usize {
        let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
        let mut told = inotify::Reader::new(&self.0, &mut buffer);
        let mut opened = 0;
        loop {
            let event = match told.next() {
                // All the system has said is read.
                Err(Errno::AGAIN) => return opened,
                told => told.expect("the count is read"),
            };
            let name = event.file_name().map(std::ffi::CStr::to_bytes);
            let counted = |name: &[u8]| name.starts_with(COUNTED) && name.ends_with(b".json");
            let record = name.is_some_and(counted);
            if record && event.events().contains(ReadFlags::CLOSE_NOWRITE) {
                opened += 1;
            }
        }
    }
}

/// Writes what tern says of `session` into `presence`, as another
/// program does, and waits until `store` reads it. A watch tells in
/// the order things were written, so by then it has told of all
/// that was written before.
pub(super) fn told_after(store: &Folders, presence: &Path, session: &str) {
    write_over(presence, session, &far(session));
    until("the file written after is read", || holds(store, session));
}

/// How often a far session's file in `counted` is opened to be read
/// through a minute in which nothing changes: `store`, whose watch
/// stands over `presence`, holds [`FAR`] sessions of tern's, each
/// read once and told of by the watch; then tern's link keeps each,
/// the watch tells of each keep, the node reads on, and the folder
/// is listed whole as it is each minute.
fn opened_in_an_idle_minute(store: &Folders, presence: &Path, counted: &Path) -> usize {
    let far_ones: Vec<String> = (0..FAR).map(|n| format!("s-far-{n}")).collect();
    for session in &far_ones {
        put(store, session, "first");
    }
    assert_eq!(sessions(store).len(), FAR, "the first reading keeps each");
    // The watch has told of each far session's file by then, and
    // opens none of them again.
    told_after(store, presence, AFTER);
    let opens = Opens::of(&[counted]);
    for session in &far_ones {
        store.keep_presence(session, "tern").expect("kept");
    }
    // The system tells the watch of a file given a time as of one
    // written, so it has told of each keep by then.
    told_after(store, presence, LAST);
    assert_eq!(sessions(store).len(), FAR + 2, "each stands, kept");
    let (read, whole) = scanned(store, Instant::now(), 61);
    assert!(
        whole && read.len() == FAR + 2,
        "the minute's listing reads each: {read:?}, whole {whole}"
    );
    opens.counted()
}

// Its own fault: a keep that reads its file to learn which machine
// carries the session, a look that opens a file whose time alone
// moved, or a watch that reads a file kept at its stamp, so an idle
// node opens every far presence up to three times a minute.
#[tokio::test]
async fn an_idle_minute_of_keeps_opens_no_presence_to_read_it() {
    let (dir, store, _changes) = watched();
    let presence = dir.path().join("mesh/presence");
    let opened = opened_in_an_idle_minute(&store, &presence, &presence);
    assert_eq!(
        opened, 0,
        "twelve files given a time and nothing else, each opened to be read by none \
         of its keep, the look after it and the watch told of it, where each of the \
         three opened it, 36 times in all"
    );
}

// Its own fault: the same of a folder other accounts may write in,
// which is read from this account's copies, so each copy is opened
// so as an idle worker machine's node opened its own.
#[tokio::test]
async fn an_idle_minute_of_keeps_opens_no_copy_of_a_closed_folders_to_read_it() {
    let (_dir, store, presence, own) = shared();
    let _changes = store.changes().expect("the store tells its changes");
    let opened = opened_in_an_idle_minute(&store, &presence, &own);
    assert_eq!(
        opened, 0,
        "twelve copies given a time and nothing else, each opened to be read by none \
         of its keep, the look after it and the watch told of it, where each of the \
         three opened it, 36 times in all"
    );
}

// Its own fault: a far word that goes unwritten, its file given the
// time now, read back by the look after it, so each such word opens
// its file twice, where once weighs it against what the file holds.
#[test]
fn a_far_word_that_goes_unwritten_opens_its_file_once() {
    let (dir, store) = store();
    let says = |seconds: u8| {
        let at = format!("2026-12-08T11:00:{seconds:02}Z");
        json!({"session": "s-far", "at": at})
    };
    let read = || {
        let reading = store.reading();
        let one = reading.presences.iter().find(|one| one.session == "s-far");
        one.and_then(|one| one.body.get("at").cloned())
    };
    store.put_presence("s-far", "tern", &says(0)).expect("kept");
    assert_eq!(read(), says(0).get("at").cloned(), "its first word is read");
    let opens = Opens::of(&[&dir.path().join("mesh/presence")]);
    for seconds in 1..=5 {
        let said = says(seconds);
        store.put_presence("s-far", "tern", &said).expect("kept");
        assert_eq!(read(), said.get("at").cloned(), "each word is read as said");
    }
    assert_eq!(
        opens.counted(),
        5,
        "five words that moved their `at` alone, each weighed against its file \
         once and the file not opened again by the look after it"
    );
}

// Its own fault: the stamp a keep leaves a file at not kept as one
// the watch saw, or the keep told of as a write is, so the watch's
// word of the new time moves the generation and each reading is
// made anew for a file that says what it said.
#[tokio::test]
async fn a_keep_the_stores_watch_tells_of_moves_no_generation() {
    let (dir, store, _changes) = watched();
    let presence = dir.path().join("mesh/presence");
    put(&store, "s-far", "first");
    assert_eq!(sessions(&store), ["s-far"], "the first reading keeps it");
    told_after(&store, &presence, "s-first");
    let before = store.presence_generation();
    told_after(&store, &presence, "s-alone");
    let alone = store.presence_generation() - before;
    let before = store.presence_generation();
    store.keep_presence("s-far", "tern").expect("kept");
    // Read once the keep before it was told of.
    told_after(&store, &presence, AFTER);
    assert_eq!(
        store.presence_generation() - before,
        alone,
        "a keep and a file written after it move the generation as far as the file alone does"
    );
}
