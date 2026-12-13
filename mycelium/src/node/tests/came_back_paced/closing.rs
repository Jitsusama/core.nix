//! A session still closing as its node's first wait for it ends.
//!
//! A session told to carry writes its done file and then ends. The
//! node waits for that end before it turns to bring the session
//! back, and one that still runs once the wait is over is left as
//! it is; but the word is said of every done file the failed carry
//! left, so its holder may run it again on that word once it has
//! ended. The note is laid for each session that left, whether or
//! not the node saw it end.

use super::*;

// The session wrote its done file and still runs as the node's
// wait ends. Its word is left, and the return that word allows is
// counted: it is the third, so an agent's next carry waits.
#[tokio::test]
async fn a_session_still_closing_as_its_word_is_left_is_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let first = comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    let began = leaves_for_a_carry(&skiff, 30);
    // It hasn't ended.
    present(&skiff, "s-harbour", "HARBOR");
    let asked = said_to(&skiff, "HARBOR").len();
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "KESTRL", ("push", WHY)),
    )
    .await
    .expect("it ends once its wait is over");
    assert_eq!(
        said_to(&skiff, "HARBOR").len(),
        asked,
        "it was left as it is, and asked nothing"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "its word is left all the same"
    );
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "the return its word allows is counted"
    );
}
