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

/// Has `skiff`'s node judge its sessions again as its loop does once
/// a machine tells of one, and waits that judgement out: apart, one
/// at a time, begun after this ask ([`Shared::judged_anew`]). The
/// wait a failing begins has its own judgement running apart by
/// now, which may have read the store before the case wrote to it.
/// A judgement by the case's own hand ([`Shared::read_sessions`])
/// stood beside that one: where the one apart set the sessions
/// last, they stood short of what the case wrote, and the node
/// started the session it should have left.
pub(in crate::node::tests) async fn judged_as_told(skiff: &Shared<Memory>) {
    assert!(
        skiff.judged_anew(PATIENCE).await,
        "wanted its sessions judged again once a machine told of one"
    );
}
