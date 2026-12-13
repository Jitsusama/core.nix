//! A word the session's harness opens nothing on.
//!
//! A start that never left the machine fails at a step only a
//! newer harness believes. Where a session's harness never said it
//! does, the node leaves the word, starts nothing and says the
//! session rests closed. The word still stands, and the node has
//! only the session's own claim that nothing opens on it, so the
//! note laid ahead of it stays: that carry is counted for its hour
//! though no return may come of it.

use super::super::carry_failed::arrival_answered;
use super::*;

// The third carry's every start was answered nowhere by skiff's own
// placement, and its line keeps no step its harness believes. The
// word is left at that step and nothing is started; the carry is
// counted, so an agent's next carry waits. No hold names the
// session by then, so a node that asked its start all the same
// would be refused it here, and take the note back.
#[tokio::test]
async fn a_failed_carry_whose_word_its_harness_opens_nothing_on_is_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let first = comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    fs::remove_file(dir.path().join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    let began = leaves_for_a_carry(&skiff, 30);
    let why = arrival_answered(&skiff)
        .await
        .expect_err("skiff knows no tern to start it on");
    let why = format!("HARBOR didn't start on tern: {why}");
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "KESTRL", ("start", &why)),
    )
    .await
    .expect("it ends, nothing to wait for");
    let word = word_left(&skiff, "s-harbour").expect("the word is left");
    assert_eq!(
        word["step"],
        json!("start-unsent"),
        "at the step its harness never said it believes: {word}"
    );
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "the carry whose word stands is counted"
    );
}
