//! What bounds the log's word of groups a session lists that don't
//! count, tried through the worker socket's own memory of it, which
//! the home end of a worker's link shares the rule of.

use std::time::Duration;

use super::*;

/// The sessions `lane00` to `lane63`.
fn lanes() -> Vec<String> {
    (0..64).map(|n| format!("lane{n:02}")).collect()
}

// Our second round on #891 (F48): the cap was pinned inside one
// instant alone. No more than 64 are said of in a minute, whatever
// the sessions; one past them is kept for none, so it is said once
// the minute is over, to the second, and the one said of longest ago
// is then forgotten for it and said anew when it next lists any.
#[tokio::test(start_paused = true)]
async fn no_more_than_64_sessions_are_said_of_in_a_minute_and_the_next_a_minute_on() {
    let holdings = Holdings::default();
    for lane in lanes() {
        assert!(holdings.uncounted_rose(&lane, 1), "{lane} is said of");
    }
    assert!(
        !holdings.uncounted_rose("late", 1),
        "a 65th in the minute is said of"
    );
    tokio::time::advance(Duration::from_secs(59)).await;
    assert!(
        !holdings.uncounted_rose("late", 1),
        "and again before the minute is over"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    assert!(
        holdings.uncounted_rose("late", 1),
        "one not said of is kept for none, so the minute over it is said"
    );
    assert!(
        !holdings.uncounted_rose("lane01", 1),
        "one still remembered is said of again"
    );
    assert!(
        holdings.uncounted_rose("lane00", 1),
        "the one said of longest ago was forgotten for it, so it is said anew"
    );
}

// F48 again: a session said of again moves to the back of what is
// remembered, so the next forgotten is the one said of longest ago,
// not the one first said of; and a rise is said a minute on, to the
// second.
#[tokio::test(start_paused = true)]
async fn a_session_said_of_again_is_the_last_to_be_forgotten() {
    let holdings = Holdings::default();
    for lane in lanes() {
        assert!(holdings.uncounted_rose(&lane, 1), "{lane} is said of");
    }
    tokio::time::advance(Duration::from_secs(60)).await;
    assert!(
        holdings.uncounted_rose("lane00", 2),
        "a rise a minute on is said"
    );
    assert!(holdings.uncounted_rose("late", 1), "a new one is said of");
    assert!(
        !holdings.uncounted_rose("lane00", 2),
        "the one just said of again was forgotten for the new one"
    );
    assert!(
        holdings.uncounted_rose("lane01", 1),
        "the one said of longest ago wasn't the one forgotten"
    );
}

// Our second round on #891 (F54): a session's id is its own word, of
// any length, and was remembered whole for each of 64 sessions. It is
// remembered by its first 128 bytes, so two that differ only past
// them are one to the log.
#[tokio::test(start_paused = true)]
async fn a_session_is_remembered_by_no_more_than_128_bytes_of_its_id() {
    let holdings = Holdings::default();
    let long = "s".repeat(128);
    assert!(holdings.uncounted_rose(&format!("{long}a"), 1), "said of");
    assert!(
        !holdings.uncounted_rose(&format!("{long}b"), 1),
        "one that differs past 128 bytes is said of apart"
    );
    assert!(
        holdings.uncounted_rose(&format!("{}b", &long[1..]), 1),
        "one that differs within them isn't"
    );
}
