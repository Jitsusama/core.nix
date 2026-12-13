//! A return a session's own holder made inside its node's wait,
//! which the node didn't see.
//!
//! A harness sets a session's done file aside as the session's log
//! opens, so once the holder has run the session on the word, the
//! word answers no done file that stands. A node that read the
//! handover again after its wait would so take the word for one
//! nothing can run on, and count the return for nothing: the note
//! is judged by what the node itself did of the word, never by the
//! handover once the wait is over.

use super::*;

// The session's holder runs it on the word as the node waits: its
// done file is set aside, and no look of the node's shows it
// running, as a loaded machine may leave it, so the node's wait
// ends on the hold that still names it. The note laid ahead of the
// word stays: it is the third, and an agent's next carry waits.
#[tokio::test]
async fn a_return_made_inside_the_nodes_wait_and_unseen_by_it_is_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let first = comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    let (_, failing) = is_given_its_word(&skiff, &session, 30).await;
    fs::remove_file(handover_of(&skiff).join("s-harbour.done.json"))
        .expect("its done file is set aside");
    let asked = said_to(&skiff, "HARBOR").len();
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its wait is over");
    assert_eq!(
        said_to(&skiff, "HARBOR").len(),
        asked,
        "the node didn't see it run here, so it asked it nothing"
    );
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "the return its holder made unseen is counted"
    );
}
