//! A return a session's own holder made inside its node's wait,
//! which the node didn't see.
//!
//! A harness sets a session's done file aside as the session's log
//! opens, so once the holder has run the session on the word, the
//! word answers no done file that stands. A node that took such a
//! word for one nothing can run on would count the return for
//! nothing. Where a hold still names the session as the wait ends,
//! the node reads nothing of the handover and the note laid ahead
//! of the word stays; where the node takes the word back, a done
//! file gone by then is read as a return made, and the note stays
//! too.

use super::unsaid::{ends_unbrought, third_is_given_its_word};
use super::*;

// The session's holder runs it on the word as the node waits: its
// done file is set aside, and no look of the node's shows it
// running, as a loaded machine may leave it, so the node's wait
// ends on the hold that still names it. The note laid ahead of the
// word stays: it is the third, and an agent's next carry waits. The
// node reads nothing of the handover on that road, so what this
// holds past the note laid ahead is that no read of a handover its
// session ran from takes the note back there.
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

// The session's holder runs it on the word as the node waits, and
// the hold that named it ends inside that wait too, as where its
// join ended. The node finds no done file to start from, takes its
// word back and starts nothing. A done file gone is what a harness
// leaves as the session's log opens, so the note stays all the
// same: it is the third, and an agent's next carry waits.
#[tokio::test]
async fn a_return_made_unseen_whose_hold_ended_is_counted_though_its_word_goes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    vouches(&mut skiff, AGENT);
    let (first, failing, join) = third_is_given_its_word(dir.path(), &skiff, &session).await;
    fs::remove_file(handover_of(&skiff).join("s-harbour.done.json"))
        .expect("its done file is set aside");
    ends_unbrought(dir.path(), &skiff, failing, join).await;
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "its word is taken back"
    );
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "the return its holder made unseen is counted, its hold ended or not"
    );
}
