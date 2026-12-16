//! What a case of `../carry_failed.rs` waits on as its node fails a
//! carry.

use super::*;

/// Runs `failing` until skiff's node has left the word for HARBOR's
/// session in its handover, as it does before it waits on the hold
/// that names it.
pub(in crate::node::tests) async fn word_seen(
    skiff: &Shared<Memory>,
    failing: &mut (impl Future<Output = ()> + Unpin),
) {
    tokio::time::timeout(PATIENCE, async {
        loop {
            tokio::select! {
                () = &mut *failing => panic!("it ended before the word was seen"),
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            if word_left(skiff, "s-harbour").is_some() {
                break;
            }
        }
    })
    .await
    .expect("the word is left");
}

/// Judges `skiff`'s sessions again by the case's own hand, once the
/// judgement its node's wait began apart has ended ([`judged_out`]).
/// That one runs on a thread of its own while the case goes on: where
/// it read the store before the case told it a presence and set the
/// sessions after the case's own judgement did, they stand short of
/// that presence, and the wait starts the session it should leave.
pub(in crate::node::tests) fn judged_after_the_waits_own(skiff: &Shared<Memory>) {
    judged_out(skiff);
    skiff.read_sessions();
}
