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
