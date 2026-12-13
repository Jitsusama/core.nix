//! A return a node noted and then stopped before it left its word.
//!
//! The node notes a return ahead of its word, and keeps what it
//! counts in its memory alone, so the note of a node stopped
//! between the two is gone with it. Its record keeps that the
//! carry failed and that nobody was told of it, so the node started
//! again does of the carry what its failing did: it notes the
//! return as it brings the session back, once.

use super::super::stop_let_go::{eased, told_times};
use super::*;

// The record is laid as a node stopped after it kept the failure
// left it, with no word in the handover, and skiff is a node that
// has counted nothing, as one started again is. Its look brings the
// session back and notes that return once: with one return after it
// an agent's carry is let past, where a second note would have it
// wait, and with two after it waits, where no note would let it
// past.
#[tokio::test]
async fn a_return_a_stopped_node_left_no_word_of_is_noted_once_by_the_node_started_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    let failure = json!({"failed": format!("s-harbour:{began}"), "step": "push",
                         "said": jiff::Timestamp::now().to_string(), "why": WHY});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    skiff.settle_carries();
    let telling = Box::pin(told_times(&skiff, began, 1));
    let (_, _let_go) = given_and_held(dir.path(), telling).await;
    is_noted_once(
        dir.path(),
        &skiff,
        &session,
        "the return the node started again brought",
    )
    .await;
}
