//! The turns an ask of the machine a node hangs from waits for: as
//! many at once as the node asks, and how long an ask past them
//! waits, read off a clock the test holds still.

use std::time::Duration;

use super::super::Hyphae;

// PROTOCOL.md, The Worker Socket: "an ask past them waits its turn
// here for ten seconds". A test's node waited four, so no test read
// the wait a node has (our council 000041, F20).
#[tokio::test(start_paused = true)]
async fn an_ask_past_the_two_a_node_asks_at_once_waits_ten_seconds_for_a_turn() {
    let hyphae = Hyphae::at(None);
    let one = hyphae.asking().await;
    let two = hyphae.asking().await;
    assert!(one.is_some() && two.is_some(), "two are asked at once");
    let began = tokio::time::Instant::now();
    assert!(hyphae.asking().await.is_none(), "and no third");
    assert_eq!(
        began.elapsed(),
        Duration::from_secs(10),
        "which waits ten seconds for a turn, and is then told to ask again"
    );
    drop(one);
    assert!(
        hyphae.asking().await.is_some(),
        "a turn given back is the next asker's, the wait that lapsed keeping none"
    );
}
