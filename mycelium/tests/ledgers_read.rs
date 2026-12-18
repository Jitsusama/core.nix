//! What a node holds of a shared hypha's ledger once it has read it.
//! A node reads the ledger of every hypha its home shares as it starts
//! and holds each from then on, and most of what a ledger says it says
//! more than once: a worker given a hypha holds each file as this
//! machine does, so what it read, the copy its next write is built on
//! and the one copy it was sent are the file's own state and hash,
//! under the file's own key, once a worker, and the bytes it wrote of
//! the file are under that key again; and the deletions a ledger
//! has forgotten are thousands of keys at a handful of versions. The
//! home recorded in `benches/shared/home.rs` says some 449,000 keys so
//! in 681 ledgers. So a ledger read holds a key, and what machines
//! hold alike under it, once:
//!
//! ```sh
//! nix develop -c cargo test --test ledgers_read -- --nocapture
//! ```
//!
//! The memory is counted by an allocator of this test's own, which only
//! a program of its own may hold, so this is a test of its own.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use mycelium::share::ledger::{Entry, Ledger, Ledgers, Seen};
use mycelium::share::settle::State;
use mycelium::share::version::Version;

use counting::{HELD, PEAK, thread_time};

/// The system's allocator, counting what is held and the most held.
#[path = "realm/counting.rs"]
mod counting;

/// The hypha each ledger is of.
const HYPHA: &str = "HYPH-20260101-ABCDEF";

/// How many files the ledger of a hypha given to workers holds.
const FILES: usize = 2_000;

/// How many workers are given it, each holding every file as this
/// machine does.
const WORKERS: usize = 8;

/// How many deletions a ledger has forgotten.
const DELETIONS: usize = 5_000;

/// The most bytes a ledger read may hold for one file one worker holds
/// as this machine does: what it read, the copy its next write is
/// built on, the copy it was sent and the bytes it wrote, with the
/// worker's share of what the workers hold of the file between them
/// and of what the person's other machine holds of it. Four places in
/// maps and a count, and an eighth of one state, one hash and one list
/// of a hash.
const AT_MOST_A_WORKERS_FILE: usize = 256;

/// The most bytes a ledger read may hold for one deletion forgotten,
/// beside the bytes of its key: its place in the map and where the
/// key lies, the version being one that thousands of them say.
const AT_MOST_A_DELETION: usize = 96;

/// The most bytes a ledger may grow by for one file, as a worker newly
/// given the hypha says it holds each file as this machine does, where
/// other workers hold them so already: two places in maps.
const AT_MOST_A_FILE_SAID: usize = 128;

/// One case at a time: the allocator counts the whole program, so a
/// case that read its ledger beside another's would count both.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// The key of the file numbered `nth` in the scratch folder `folder`.
fn key(folder: &str, nth: usize) -> String {
    format!("scratch/{folder}/a-folder-of-the-hypha/note-{nth:05}.md")
}

/// The hash of the file numbered `nth`, as long as one a content has.
fn hash(nth: usize) -> String {
    format!("{nth:064x}")
}

/// The file numbered `nth` as this machine holds it.
fn entry(nth: usize) -> Entry {
    let nanos = u128::try_from(nth).unwrap_or_default();
    Entry {
        hash: Some(hash(nth)),
        version: Version::default().changed_on("kestrel"),
        seen: Some(Seen {
            len: 4_096,
            modified: 1_797_450_000_000_000_000 + nanos,
        }),
    }
}

/// A ledger of `files` files this machine holds.
fn of(files: usize) -> Ledger {
    let files = (0..files).map(|nth| (key("notes", nth), entry(nth)));
    let mut ledger = Ledger::default();
    ledger.files = files.collect::<BTreeMap<_, _>>().into();
    ledger
}

/// The name of the worker numbered `nth`.
fn worker(nth: usize) -> String {
    format!("tern-{nth}")
}

/// `ledger` with each of [`WORKERS`] workers holding every file of it
/// as this machine does, having written each, and the person's other
/// machine holding them so too.
fn given(mut ledger: Ledger) -> Ledger {
    let states: BTreeMap<String, State> = ledger.states();
    let hashes = || {
        let held = states.iter();
        held.filter_map(|(key, state)| Some((key.clone(), state.hash.clone()?)))
    };
    let built_on: BTreeMap<String, String> = hashes().collect();
    let sent: BTreeMap<String, Vec<String>> =
        hashes().map(|(key, hash)| (key, vec![hash])).collect();
    let written: BTreeMap<String, u64> = states.keys().map(|key| (key.clone(), 4_096)).collect();
    ledger.theirs.insert("osprey".to_owned(), states.clone());
    for nth in 0..WORKERS {
        ledger.read.insert(worker(nth), states.clone());
        ledger.held_by.insert(worker(nth), built_on.clone());
        ledger.sent.insert(worker(nth), sent.clone());
        ledger.written.insert(worker(nth), written.clone());
    }
    ledger
}

