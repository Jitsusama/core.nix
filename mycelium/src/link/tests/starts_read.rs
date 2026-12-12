//! When a start's line was read off the link, kept until the link's
//! loop hears that start.
//!
//! Our council on the change that counts a start's wait from its
//! read (000013, F1, F9, F16), 10 December 2026: a start refused
//! before it is heard, as a worker's plain start is, left its moment
//! kept for the life of the link, and once 1024 were kept no start
//! after was noted: each was counted from when it was heard again,
//! for good, with nothing said. The numbers are spelt here as they
//! are ruled, so these tests name nothing that came with the bound.

use super::*;

/// A start asked as `ask` that says its asker still waits.
fn start_that_waits(ask: u64) -> Frame {
    let start: Start =
        serde_json::from_value(json!({"work": {}, "command": ["pi"]})).expect("a start");
    Frame::Start {
        ask,
        start: Box::new(start),
        within: Some(30_000),
    }
}

// The one read longest ago gives way to one read past the most kept.
#[tokio::test(start_paused = true)]
async fn a_start_read_past_the_most_kept_takes_the_place_of_the_one_read_longest_ago() {
    // The link's own, which the tests' file of that name hides here.
    let starts = crate::link::node_away::StartsRead::default();
    // Read first under the highest number, so what gives way is
    // the one read longest ago and not the lowest asked.
    starts.read(&start_that_waits(9000));
    tokio::time::advance(Duration::from_secs(1)).await;
    // None of these is ever heard, as a start refused before its
    // hearing is not.
    for ask in 1..1024 {
        starts.read(&start_that_waits(ask));
    }
    tokio::time::advance(Duration::from_secs(1)).await;
    let read = tokio::time::Instant::now();
    starts.read(&start_that_waits(1024));
    tokio::time::advance(Duration::from_secs(5)).await;

    let now = tokio::time::Instant::now();
    assert_eq!(
        (starts.heard(1024), starts.heard(9000), starts.heard(1)),
        (read, now, now - Duration::from_secs(6)),
        "the start past the most kept is counted from its read, the one read longest ago \
         from when it is heard, and one read after that from its own read still"
    );
}
