//! A carry asked of a session after its own holder took it back from
//! a failed carry and before the node saw it run here again.
//!
//! The node notes a return for each session that left for a failed
//! carry, ahead of the word it leaves for it. Once the word stands the
//! session's own holder may have it run again, and the node, which
//! looks for it every half second, sees that a little later. So the
//! session stands here, where a carry of it may be asked, before the
//! node has seen it. This holds that a carry asked in that time
//! finds the return counted.

use super::*;

// The session's own carry stands in for an orchestrator's order
// and a command's look, which ask the one count. Where the
// session's own holder took it back from a third failed carry and
// the node hasn't yet seen it run, a carry asked then waits, as one
// asked once the node has seen it does. Until the return was noted
// ahead of the word, the first of the two was let past the count,
// and each carry let so closed the session again.
#[tokio::test]
async fn a_carry_asked_before_the_node_sees_a_third_return_waits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let first = comes_back_from_a_carry(&skiff, &session, 50).await;
    comes_back_from_a_carry(&skiff, &session, 40).await;
    let (_, seeing) = is_taken_back_from_a_carry(&skiff, &session, 30).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "it runs here again, unseen by the node, its third return noted"
    );
    is_seen_again(&skiff, seeing).await;
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "and waits the same once the node has seen it"
    );
}
