//! The turns an ask of the machine a node hangs from waits for: as
//! many at once as the node asks, how long an ask past them waits and
//! in what order, read off a clock the test holds still.

use std::future::Future;
use std::pin::Pin;
use std::task::Poll;
use std::time::Duration;

use super::super::Hyphae;

/// Whether `asking`, given one go at its turn, still waits for it.
async fn waits<F: Future>(asking: &mut Pin<&mut F>) -> bool {
    std::future::poll_fn(|context| Poll::Ready(asking.as_mut().poll(context).is_pending())).await
}

/// How long an ask past the two `hyphae` asks at once waited before
/// it was told to ask again, both turns out the while.
async fn lapsed(hyphae: &Hyphae) -> Duration {
    let one = hyphae.asking().await;
    let two = hyphae.asking().await;
    assert!(one.is_some() && two.is_some(), "two are asked at once");
    let began = tokio::time::Instant::now();
    assert!(hyphae.asking().await.is_none(), "and no third");
    began.elapsed()
}

// PROTOCOL.md, The Worker Socket: "an ask past them waits its turn
// here for ten seconds", "in the order it came". A test's node waited
// four, so no test read the wait a node has (our council 000041,
// F20), and the order was proved only where an ask through the
// socket happened to be in line (our council 000045, F13).
#[tokio::test(start_paused = true)]
async fn an_ask_past_the_two_a_node_asks_at_once_waits_ten_seconds_for_a_turn_in_the_order_it_came()
{
    let hyphae = Hyphae::at(None);
    assert_eq!(
        lapsed(&hyphae).await,
        Duration::from_secs(10),
        "which waits ten seconds for a turn, and is then told to ask again"
    );
    // The wait that lapsed kept no turn: both are there to take.
    let one = hyphae.asking().await;
    let two = hyphae.asking().await;
    assert!(one.is_some() && two.is_some(), "two are asked at once");
    // Two more wait in line, in the order each first asked.
    let mut first = std::pin::pin!(hyphae.asking());
    let mut second = std::pin::pin!(hyphae.asking());
    assert!(
        waits(&mut first).await && waits(&mut second).await,
        "an ask past two waits"
    );
    // A turn given back is the first's, though the second asks for
    // it before the first looks again.
    drop(one);
    assert!(waits(&mut second).await, "one that came later still waits");
    let turn = first.await;
    assert!(turn.is_some(), "the one that came first has the turn");
    drop(turn);
    assert!(second.await.is_some(), "and then the one after it");

    // A wait a test gives its node is the one that node keeps, so a
    // test that gives one long enough to never lapse has it (our
    // council 000045, F6, F11).
    let hyphae = Hyphae::at(None).asking_within(Duration::from_secs(1));
    assert_eq!(lapsed(&hyphae).await, Duration::from_secs(1), "its own");
}
