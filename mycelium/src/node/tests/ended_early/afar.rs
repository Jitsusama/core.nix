//! A start another machine's node began, proved as a sprout's is: what
//! the proof says where no session of it is ever present there. Tern
//! is a stand-in that answers the start as begun, and the clock is
//! stopped while each proof waits, so no case's outcome waits on a
//! real one.

use std::path::Path;

use super::super::PATIENCE;
use super::super::far::{skiff_asking_tern, started_on_tern};
use crate::node::Shared;
use crate::store::memory::Memory;
use crate::wire::Started;

/// The hold tern's stand-in answers skiff's start as.
const HELD: &str = "5e55";

/// Skiff's node in `dir`, and the start of a session the person asked
/// it for that tern answered as begun, held there as [`HELD`].
async fn begun_on_tern(dir: &Path) -> (Shared<Memory>, Started) {
    let skiff = skiff_asking_tern(dir, &Memory::default(), &[HELD]).await;
    let started = started_on_tern(&skiff, &["pi"], true).await;
    (skiff, started)
}

// What stands: a start begun afar that nothing says ended is waited
// on the whole of its patience, then left where it started, and is
// not said to have ended early.
#[tokio::test]
async fn a_start_begun_afar_that_none_says_ended_is_waited_on_whole_and_left_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, started) = begun_on_tern(dir.path()).await;
    tokio::time::pause();
    let began = tokio::time::Instant::now();
    let proved = skiff.proved(started, PATIENCE).await;
    let waited = began.elapsed();
    tokio::time::resume();

    let unproved = proved.expect_err("no session of it was present, so it is no start to join");
    assert!(
        waited >= PATIENCE,
        "it is waited on the whole of its patience: {waited:?}"
    );
    let left = format!(
        "it started on tern as 5e55, but no session of it was present within {} seconds, so it \
         is left on tern, where it started",
        PATIENCE.as_secs()
    );
    assert!(
        unproved.why.starts_with(&left),
        "it is left where it started: {}",
        unproved.why
    );
    assert!(
        !unproved.early,
        "nothing says its hold ended there: {unproved:?}"
    );
}