/// `ledger` having forgotten [`DELETIONS`] deletions, each at the one
/// version, with the bytes of a deletion's key.
fn forgetful(mut ledger: Ledger) -> (Ledger, usize) {
    let version = Version::default()
        .changed_on("kestrel")
        .changed_on("osprey")
        .changed_on("skiff");
    let gone = (0..DELETIONS).map(|nth| (key("gone", nth), version.clone()));
    ledger.forgotten = gone.collect::<BTreeMap<_, _>>().into();
    (ledger, key("gone", 0).len())
}

/// `ledger` as a node reads it from its whole in mycelium's folder
/// `state`, with the bytes the node holds for having read it, saying
/// the most it held while it read and how long the read took. What is
/// read says what was written, and is written again as the same bytes.
fn read(state: &Path, ledger: &Ledger) -> (Arc<Ledger>, usize) {
    let folder = state.join("shared");
    fs::create_dir_all(&folder).expect("the folder of ledgers");
    let whole = serde_json::to_vec(ledger).expect("the ledger's whole");
    fs::write(folder.join(format!("{HYPHA}.json")), &whole).expect("the whole written");
    let ledgers = Ledgers::in_state(state);
    let before = HELD.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let began = thread_time();
    let read = ledgers.look(HYPHA).expect("the ledger read");
    let took = thread_time().saturating_sub(began);
    let held = HELD.load(Ordering::Relaxed).saturating_sub(before);
    let most = PEAK.load(Ordering::Relaxed).saturating_sub(before);
    eprintln!(
        "{} bytes of a whole read in {took:?}: {held} bytes held, {most} at most",
        whole.len()
    );
    assert!(*read == *ledger, "what is read says what was written");
    let again = serde_json::to_vec(&*read).expect("the ledger's whole again");
    assert!(again == whole, "and is written again as the same bytes");
    (read, held)
}

/// The bytes a node holds for having read `ledger` from its whole.
fn held_of(ledger: &Ledger) -> usize {
    let state = tempfile::tempdir().expect("a folder of mycelium's");
    read(state.path(), ledger).1
}

#[test]
fn a_file_a_worker_holds_as_this_machine_does_is_held_once() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let alone = held_of(&of(FILES));
    let among = held_of(&given(of(FILES)));
    let each = among.saturating_sub(alone) / (FILES * WORKERS);
    eprintln!(
        "{FILES} files hold {alone} bytes alone and {among} with {WORKERS} workers and a \
         machine holding each as this one does: {each} a worker's file"
    );
    assert!(
        each <= AT_MOST_A_WORKERS_FILE,
        "a file a worker holds as this machine does holds {each} bytes, over \
         {AT_MOST_A_WORKERS_FILE}"
    );
}

#[test]
fn a_deletion_forgotten_holds_little_beside_its_key() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let without = held_of(&of(8));
    let (forgetful, key) = forgetful(of(8));
    let with = held_of(&forgetful);
    let each = (with.saturating_sub(without) / DELETIONS).saturating_sub(key);
    eprintln!(
        "{DELETIONS} deletions forgotten hold {} bytes: {each} each beside the {key} of a key",
        with.saturating_sub(without)
    );
    assert!(
        each <= AT_MOST_A_DELETION,
        "a deletion forgotten holds {each} bytes beside its key, over {AT_MOST_A_DELETION}"
    );
}

#[test]
fn a_worker_that_says_it_holds_the_files_is_kept_beside_those_that_do() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let state = tempfile::tempdir().expect("a folder of mycelium's");
    let (read, _) = read(state.path(), &given(of(FILES)));
    let mut held = Ledger::clone(&read);
    let said = held.states();
    let before = HELD.load(Ordering::Relaxed);
    let changed = held.read_by("skiff", said.clone());
    let grew = HELD.load(Ordering::Relaxed).saturating_sub(before);
    assert!(changed, "a worker's first word changes what is held of it");
    assert!(
        held.read.get("skiff").is_some_and(|read| *read == said),
        "it is held as holding each file as this machine does"
    );
    let each = grew / FILES;
    eprintln!("a worker's word of {FILES} files grew the ledger by {grew} bytes: {each} a file");
    assert!(
        each <= AT_MOST_A_FILE_SAID,
        "a file a worker newly says it holds grew the ledger by {each} bytes, over \
         {AT_MOST_A_FILE_SAID}"
    );
}
