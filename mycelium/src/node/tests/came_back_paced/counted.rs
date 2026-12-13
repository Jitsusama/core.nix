//! What the count keeps of one session's carries, asked by itself.
//!
//! These ask [`Returns`] with no node around it: what taking a note
//! back leaves of the others, and how a carry dated ahead of the
//! clock is counted, at edges a whole carry through a node reaches
//! slowly or not at all.

use jiff::Timestamp;

use super::asked::ago;
use crate::node::carried::paced::Returns;

/// The count with a carry of the session `s-harbour` noted as begun
/// each of `minutes` before `now`, in that order; a minute below
/// nought is one dated that far ahead of `now`.
fn noted(now: Timestamp, minutes: &[i64]) -> Returns {
    let returns = Returns::default();
    for before in minutes {
        returns.note("s-harbour", ago(now, *before));
    }
    returns
}

// The node takes a note back where its own start of a session was
// refused, whoever asked the carry, and a person's carry is noted
// by nothing. A note that isn't there takes none of the others with
// it, wherever its time falls among theirs, nor does one of another
// session.
#[test]
fn a_note_never_laid_is_taken_back_from_nothing() {
    let now = Timestamp::now();
    let returns = noted(now, &[30, 20, 10]);
    for never_laid in [35, 25, 15, 5] {
        returns.forget("s-harbour", ago(now, never_laid));
    }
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

// A later look may note an earlier carry after newer ones, and take
// that note back where its start is refused, so the note to take
// back needn't be of the carry begun last. One noted after tells
// which went: the wait is then counted from the one left beside it.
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
    returns.note("s-harbour", ago(now, 5));
    assert_eq!(
        returns.again("s-harbour", now),
        noted(now, &[20, 10, 5]).again("s-harbour", now),
        "with one noted after, the wait is from the one begun twenty minutes ago, which stayed"
    );
}

// The one begun first of four kept is behind the count, and its
// note is taken back as any other is: the three after it stay
// counted, and one of those taken back then leaves two.
#[test]
fn the_one_begun_first_of_four_kept_is_taken_back_as_any_other() {
    let now = Timestamp::now();
    let returns = noted(now, &[40, 30, 20, 10]);
    returns.forget("s-harbour", ago(now, 40));
    assert_eq!(
        returns.again("s-harbour", now),
        noted(now, &[30, 20, 10]).again("s-harbour", now),
        "the three after it are counted as they were"
    );
    assert!(
        returns.again("s-harbour", now).is_some(),
        "and they are the session's most"
    );
    returns.forget("s-harbour", ago(now, 10));
    assert_eq!(
        returns.again("s-harbour", now),
        None,
        "one of them taken back leaves two: the one begun first was gone"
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
    assert_eq!(
        returns.again("s-harbour", now),
        noted(now, &[40, 30, 20]).again("s-harbour", now),
        "the wait from the earliest of the four kept, not from the one let go"
    );
    returns.forget("s-harbour", ago(now, 20));
    assert_eq!(
        returns.again("s-harbour", now),
        None,
        "a second leaves two, the fifth back having been let go"
    );
}

// A fifth noted of a carry begun before the four kept, as a later
// look notes an older carry, is itself the one begun first, and is
// the one let go: the four kept stay. So with the last of them
// taken back the three before it are counted, the wait from the
// earliest of those and not from the fifth, and a second taken back
// leaves two.
#[test]
fn a_fifth_begun_before_the_four_kept_is_itself_let_go() {
    let now = Timestamp::now();
    let returns = noted(now, &[40, 30, 20, 10, 50]);
    returns.forget("s-harbour", ago(now, 10));
    assert!(
        returns.again("s-harbour", now).is_some(),
        "three of the four kept are left, the session's most"
    );
    assert_eq!(
        returns.again("s-harbour", now),
        noted(now, &[40, 30, 20]).again("s-harbour", now),
        "the wait from the earliest of the four kept, not from the fifth"
    );
    returns.forget("s-harbour", ago(now, 20));
    assert_eq!(
        returns.again("s-harbour", now),
        None,
        "a second taken back leaves two: the fifth was let go, not kept behind the four"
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
// from the one dated ahead. The three are dated more than an hour
// ahead and are counted all the same, as one dated ten weeks ahead
// is.
#[test]
fn three_begun_after_a_carry_dated_ahead_put_it_behind_the_count() {
    let now = Timestamp::now();
    let from_the_three_after = noted(now, &[-70, -80, -90]).again("s-harbour", now);
    assert!(
        from_the_three_after.is_some(),
        "three dated more than an hour ahead are the session's most"
    );
    assert_eq!(
        noted(now, &[-30, -70, -80, -90]).again("s-harbour", now),
        from_the_three_after,
        "the wait is counted from the earliest of the three begun after it"
    );
    assert!(
        noted(now, &[-70, -80, -100_800])
            .again("s-harbour", now)
            .is_some(),
        "one dated ten weeks ahead is counted with two of them"
    );
    let from_it = noted(now, &[-30, -30, -30]).again("s-harbour", now);
    assert!(from_it.is_some(), "three of its date are a session's most");
    assert_eq!(
        noted(now, &[-30, -70, -80]).again("s-harbour", now),
        from_it,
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
