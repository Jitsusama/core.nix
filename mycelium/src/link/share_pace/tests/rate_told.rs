//! The line a pace says in the log as the person comes or goes: which
//! way they are taken, and the rate shares go at from then. A move of
//! a session's files that took longer than its bytes at the person's
//! rate would left nothing in the log to say which rate they went at,
//! or when that changed.

use super::*;

/// What a pace says as the person is taken as away where shares are
/// paced then, and as they are taken as back.
const AWAY: &str = "the person is taken as away, so shares over this node's links now go at \
                    most 72000 bytes a minute";
const BACK: &str = "the person is taken as at the machine, so shares over this node's links \
                    now go at most 6000 bytes a minute";

/// The lines said on this test's thread of how the person is taken.
fn taken_as() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.starts_with("the person is taken as "))
        .collect()
}

/// Has `pace` count a send of a byte at each of `seconds` since it
/// began, the person being away at the first of them and the other
/// way at each after.
fn comes_and_goes(pace: &Pace, flag: &AtomicBool, seconds: std::ops::RangeInclusive<u64>) {
    for (turn, second) in seconds.enumerate() {
        flag.store(turn % 2 == 1, Ordering::SeqCst);
        let _: Duration = pace.owed_at(1, at(second));
    }
}

#[test]
fn a_person_going_and_coming_back_is_said_with_the_rate_shares_go_at_from_then() {
    let (pace, flag, _) = told(true, Some(12 * RATE));
    let _: Duration = pace.owed_at(1, at(0));
    assert_eq!(
        taken_as(),
        Vec::<String>::new(),
        "a person there as a pace begins is as it took them, and nothing is said"
    );
    comes_and_goes(&pace, &flag, 1..=2);
    assert_eq!(
        taken_as(),
        [AWAY, BACK],
        "each change is said as the send that found it is counted"
    );
    let _: Duration = pace.owed_at(1, at(3));
    assert_eq!(
        taken_as().len(),
        2,
        "and a send that finds none says nothing"
    );
}

#[test]
fn a_person_gone_where_nothing_paces_shares_then_is_said_with_shares_unpaced() {
    let (pace, flag, _) = told(true, None);
    comes_and_goes(&pace, &flag, 1..=1);
    assert_eq!(
        taken_as(),
        ["the person is taken as away, so shares over this node's links now go unpaced"],
        "the rate is said as the pace's own lines say it"
    );
}

#[test]
fn a_fifth_change_in_fifteen_minutes_goes_unsaid_and_the_next_line_counts_it() {
    let (pace, flag, _) = told(true, Some(12 * RATE));
    comes_and_goes(&pace, &flag, 1..=6);
    assert_eq!(
        taken_as(),
        [AWAY, BACK, AWAY, BACK],
        "four changes are said and the two after them are not"
    );
    // The person is there, as the last line said, so a send after the
    // fifteen minutes has nothing to put right.
    let _: Duration = pace.owed_at(1, at(902));
    assert_eq!(
        taken_as().len(),
        4,
        "a send that finds them as last said says nothing"
    );
    flag.store(false, Ordering::SeqCst);
    let _: Duration = pace.owed_at(1, at(903));
    assert_eq!(
        taken_as().last().map(String::as_str),
        Some(format!("{AWAY}; 2 changes went unsaid since this was last said").as_str()),
        "the next change is said at once, with how many went unsaid before it"
    );
}

#[test]
fn a_change_that_went_unsaid_is_said_by_the_first_send_after_the_fifteen_minutes() {
    let (pace, flag, _) = told(true, Some(12 * RATE));
    comes_and_goes(&pace, &flag, 1..=5);
    let _: Duration = pace.owed_at(1, at(900));
    assert_eq!(
        taken_as(),
        [AWAY, BACK, AWAY, BACK],
        "the fifth change waits while four lines are less than fifteen minutes old"
    );
    let _: Duration = pace.owed_at(1, at(901));
    assert_eq!(
        taken_as().last().map(String::as_str),
        Some(format!("{AWAY}; 1 change went unsaid since this was last said").as_str()),
        "the log's last word is put right by the first send after, which says it comes late"
    );
    let _: Duration = pace.owed_at(1, at(902));
    assert_eq!(taken_as().len(), 5, "and it is said the once");
}
