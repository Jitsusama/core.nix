//! What the count answers once the node's clock is set back, and
//! where a wait would end past the last time there is, at times
//! written here.
//!
//! The count keeps when each carry began and is handed the time it
//! is asked at, so a clock set back is an ask made at an earlier
//! time than one before it, and every note it keeps is younger by
//! as far as the clock went back. No note is let go as it goes
//! out of the hour, so one that had gone out counts again where
//! the clock went back far enough to put it within the hour.

use jiff::{SignedDuration, Timestamp};

use super::minute::on;
use crate::node::carried::paced::{Asks, Returns, refusal};

/// A week after `on(0)`.
fn a_week_on() -> Timestamp {
    on(7 * 24 * 60)
}

/// The count with three failed carries of the session `s-harbour`
/// noted, begun at the whole minute `on(0)` and one and two minutes
/// after it, so that an agent's carry of it waits until `on(60)`,
/// an hour after the earliest.
fn held_until_an_hour_on() -> Returns {
    let returns = Returns::default();
    for began in [on(0), on(1), on(2)] {
        returns.note("s-harbour", began);
    }
    returns
}

// Asked a week after the earliest of its carries began, and then
// at the last time a timestamp holds, the count holds nothing;
// asked after that at an earlier time, as a clock set back has
// it asked, it holds the carry again until the hour past the
// earliest by the clock as it then reads. A count that let a
// note go once it was out of the hour, at once, some hours on or
// as it was asked at that last time, or as another session's
// carry was noted, would hold nothing once the clock is set back.
#[test]
fn a_clock_set_back_puts_carries_gone_out_of_the_hour_into_the_count_again() {
    let returns = held_until_an_hour_on();
    assert_eq!(
        returns.again("s-harbour", a_week_on()),
        None,
        "with the three begun about a week ago, an agent is let"
    );
    assert_eq!(
        returns.again("s-harbour", Timestamp::MAX),
        None,
        "and at the last time there is, an agent is let"
    );
    returns.note("s-jetty", a_week_on());
    assert_eq!(
        returns.again("s-harbour", on(30)),
        Some(on(60)),
        "asked half an hour after the earliest began, as a clock set back asks, it is held"
    );
    assert_eq!(
        returns.again("s-harbour", on(60)),
        None,
        "and is let as that clock comes to an hour past the earliest"
    );
}

// The count keeps one time more than it counts. With four kept,
// the earliest stands behind the three counted, and is kept
// however long ago it began and however long before them. Once
// one of the three is taken back it is one of the three again,
// and a clock set back to within the hour of it has it counted.
// A count that let it go, as the three were noted over an hour
// after it or once it was out of the hour, would hold nothing at
// the last ask.
#[test]
fn a_clock_set_back_counts_a_carry_kept_behind_the_three_once_one_of_them_is_taken_back() {
    let returns = Returns::default();
    for began in [on(0), on(70), on(80), on(90)] {
        returns.note("s-harbour", began);
    }
    assert_eq!(
        returns.again("s-harbour", on(95)),
        Some(on(130)),
        "the last three began within the hour, so the wait is counted from the second"
    );
    assert_eq!(
        returns.again("s-harbour", a_week_on()),
        None,
        "a week on, none of the four began within the hour"
    );
    assert_eq!(
        returns.again("s-harbour", Timestamp::MAX),
        None,
        "at the last time there is, none of the four began within the hour"
    );
    returns.forget("s-harbour", on(90));
    assert_eq!(
        returns.again("s-harbour", on(30)),
        Some(on(60)),
        "with the last taken back the first is one of the three, and half an hour after it \
         began, as a clock set back asks, it is held"
    );
}

// A clock set back far enough leaves the wait more than a day
// long: here ten weeks and half an hour, and held to its end, a
// nanosecond before it and not at it; set back to the first time
// a timestamp holds, it is held to that end too.
// The minute an agent is told names no day, so it comes round
// each day before the wait ends, and an agent asking at it is
// held to the same end. What it is told is made of who asks, the
// session's address and that end alone, so it is told the same
// minute again. This pins that edge as it is.
#[test]
fn a_wait_over_a_day_long_is_told_by_the_same_minute_to_an_agent_asking_a_day_before_it_ends() {
    let returns = held_until_an_hour_on();
    let day = SignedDuration::from_hours(24);
    assert_eq!(
        returns.again("s-harbour", on(30)),
        Some(on(60)),
        "asked half an hour after the earliest began, an agent is held to an hour past it"
    );
    let ends = returns
        .again("s-harbour", on(30) - day * 70)
        .expect("asked with the clock set back ten weeks, an agent is held");
    assert_eq!(ends, on(60), "it is held to the same end");
    let told = refusal(Asks::Own, ("skiff", "HARBOR"), ends);
    assert!(
        told.contains(" waits until 01:00Z: "),
        "it is told the minute with no day: {told}"
    );
    assert_eq!(
        returns.again("s-harbour", ends - day * 70),
        Some(ends),
        "asking at 01:00Z as it first comes round, ten weeks before the wait ends, it is held \
         to the same end"
    );
    assert_eq!(
        returns.again("s-harbour", ends - day),
        Some(ends),
        "and asking at 01:00Z a day before the wait ends, it is held to it still"
    );
    assert_eq!(
        returns.again("s-harbour", Timestamp::MIN),
        Some(ends),
        "asked at the first time there is, it is held to the same end"
    );
    assert_eq!(
        returns.again("s-harbour", ends - SignedDuration::from_nanos(1)),
        Some(ends),
        "a nanosecond before the wait ends it is held still"
    );
    assert_eq!(
        returns.again("s-harbour", ends),
        None,
        "and it is let as the clock comes to the wait's end"
    );
}

// The wait ends an hour past the earliest carry counted, and is
// said as the whole minute at or after that. Where either is past
// the last time a timestamp holds there is no time to say, and
// the count answers as with nothing counted: the carry goes
// ahead. Only carries dated within about an hour of that last
// time, late in the year 9999, come to it, and no clock set back
// is in it. The first two rows have the hour past the earliest,
// and then its whole minute, past that last time; the third has
// both inside it, and holds. This pins that edge as it is.
#[test]
fn a_wait_that_would_end_past_the_last_time_there_is_holds_nothing() {
    let before = |minutes| Timestamp::MAX - SignedDuration::from_mins(minutes);
    let last_whole_minute: Timestamp = "9999-12-30T22:00:00Z".parse().expect("a time");
    for (earliest, said, wanted) in [
        (
            before(59),
            None,
            "the hour past the earliest is past the last time, so nothing is held",
        ),
        (
            before(60),
            None,
            "the whole minute at or after the hour past the earliest is past the last time, \
             so nothing is held",
        ),
        (
            before(61),
            Some(last_whole_minute),
            "both are inside the last time, so an agent is held, and told the last whole minute",
        ),
    ] {
        let returns = Returns::default();
        for began in [earliest, before(20), before(10)] {
            returns.note("s-harbour", began);
        }
        assert_eq!(
            returns.again("s-harbour", before(5)),
            said,
            "with the earliest of three begun at {earliest}, {wanted}"
        );
    }
}
