//! What the journal is told of a pass: the first to work after a start,
//! always, and any that ran past the busiest wait. Until its first pass
//! ends a daemon writes no status and no heartbeat, so whoever reads a
//! start has only the journal to say when it ended and what it cost.

use super::{BUSIEST, Steps, ended, told};
use std::time::{Duration, Instant};

/// What a pass's steps are said to have cost, as `Steps::said` would.
fn steps() -> String {
    "logs 1.0 s; picture 2.0 s".into()
}

/// A pass whose steps mustn't be asked for, since nothing is said of it.
fn unasked() -> String {
    panic!("the steps of a pass nothing is said of were put into words")
}

// The first pass to work after a start is said however quick it was, with
// how long after the start it ended, which is when the status was first
// written, and what each step cost.
#[test]
fn the_first_pass_to_work_after_a_start_is_said_however_quick() {
    let said = told(
        Duration::from_millis(3_200),
        Some(Duration::from_millis(41_500)),
        steps,
    );
    assert_eq!(
        said.as_deref(),
        Some(
            "the first pass after the start worked 41.5 s after it and took 3.2 s: \
             logs 1.0 s; picture 2.0 s"
        ),
        "a quick first pass after a start wasn't said as it went"
    );
}

// A later pass is said only once it runs past the busiest wait, in the
// words it has had: one as long as that wait is still on time, and its
// steps aren't put into words for nobody.
#[test]
fn a_later_pass_is_said_only_past_the_busiest_wait() {
    assert_eq!(
        told(Duration::from_secs(3), None, unasked),
        None,
        "a quick pass after the first was journalled"
    );
    assert_eq!(
        told(BUSIEST, None, unasked),
        None,
        "a pass as long as the busiest wait was said to be past it"
    );
    let over = BUSIEST + Duration::from_millis(100);
    assert_eq!(
        told(over, None, steps).as_deref(),
        Some(
            "a pass took 120.1 s, past the 120 s a busy wait is capped at, so its warnings \
             came late: logs 1.0 s; picture 2.0 s"
        ),
        "a pass past the busiest wait wasn't said as it has been"
    );
}

// A pass that fails isn't the first to work: the start waits for the
// next. The pass that works answers it, once, and keeps what it showed;
// a pass after that is no first.
#[test]
fn the_first_is_the_first_pass_to_work_and_is_asked_once() {
    let mut started = Some(Instant::now());
    let mut kept: Option<(&str, Instant, Instant)> = None;
    let mut steps = Steps::begun();
    let failed = ended(
        Err("the history was busy".into()),
        &mut steps,
        &mut kept,
        &mut started,
    );
    assert_eq!(failed, None, "a pass that failed was called the first");
    assert!(
        started.is_some() && kept.is_none(),
        "a pass that failed took the start's answer, or kept a status"
    );
    let worked = ended(Ok("shown"), &mut steps, &mut kept, &mut started);
    assert!(
        worked.is_some(),
        "the first pass to work after a failed one wasn't called the first"
    );
    assert_eq!(
        kept.map(|(shown, _, _)| shown),
        Some("shown"),
        "a pass that worked didn't keep what it showed"
    );
    let later = ended(Ok("again"), &mut steps, &mut kept, &mut started);
    assert_eq!(
        later, None,
        "a second pass that worked was called the first"
    );
}

// A first pass that also ran past the busiest wait says both in its one
// line: that it was the first, and that its warnings came late.
#[test]
fn a_first_pass_past_the_busiest_wait_says_both() {
    let said = told(
        Duration::from_secs(300),
        Some(Duration::from_secs(420)),
        steps,
    );
    assert_eq!(
        said.as_deref(),
        Some(
            "the first pass after the start worked 420.0 s after it and took 300.0 s, past the \
             120 s a busy wait is capped at, so its warnings came late: logs 1.0 s; picture 2.0 s"
        ),
        "a slow first pass didn't say both that it was first and that it was late"
    );
}
