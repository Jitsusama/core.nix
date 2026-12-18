//! What a node holds of the versions its ledgers say. A ledger says a
//! version for each file it holds, for each a machine's copy of it
//! holds and for each deletion it has forgotten, and a node holds
//! every ledger of its home from its start: the home recorded in
//! `benches/shared/home.rs` says some 285,000 versions in 681 ledgers.
//! Nearly every one names a machine or two, so a version holds its
//! machines' names and their counts, and little beside, however its
//! machines were written: in any order, one of them twice.
//!
//! ```sh
//! nix develop -c cargo test --test versions -- --nocapture
//! ```
//!
//! The memory is counted by an allocator of this test's own, which only
//! a program of its own may hold, so this is a test of its own.

use std::sync::atomic::Ordering;
use std::sync::{Mutex, PoisonError};

use mycelium::share::version::{Standing, Version};

use counting::{HELD, PEAK, thread_time};

/// The system's allocator, counting what is held and the most held.
#[path = "realm/counting.rs"]
mod counting;

/// How many versions are read, each as a ledger writes one.
const VERSIONS: usize = 10_000;

/// One version as a ledger writes it, naming one machine.
const WRITTEN: &str = r#"{"kestrel":3}"#;

/// The most bytes one such version may hold, its place in the list
/// of them counted in: the machine's name is seven bytes, its count
/// and where its name lies twenty-four, and a place in a list read
/// without its length known, which holds 16,384 places for ten
/// thousand, twenty-six. That is 57, and the bar leaves seven.
const AT_MOST_EACH: usize = 64;

/// One version as an end may write it: two machines, out of the
/// order of their names, and one of them named twice.
const WRITTEN_ANYHOW: &str = r#"{"skiff":1,"kestrel":3,"skiff":2}"#;

/// The same version as a ledger writes it.
const WRITTEN_IN_ORDER: &str = r#"{"kestrel":3,"skiff":2}"#;

/// The most bytes one version of two such machines may hold, its
/// place in the list counted in: twelve bytes of names, forty-eight
/// of counts and where the names lie, and the list's twenty-six.
/// That is 86, and the bar leaves ten.
const AT_MOST_EACH_OF_TWO: usize = 96;

/// Held by a test from its start to its end, so one counts no bytes
/// another takes or lets go.
static READING: Mutex<()> = Mutex::new(());

/// Ten thousand versions read from a list of `written`, and the
/// bytes each holds, the list's own counted in.
fn read(written: &str) -> (Vec<Version>, usize) {
    let written = format!("[{}]", vec![written; VERSIONS].join(","));
    let before = HELD.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let began = thread_time();
    let read: Vec<Version> = serde_json::from_str(&written).expect("the versions read");
    let took = thread_time().saturating_sub(began);
    let held = HELD.load(Ordering::Relaxed).saturating_sub(before);
    let most = PEAK.load(Ordering::Relaxed).saturating_sub(before);
    assert_eq!(read.len(), VERSIONS, "every version was read");
    let each = held / VERSIONS;
    eprintln!(
        "{VERSIONS} versions hold {held} bytes, {each} each, \
         {most} at most while read, in {took:?}"
    );
    (read, each)
}

/// The machines `version` names, in the order it holds them.
fn machines(version: &Version) -> Vec<&str> {
    version.machines().collect()
}

#[test]
fn a_version_holds_little_beside_its_machines() {
    let _alone = READING.lock().unwrap_or_else(PoisonError::into_inner);
    let (read, each) = read(WRITTEN);
    assert_eq!(
        read.first().map(|version| version.count_of("kestrel")),
        Some(3),
        "a version says what was written"
    );
    assert!(
        each <= AT_MOST_EACH,
        "a version of one machine holds {each} bytes, over {AT_MOST_EACH}"
    );
}

#[test]
fn a_version_written_anyhow_is_held_in_its_machines_order() {
    let _alone = READING.lock().unwrap_or_else(PoisonError::into_inner);
    let (read, each) = read(WRITTEN_ANYHOW);
    let version = read.first().expect("a version read");
    assert_eq!(
        machines(version),
        ["kestrel", "skiff"],
        "each machine once, in the order of their names"
    );
    assert_eq!(
        (version.count_of("skiff"), version.count_of("tern")),
        (2, 0),
        "the last count said of a machine named twice, and none of one unnamed"
    );
    assert_eq!(
        serde_json::to_string(version).expect("the version written"),
        WRITTEN_IN_ORDER,
        "written as a ledger writes it"
    );
    let counted = Version::default()
        .changed_past("skiff", 1)
        .changed_on("kestrel")
        .changed_past("kestrel", 2);
    assert_eq!(*version, counted, "the same as one counted up to it");
    let joined = version.joined(&Version::default().changed_on("anchor"));
    assert_eq!(
        (machines(&joined), joined.against(version)),
        (vec!["anchor", "kestrel", "skiff"], Standing::Newer),
        "joined with another's, it names each in order and is newer"
    );
    let seen = version.seen_of("kestrel", &Version::default());
    assert_eq!(
        (machines(&seen), machines(&version.of("skiff"))),
        (vec!["skiff"], vec!["skiff"]),
        "a machine none has seen is dropped, and one's changes are its own alone"
    );
    assert!(
        each <= AT_MOST_EACH_OF_TWO,
        "a version of two machines holds {each} bytes, over {AT_MOST_EACH_OF_TWO}"
    );
}
