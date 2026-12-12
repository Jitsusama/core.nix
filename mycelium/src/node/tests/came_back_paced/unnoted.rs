//! A carry asked of a session after its own holder took it back from
//! a failed carry and before the node noted that return.
//!
//! A node notes that a failed carry closed a session and ran it
//! again once it has seen the session run here again and asked it to
//! go on, and it looks for the session every half second. So a
//! session stands here, where a carry of it may be asked, a little
//! before the return that brings it to its count is noted. This
//! holds what a carry asked in that time is answered, and what one
//! asked after it is.

use super::*;

// A row on the look ahead of an order (12 December 2026): the look
// a command asks again of the sessions it already told is asked the
// count too, and was thought to refuse them only where a clock is
// set back, since a session just ordered has no carry in flight to
// come back from. It has one where its own holder took it back from
// a third failed carry and the node hasn't yet seen it run: a carry
// asked then reads two returns and is let past the count, and one
// asked once the node has noted the third waits.
#[tokio::test]
async fn a_carry_asked_before_a_third_return_is_noted_is_let_past_the_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let first = comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    let (_, noting) = is_taken_back_from_a_carry(&skiff, &session, 30).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        let_past("s-harbour"),
        "it runs here again, its third return not yet noted"
    );
    tokio::time::timeout(PATIENCE, noting)
        .await
        .expect("the node sees it run here again");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "and waits once the node has noted it"
    );
}
