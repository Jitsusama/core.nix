//! How long the daemon waits: for its next pass, and before it starts a
//! feed that stopped again.

use super::{Refresh, backoff, before_any_pass, due, until_pass, wait_for};
use std::sync::mpsc;
use std::time::{Duration, Instant};

// The next pass is due five minutes after the last one ended. The time
// left shrinks as the wait goes by and stops at nothing, so a pass falls
// due once its whole wait has gone by, and stays due however late the
// loop comes to ask.
#[test]
fn a_pass_falls_due_five_minutes_after_the_last_ended() {
    assert_eq!(
        until_pass(Duration::ZERO),
        Duration::from_mins(5),
        "a pass just ended didn't leave the next five minutes off"
    );
    assert_eq!(
        until_pass(Duration::from_secs(296)),
        Duration::from_secs(4),
        "the wait left didn't count down"
    );
    assert!(
        until_pass(Duration::from_mins(5)).is_zero(),
        "a pass wasn't due when its wait ran out"
    );
    assert!(
        until_pass(Duration::from_mins(15)).is_zero(),
        "a pass long overdue wasn't due"
    );
}

// Pi's logs moving once brought a pass four times the last one's length
// after it, 30 seconds at the least, and with some ninety sessions
// writing them on 16 December they always moved. Now only the wait
// running out brings a pass, or a refresh somebody waits on: at once
// where no feed is asked, else once each feed asked has said something
// back or the refresh has waited long enough.
#[test]
fn only_its_wait_or_a_refresh_brings_a_pass() {
    let now = Instant::now();
    let short = Duration::from_secs(299);
    let (client, _answer) = mpsc::channel();
    let asked = |owed: &[&str], until: Instant| Refresh {
        waiting: vec![client.clone()],
        owed: owed.iter().map(|&feed| feed.to_owned()).collect(),
        until,
    };
    let unasked = Refresh {
        waiting: Vec::new(),
        owed: vec!["plan".to_owned()],
        until: now,
    };
    assert!(
        !due(&unasked, short, now),
        "a pass was due a second short of its wait with no refresh waited on"
    );
    assert!(
        due(&unasked, Duration::from_mins(5), now),
        "a pass wasn't due once its wait ran out"
    );
    assert!(
        due(&asked(&[], now + short), Duration::ZERO, now),
        "a refresh that asked no feed didn't bring a pass at once"
    );
    let later = now + Duration::from_secs(10);
    assert!(
        !due(&asked(&["plan"], later), Duration::ZERO, now),
        "a refresh brought a pass before the feed it asked had said anything back"
    );
    assert!(
        due(&asked(&["plan"], later), Duration::ZERO, later),
        "a refresh that waited long enough on a feed didn't bring a pass"
    );
}

// A start has made no pass, and its first is due at once, not a wait
// after the start.
#[test]
fn the_first_pass_after_a_start_is_due_at_once() {
    assert!(
        until_pass(before_any_pass().elapsed()).is_zero(),
        "a start's first pass waited"
    );
}

// The loop sleeps until something is owed, and a pass is: with nothing
// else owed sooner it wakes as the pass falls due, five minutes after
// the last ended, and at once, by its least wait, for one overdue.
#[test]
fn the_loop_sleeps_until_a_pass_is_due() {
    let refresh = Refresh {
        waiting: Vec::new(),
        owed: Vec::new(),
        until: Instant::now(),
    };
    let secs = Duration::from_secs;
    let wait = |since: u64| wait_for(&[], &refresh, secs(since), Duration::from_mins(10));
    let least = Duration::from_millis(100);
    assert_eq!(
        [wait(0), wait(200), wait(300), wait(900)],
        [secs(300), secs(100), least, least],
        "with a beat owed in ten minutes the loop didn't sleep until a pass is due"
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
