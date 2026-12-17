//! A start another machine's node began, proved as a sprout's is: what
//! the proof says where no session of it is ever present there, and
//! what it says once this node's book of starts keeps how the hold it
//! began there ended. Tern is a stand-in that answers the start as
//! begun; how its hold ended is told the book as the end of skiff's
//! link with tern tells one; and the clock is stopped while each proof
//! waits, so no case's outcome waits on a real one.

use std::path::Path;

use super::super::PATIENCE;
use super::super::far::{skiff_asking_tern, started_on_tern};
use crate::node::Shared;
use crate::node::proved::Unproved;
use crate::store::memory::Memory;
use crate::wire::Started;
use crate::wire::relayed_ended::HoldEnded;

/// The hold tern's stand-in answers skiff's start as.
const HELD: &str = "5e55";

/// Skiff's node in `dir`, and the start of a session the person asked
/// it for that tern answered as begun, held there as [`HELD`].
async fn begun_on_tern(dir: &Path) -> (Shared<Memory>, Started) {
    let skiff = skiff_asking_tern(dir, &Memory::default(), &[HELD]).await;
    let started = started_on_tern(&skiff, &["pi"], true).await;
    (skiff, started)
}

/// Tells skiff's book, as the end of its link with tern tells it, that
/// the hold [`HELD`] ended there 40 milliseconds after it was held,
/// with the code `exit` or by the signal `signal`.
fn ended_on_tern(skiff: &Shared<Memory>, exit: Option<i32>, signal: Option<i32>) {
    let ended = HoldEnded {
        held: HELD.to_owned(),
        after_ms: 40,
        exit,
        signal,
    };
    let (kept, _) = skiff.starts.ended_from("tern", &[ended]);
    assert_eq!(
        kept, 1,
        "skiff's book keeps the end on the start it counted"
    );
}

/// Why skiff's node says no session was present of a start begun on
/// tern whose hold its book says ended, with `exit` or by `signal`,
/// before the proof began.
async fn refused_once_ended(exit: Option<i32>, signal: Option<i32>) -> Unproved {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, started) = begun_on_tern(dir.path()).await;
    ended_on_tern(&skiff, exit, signal);
    tokio::time::pause();
    let proved = skiff.proved(started, PATIENCE).await;
    tokio::time::resume();
    proved.expect_err("a start whose hold ended is no start to join")
}

// PUR3W9 3f740a7c and 63c0c7a8: starts another machine's node answered
// as started, whose holds ended there with no session ever present.
// Their asker waited the whole of a sprout's patience and was told
// only that none was present, ending on words that join a hold long
// gone. The book of the node that asked keeps how such a hold ended,
// told by the end of its link with that machine, so the proof reads
// it there and says how and when, as it says of one that ended here.
#[tokio::test]
async fn a_start_begun_afar_whose_hold_left_with_a_code_is_refused_saying_how_and_when() {
    let unproved = refused_once_ended(Some(127), None).await;

    assert_eq!(
        unproved.why,
        "it started on tern as 5e55, which exited 127 there 40 ms after it was held, before a \
         session of it was present",
        "how and when its hold ended there, and no words that join it"
    );
    assert!(
        unproved.early,
        "asked again of tern it would end the same: {unproved:?}"
    );
    assert_eq!(
        unproved.line, None,
        "no link carries a line its program drew"
    );
}

// A book keeps the signal that ended a hold where no code was read,
// and neither where its holder's own end went unread.
#[tokio::test]
async fn a_start_begun_afar_whose_hold_a_signal_ended_is_refused_saying_which() {
    let unproved = refused_once_ended(None, Some(9)).await;

    assert_eq!(
        unproved.why,
        "it started on tern as 5e55, which was killed by signal 9 there 40 ms after it was \
         held, before a session of it was present",
        "the signal that ended its hold there"
    );
    assert!(
        unproved.early,
        "asked again of tern it would end the same: {unproved:?}"
    );
}

#[tokio::test]
async fn a_start_begun_afar_whose_hold_ended_unread_is_refused_saying_only_when() {
    let unproved = refused_once_ended(None, None).await;

    assert_eq!(
        unproved.why,
        "it started on tern as 5e55, which ended there 40 ms after it was held, before a \
         session of it was present",
        "that its hold ended there, and no code or signal where the book keeps neither"
    );
    assert!(
        unproved.early,
        "asked again of tern it would end the same: {unproved:?}"
    );
}

// The end of a link tells how a hold ended when the machine it ended
// on next says its ends, which may be well into the wait. The proof
// is refused as the book comes to keep it, and never waits out what
// is left of its patience for a session that can't come.
#[tokio::test]
async fn a_start_begun_afar_whose_hold_ends_while_it_is_waited_on_is_refused_then() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, started) = begun_on_tern(dir.path()).await;
    tokio::time::pause();
    let began = tokio::time::Instant::now();
    let proving = skiff.proved(started, PATIENCE);
    tokio::pin!(proving);
    let unanswered = tokio::time::timeout(PATIENCE / 3, &mut proving).await;
    assert!(
        unanswered.is_err(),
        "it waits while no session is present and no end is told: {unanswered:?}"
    );
    ended_on_tern(&skiff, Some(1), None);
    let proved = proving.await;
    let waited = began.elapsed();
    tokio::time::resume();

    let unproved = proved.expect_err("a start whose hold ended is no start to join");
    assert!(
        unproved.early,
        "it is said to have ended there: {unproved:?}"
    );
    assert!(
        waited < PATIENCE / 2,
        "it is refused as its end is told, a third of its patience in, and was {waited:?} in"
    );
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
