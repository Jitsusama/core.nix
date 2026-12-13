//! The minute the count says a wait ends at, at times written here.
//!
//! The count reads no clock: it is handed the time it is asked at.
//! The cases beside these date their carries by the clock, so none
//! of them lays one on a whole minute in every run. These lay
//! theirs on a whole minute and a little to either side of one,
//! and hold the minute said for each as it is written here, with
//! no rounding of their own.

use jiff::{SignedDuration, Timestamp};

use crate::node::carried::paced::Returns;

/// A whole minute to lay carries about.
const MINUTE: Timestamp = Timestamp::UNIX_EPOCH;

/// When `minutes` after [`MINUTE`] is.
fn on(minutes: i64) -> Timestamp {
    MINUTE + SignedDuration::from_mins(minutes)
}

/// Holds what the count says of the session `s-harbour` with three
/// failed carries noted, one begun at `earliest` and two begun one
/// and two minutes after [`MINUTE`]: that the wait ends at `said`,
/// to an agent asking ten minutes after [`MINUTE`] and to one
/// asking a minute before `said`, and that one asking at `said` is
/// let.
#[track_caller]
fn ends_at(earliest: Timestamp, said: Timestamp) {
    let returns = Returns::default();
    for began in [earliest, on(1), on(2)] {
        returns.note("s-harbour", began);
    }
    assert_eq!(
        returns.again("s-harbour", on(10)),
        Some(said),
        "with the earliest begun at {earliest}, the wait ends at {said}"
    );
    assert_eq!(
        returns.again("s-harbour", said - SignedDuration::from_mins(1)),
        Some(said),
        "an agent asking a minute before {said} is told that minute still"
    );
    assert_eq!(
        returns.again("s-harbour", said),
        None,
        "and one asking at {said}, the minute told, is let"
    );
}

// An hour on from a carry begun on a whole minute is a whole minute
// itself, and that is the minute said: an agent told it asks at it
// and is let, so the minute after would have it wait one for
// nothing.
#[test]
fn a_wait_from_a_carry_begun_on_a_whole_minute_ends_an_hour_on_to_the_minute() {
    ends_at(MINUTE, on(60));
}

// An hour on from a carry begun off a whole minute falls partway
// through one, and the minute said is the next whole one, however
// little of a minute the carry began past: an agent asking at the
// whole minute before would still be held. One begun a nanosecond
// short of a whole minute has its hour up a nanosecond short of
// one too, and is held to that minute.
#[test]
fn a_wait_from_a_carry_begun_off_a_whole_minute_ends_at_the_next_whole_minute() {
    for past in [
        SignedDuration::from_nanos(1),
        SignedDuration::from_secs(20),
        SignedDuration::from_secs(40),
    ] {
        ends_at(MINUTE + past, on(61));
    }
    ends_at(MINUTE - SignedDuration::from_nanos(1), on(60));
}
