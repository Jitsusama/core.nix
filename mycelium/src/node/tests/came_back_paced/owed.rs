//! A return the limits pacing agents refused, and the start it is
//! owed, made at a later look.
//!
//! The node notes a return ahead of its word and takes the note
//! back as the start it asks is refused. The look that asks the
//! owed start again does of the carry what its failing did, so it
//! notes the return as it brings the session back: once.

use super::super::paced_asked_again::agents_resumed_their_most;
use super::super::stop_let_go::{eased, paced_at_its_start, told_times};
use super::*;

// The start a failed carry is owed is made at the look once the
// limits have room. That return is noted once, by the look that
// made it: with one return after it an agent's carry is let past,
// where a note the refused start had left beside it would have it
// wait, and with two after it waits, where no note would let it
// past.
#[tokio::test]
async fn a_return_the_limits_paced_is_noted_once_as_the_start_it_is_owed_is_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eased(dir.path());
    agents_resumed_their_most(&skiff);
    let why = paced_at_its_start(&skiff).await;
    let failing = carry_fails(&skiff, (&session, began), "node@skiff", ("start", &why));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    // The look is made as two hours on: the limits said a minute
    // within the hour they count, and a book that has counted
    // nothing stands in for theirs by then.
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(2);
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-an-hour-on")));
    skiff.failed_untold_at(later);
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (_, _let_go) = given_and_held(dir.path(), telling).await;
    is_noted_once(
        dir.path(),
        &skiff,
        &session,
        "the return whose start was owed",
    )
    .await;
}
