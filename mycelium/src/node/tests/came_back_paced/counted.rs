//! What the count keeps of one session's carries, asked by itself.
//!
//! These ask [`Returns`] with no node around it: what taking a note
//! back leaves of the others, and how a carry dated ahead of the
//! clock is counted, at edges a whole carry through a node reaches
//! slowly or not at all.

use jiff::Timestamp;

use super::asked::ago;
use crate::node::carried::paced::Returns;

/// The count with a carry of HARBOR's session noted as begun each
/// of `minutes` before `now`, in that order; a minute below nought
/// is one dated that far ahead of `now`.
fn noted(now: Timestamp, minutes: &[i64]) -> Returns {
    let returns = Returns::default();
    for before in minutes {
        returns.note("s-harbour", ago(now, *before));
    }
    returns
}

// The node takes a note back wherever a session isn't brought back,
// a person's carry among them, which is noted by nothing. A note
// that isn't there takes none of the others with it, nor does one
// of another session.
#[test]
fn a_note_never_laid_is_taken_back_from_nothing() {
    let now = Timestamp::now();
    let returns = noted(now, &[30, 20, 10]);
    returns.forget("s-harbour", ago(now, 5));
    returns.forget("s-jetty", ago(now, 30));
    assert_eq!(
        returns.again("s-harbour", now),
        noted(now, &[30, 20, 10]).again("s-harbour", now),
        "the three that were noted are counted as they were"
    );
    assert!(
        returns.again("s-harbour", now).is_some(),
        "and they are the session's most"
    );
}

// A start a later look makes of an earlier carry is noted after
// newer ones, so the note to take back needn't be the last laid.
#[test]
fn a_note_that_is_not_the_last_is_taken_back_alone() {
    let now = Timestamp::now();
    let returns = noted(now, &[40, 30, 20, 10]);
    returns.forget("s-harbour", ago(now, 30));
    assert_eq!(
        returns.again("s-harbour", now),
        noted(now, &[40, 20, 10]).again("s-harbour", now),
        "the three left are counted, the wait from the earliest of them"
    );
    assert!(
        returns.again("s-harbour", now).is_some(),
        "and they are the session's most"
    );
}

// Two notes of one time lose one as that time is taken back, never
// both.
#[test]
fn a_time_noted_twice_loses_one_note_as_it_is_taken_back() {
    let now = Timestamp::now();
    let returns = noted(now, &[30, 20, 20]);
    returns.forget("s-harbour", ago(now, 20));
    assert_eq!(
        returns.again("s-harbour", now),
        None,
        "two are left, fewer than the most"
    );
    returns.note("s-harbour", ago(now, 10));
    assert!(
        returns.again("s-harbour", now).is_some(),
        "and a third beside those two is the session's most"
    );
}

// The count keeps one time more than it counts, so one note taken
// back leaves the three before it counted. It keeps no more: the
// fifth back was let go as the fourth after it was noted, so a
// second taken back with none noted between leaves two. This pins
// that edge as it is.
#[test]
fn two_notes_taken_back_with_none_between_leave_one_fewer_counted() {
    let now = Timestamp::now();
    let returns = noted(now, &[50, 40, 30, 20, 10]);
    returns.forget("s-harbour", ago(now, 10));
    assert!(
        returns.again("s-harbour", now).is_some(),
        "one taken back leaves the three before it counted"
    );
    returns.forget("s-harbour", ago(now, 20));
    assert_eq!(
        returns.again("s-harbour", now),
        None,
        "a second leaves two, the fifth back having been let go"
    );
}

// A carry dated half an hour ahead of the clock, as a clock set
// back leaves one, is kept as begun last. One begun outside the
// hour and two within it are noted after it and none puts it behind
// the three, so the two and it hold an agent's carry, until an hour
// after the earlier of the two began.
#[test]
fn a_carry_dated_ahead_is_counted_with_two_begun_within_the_hour() {
    let now = Timestamp::now();
    let held = noted(now, &[-30, 70, 20, 10]).again("s-harbour", now);
    assert!(held.is_some(), "the two and the one dated ahead hold it");
    assert_eq!(
        held,
        noted(now, &[20, 15, 10]).again("s-harbour", now),
        "as three within the hour do, the wait counted from the earlier of the two"
    );
    assert_eq!(
        noted(now, &[70, 20, 10]).again("s-harbour", now),
        None,
        "where without it the two within the hour hold nothing"
    );
}

// The carry dated ahead is counted until an hour past its date and
// no longer: a minute short of that it holds an agent's carry with
// two begun since, and at that hour the two hold nothing.
#[test]
fn a_carry_dated_ahead_is_counted_until_an_hour_past_its_date() {
    let now = Timestamp::now();
    let returns = noted(now, &[-30, -80, -85]);
    let an_hour_past_its_date = ago(now, -90);
    assert!(
        returns.again("s-harbour", ago(now, -89)).is_some(),
        "a minute short of an hour past its date it is one of three"
    );
    assert_eq!(
        returns.again("s-harbour", an_hour_past_its_date),
        None,
        "an hour past its date it counts for nothing"
    );
}

// Three carries begun after the one dated ahead put it behind the
// count, as they do any carry: the wait is counted from the
// earliest of those three, where with two after it it is counted
// from the one dated ahead.
#[test]
fn three_begun_after_a_carry_dated_ahead_put_it_behind_the_count() {
    let now = Timestamp::now();
    let from_the_three_after = noted(now, &[-40, -50, -60]).again("s-harbour", now);
    assert_eq!(
        noted(now, &[-30, -40, -50, -60]).again("s-harbour", now),
        from_the_three_after,
        "the wait is counted from the earliest of the three begun after it"
    );
    assert_ne!(
        noted(now, &[-30, -40, -50]).again("s-harbour", now),
        from_the_three_after,
        "where with two begun after it the wait is counted from it"
    );
}

// The count keeps the four begun last of a session and no more, so
// a carry dated ahead is let go as a fourth begun after it is
// noted, and stays gone as two of those are taken back: the two
// left hold nothing, though its own note was never taken back.
// With three begun after it, one of them taken back has it counted
// again. This pins that edge as it is.
#[test]
fn a_carry_dated_ahead_let_go_by_a_fourth_after_it_stays_gone() {
    let now = Timestamp::now();
    let returns = noted(now, &[-30, -40, -50, -60, -70]);
    returns.forget("s-harbour", ago(now, -70));
    returns.forget("s-harbour", ago(now, -60));
    assert_eq!(
        returns.again("s-harbour", now),
        None,
        "the two left hold nothing, the one dated ahead having been let go"
    );
    let kept = noted(now, &[-30, -40, -50, -60]);
    kept.forget("s-harbour", ago(now, -60));
    assert!(
        kept.again("s-harbour", now).is_some(),
        "where it was kept, one taken back of three after it has it counted again"
    );
}
