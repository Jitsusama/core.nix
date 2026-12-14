//! A start that waits for a machine to be fed. What is here is read
//! by these cases alone, and the cases lie beside, by what each is
//! of. More cases of this wait are in `../mod.rs` still, and those of
//! a start asked beside one that waits are in `waits_beside.rs`.

use super::*;

mod anew;
mod starts;
mod unfed;

/// What the log is told as a start begins to wait for osprey
/// to be handed Delta's token, and that and GitHub's sign-in.
const WAITS_FOR_DELTA: &str =
    "osprey linked, its own record saying a session there would lack delta, so the start";
const WAITS_FOR_BOTH: &str =
    "osprey linked, its own record saying a session there would lack delta and github, so";

/// What the log is told as such a wait ends, the machine fed, and as
/// its time runs out.
const FED: &str = "no longer says a session there would lack";
const UNFED: &str = "wasn't handed what it lacks";

/// Waits until this test's log is told a line holding `words`, as
/// what watches a machine left unfed tells it, in a turn of its own.
async fn until_told(words: &str) {
    // Nothing tells a test when a line is said, so it looks again
    // every few milliseconds until it is.
    tokio::time::timeout(PATIENCE, async {
        while !told(words) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the log is told `{words}`: {:?}", crate::lines::said()));
}

/// Whether a start of osprey asked of `skiff` now, osprey stopped
/// again and woken for it, osprey lacking Delta's token,
/// waits for the machine to be fed, the whole time a node gives.
async fn waits_to_be_fed_delta(
    skiff: &Shared<Memory>,
    dials: &mut mpsc::UnboundedReceiver<(Made, Arc<Notify>)>,
) -> bool {
    osprey_is_stopped_again(skiff);
    let (refused, waits) = woken_lacking(skiff, dials, &["delta"]).await;
    refused.is_none() && waits
}

/// What a start of osprey asked of `skiff` now, osprey stopped
/// again and woken for it, osprey lacking `lacks`, is refused
/// with at once; nothing where it waits, or was refused with
/// anything but that osprey lacks the same still.
async fn refused_as_unfed_still(
    skiff: &Shared<Memory>,
    dials: &mut mpsc::UnboundedReceiver<(Made, Arc<Notify>)>,
    lacks: &[&str],
) -> Option<String> {
    osprey_is_stopped_again(skiff);
    let (refused, _) = woken_lacking(skiff, dials, lacks).await;
    refused.filter(|refused| {
        refused.contains("before to be handed what it lacks, and lacks the same still")
    })
}
