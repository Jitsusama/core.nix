//! How long the daemon waits: for its next pass, and before it starts a
//! feed that stopped again.

use super::{NextPass, Refresh, backoff, due, wait_for};
use std::sync::mpsc;
use std::time::{Duration, Instant};

// The next pass is due five minutes after the last one ended. The time
// left shrinks as the wait goes by and stops at nothing, so a pass falls
// due once its whole wait has gone by, and stays due however late the
// loop comes to ask.
#[test]
fn a_pass_falls_due_five_minutes_after_the_last_ended() {
    let left = left_after(true);
    assert_eq!(
        left(0),
        Duration::from_mins(5),
        "a pass just ended didn't leave the next five minutes off"
    );
    assert_eq!(
        left(296),
        Duration::from_secs(4),
        "the wait left didn't count down"
    );
    assert!(
        left(300).is_zero(),
        "a pass wasn't due when its wait ran out"
    );
    assert!(left(900).is_zero(), "a pass long overdue wasn't due");
}

/// How long is left until the pass after one that `worked` or didn't, so
/// many seconds after it ended by both clocks.
fn left_after(worked: bool) -> impl Fn(u32) -> Duration {
    let ended = Instant::now();
    let next = NextPass::after(worked, ended, 1_000.0);
    move |gone: u32| {
        next.left(
            ended + Duration::from_secs(gone.into()),
            1_000.0 + f64::from(gone),
        )
    }
}

// A pass that failed may have replaced nothing the shell or a session
// reads, and five minutes more would carry `budgets.json` past the time
// it is trusted for. So it is tried again half a minute on, the least
// wait a pass had while pi's logs grew.
#[test]
fn a_pass_that_failed_is_tried_again_half_a_minute_on() {
    let left = left_after(false);
    assert_eq!(
        [left(0), left(29), left(30)],
        [30, 1, 0].map(Duration::from_secs),
        "a pass that failed wasn't tried again half a minute on"
    );
}

// The daemon's own clock stands still while the machine sleeps, and the
// wall's can be set back. The wait is counted by whichever says more has
// gone by: a laptop woken makes its pass at once, not five waking
// minutes on with last night's figures drawn, and a clock set back puts
// no pass off.
#[test]
fn a_sleep_counts_toward_the_wait_and_a_clock_set_back_takes_nothing_from_it() {
    let ended = Instant::now();
    let next = NextPass::after(true, ended, 1_000.0);
    let at = |own: u64, wall: f64| next.left(ended + Duration::from_secs(own), 1_000.0 + wall);
    assert!(
        at(10, 8.0 * 3600.0).is_zero(),
        "a pass wasn't due ten waking seconds after a night's sleep"
    );
    assert_eq!(
        at(10, 200.0),
        Duration::from_secs(100),
        "a sleep of some three minutes didn't count toward the wait"
    );
    assert_eq!(
        at(296, -3600.0),
        Duration::from_secs(4),
        "a wall's clock set back an hour put a pass off"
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
    let whole = Duration::from_mins(5);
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
        !due(&unasked, Duration::from_secs(1), now),
        "a pass was due a second short of its wait with no refresh waited on"
    );
    assert!(
        due(&unasked, Duration::ZERO, now),
        "a pass wasn't due once its wait ran out"
    );
    assert!(
        due(&asked(&[], now + whole), whole, now),
        "a refresh that asked no feed didn't bring a pass at once"
    );
    let later = now + Duration::from_secs(10);
    assert!(
        !due(&asked(&["plan"], later), whole, now),
        "a refresh brought a pass before the feed it asked had said anything back"
    );
    assert!(
        due(&asked(&["plan"], later), whole, later),
        "a refresh that waited long enough on a feed didn't bring a pass"
    );
}

// A start has made no pass, and its first is due at once, not a wait
// after the start.
#[test]
fn the_first_pass_after_a_start_is_due_at_once() {
    let now = Instant::now();
    assert!(
        NextPass::at_once(now, 1_000.0).left(now, 1_000.0).is_zero(),
        "a start's first pass waited"
    );
}

// The loop sleeps until something is owed, and a pass is: with nothing
// else owed sooner it wakes as the pass falls due, and at once, by its
// least wait, for one that is. A refresh waiting on a feed wakes it
// sooner, once it has waited long enough.
#[test]
fn the_loop_sleeps_until_a_pass_is_due() {
    let refresh = Refresh {
        waiting: Vec::new(),
        owed: Vec::new(),
        until: Instant::now(),
    };
    let secs = Duration::from_secs;
    let beat = Duration::from_mins(10);
    let wait = |left: u64| wait_for(&[], &refresh, secs(left), beat);
    assert_eq!(
        [wait(300), wait(100), wait(0)],
        [secs(300), secs(100), Duration::from_millis(100)],
        "with a beat owed in ten minutes the loop didn't sleep until a pass is due"
    );
    let (client, _answer) = mpsc::channel();
    let asked = Refresh {
        waiting: vec![client],
        owed: vec!["plan".to_owned()],
        until: Instant::now() + secs(10),
    };
    let waited = wait_for(&[], &asked, secs(300), beat);
    assert!(
        waited > secs(9) && waited <= secs(10),
        "with a refresh waiting ten seconds on a feed the loop slept {waited:?}"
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
