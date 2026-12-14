//! The test of what a node's waiting ways do where its machine's
//! address comes and goes again before it has stood (RETRIES.md): a
//! move to no address is no return of the network, so no way is
//! dialled for the address that left, and the one that comes back
//! after it wakes each way once it has stood. Time stands still but
//! for what the test waits on.

use super::one_budget::{Fails, keeping};
use super::*;
use crate::link::moved::Sends;
use crate::link::refused::Bringing;

// A move was acted on four seconds after it was counted whatever the
// machine's addresses did meanwhile: one that left again a second on
// had every waiting way dialled into no network, two a second, and
// the address that came back for good found those dials still
// running and woke none.
#[tokio::test(start_paused = true)]
async fn an_address_that_goes_again_wakes_no_way_until_one_is_back_and_has_stood() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(55, Fails::Unheard, Bringing::default());
    // No link ever came up, so by now each way waits ten minutes and
    // none is due for eight more.
    tokio::time::sleep(Duration::from_secs(1130)).await;
    node.dialled(began);
    let moved = tokio::time::Instant::now();
    // An address comes, counted at one second, and is gone at the
    // look at three.
    node.moves_at(moved, 500).await;
    tokio::time::sleep_until(moved + Duration::from_millis(2_500)).await;
    *node.sends.lock().expect("what it sends from") = Sends::default();
    tokio::time::sleep_until(moved + Duration::from_secs(20)).await;
    let gone = node.dialled(moved);
    assert!(
        gone.is_empty(),
        "no way is dialled for an address that left before it had stood four seconds: \
         {gone:?}"
    );
    // One is back, counted at twenty-one seconds.
    node.moves_at(moved, 20_500).await;
    tokio::time::sleep_until(moved + Duration::from_secs(75)).await;
    let dialled = node.dialled(moved);
    let mut times = BTreeMap::new();
    for (machine, _) in &dialled {
        *times.entry(*machine).or_insert(0) += 1;
    }
    assert_eq!(
        times.values().copied().collect::<Vec<_>>(),
        vec![1; 55],
        "each way is dialled once for the address that came back: {dialled:?}"
    );
    assert_eq!(
        dialled.iter().map(|(_, at)| *at).min(),
        Some(Duration::from_secs(25)),
        "the first once that address has stood four seconds"
    );
}
