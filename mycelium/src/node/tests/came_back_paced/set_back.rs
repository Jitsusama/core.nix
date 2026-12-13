//! What the count answers once the node's clock is set back, at
//! times written here.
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

// Asked a week after the earliest of its carries began, the count
// holds nothing; asked after that at an earlier time, as a clock
// set back has it asked, it holds the carry again until the hour
// past the earliest by the clock as it then reads. A count that
// let a note go once it was out of the hour, at once or some
// hours on, would hold nothing the second time.
#[test]
fn a_clock_set_back_puts_carries_gone_out_of_the_hour_into_the_count_again() {
    let returns = held_until_an_hour_on();
    assert_eq!(
        returns.again("s-harbour", on(7 * 24 * 60)),
        None,
        "with the three begun about a week ago, an agent is let"
    );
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
// the earliest stands behind the three counted, and is kept as it
// goes out of the hour. Once one of the three is taken back it is
// one of the three again, and a clock set back to within the hour
// of it has it counted. A count that let it go as it went out of
// the hour would hold nothing the last time.
#[test]
fn a_clock_set_back_counts_a_carry_kept_behind_the_three_once_one_of_them_is_taken_back() {
    let returns = Returns::default();
    for began in [on(0), on(10), on(20), on(30)] {
        returns.note("s-harbour", began);
    }
    assert_eq!(
        returns.again("s-harbour", on(65)),
        Some(on(70)),
        "the last three began within the hour, so the wait is counted from the second"
    );
    returns.forget("s-harbour", on(30));
    assert_eq!(
        returns.again("s-harbour", on(65)),
        None,
        "with the last taken back the first is one of the three, and it began over an hour ago"
    );
    assert_eq!(
        returns.again("s-harbour", on(40)),
        Some(on(60)),
        "asked forty minutes after the first began, as a clock set back asks, it is held"
    );
}

// A clock set back far enough leaves the wait more than a day
// long. The minute an agent is told names no day, so it comes
// round a day before the wait ends, and an agent asking at it is
// held and told the same words again. This pins that edge as it
// is.
#[test]
fn a_wait_over_a_day_long_is_told_by_the_same_minute_to_an_agent_asking_a_day_before_it_ends() {
    let returns = held_until_an_hour_on();
    let day = SignedDuration::from_hours(24);
    let ends = returns
        .again("s-harbour", on(60) - day - SignedDuration::from_hours(1))
        .expect("asked twenty-five hours before the wait ends, an agent is held");
    assert_eq!(ends, on(60), "it is held to the wait's end");
    let told = refusal(Asks::Own, "HARBOR", ends);
    assert!(
        told.contains(" waits until 01:00Z: "),
        "it is told the minute with no day: {told}"
    );
    let at_the_minute = returns.again("s-harbour", ends - day);
    assert_eq!(
        at_the_minute.map(|ends| refusal(Asks::Own, "HARBOR", ends)),
        Some(told),
        "asking at 01:00Z, a day before the wait ends, it is held and told the same words"
    );
}

// The wait ends at the whole minute at or after the hour past the
// earliest carry counted. Where either is past the last time a
// timestamp holds there is no time to say, and the count answers
// as with nothing counted: the carry goes ahead. Only carries
// dated within about an hour of that last time, late in the year
// 9999, come to it. The first two rows have the hour past the
// earliest, and then its whole minute, past that last time; the
// third has both inside it, and holds. This pins that edge as it
// is.
#[test]
fn a_wait_that_would_end_past_the_last_time_there_is_holds_nothing() {
    let before = |minutes| Timestamp::MAX - SignedDuration::from_mins(minutes);
    let last_whole_minute: Timestamp = "9999-12-30T22:00:00Z".parse().expect("a time");
    for (earliest, said) in [
        (before(59), None),
        (before(60), None),
        (before(61), Some(last_whole_minute)),
    ] {
        let returns = Returns::default();
        for began in [earliest, before(20), before(10)] {
            returns.note("s-harbour", began);
        }
        assert_eq!(
            returns.again("s-harbour", before(5)),
            said,
            "with the earliest of three begun at {earliest}, within the hour"
        );
    }
}
