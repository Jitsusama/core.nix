//! How long the daemon waits: for its next pass, and before it starts a
//! feed that stopped again.

use super::{backoff, until_pass};
use std::time::Duration;

// The time left shrinks as the wait goes by and stops at nothing, so a
// pass falls due once its whole wait has gone by, and stays due however
// late the loop comes to ask.
#[test]
fn a_pass_falls_due_as_its_wait_runs_out() {
    let took = Duration::from_secs(16);
    assert_eq!(
        until_pass(true, took, Duration::from_secs(60)),
        Duration::from_secs(4),
        "the wait left didn't count down"
    );
    assert!(
        until_pass(true, took, Duration::from_secs(64)).is_zero(),
        "a pass wasn't due when its wait ran out"
    );
    assert!(
        until_pass(true, took, Duration::from_mins(15)).is_zero(),
        "a pass long overdue wasn't due"
    );
}

// Five seconds first, as the contract says, doubling while a feed
// keeps stopping quickly, and five again after one that ran a while.
#[test]
fn a_feed_that_keeps_failing_waits_longer_each_time() {
    let quick = Duration::from_secs(1);
    let first = backoff(None, quick);
    assert_eq!(first, Duration::from_secs(5));
    let second = backoff(Some(first), quick);
    assert_eq!(second, Duration::from_secs(10));
    let most = Duration::from_secs(300);
    assert_eq!(backoff(Some(most), quick), most);
    assert_eq!(backoff(Some(second), Duration::from_secs(600)), first);
}
