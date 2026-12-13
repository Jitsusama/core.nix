//! What the count keeps of one session's carries, asked by itself.
//!
//! These ask [`Returns`] with no node around it: what taking a note
//! back leaves of the others, and how a carry dated ahead of the
//! clock is counted, at edges a whole carry through a node reaches
//! slowly or not at all. The last two try many short runs of notes
//! and take-backs, and hold the count's answer after each to what
//! a small model here says of what is kept: none where fewer than
//! three are, else the wait from the third last of them.

use jiff::{SignedDuration, Timestamp};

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

/// The minute a wait counted from a carry begun at `began` ends:
/// the whole minute at or after an hour on, worked out from its
/// seconds and apart from how the count rounds.
fn lifts_at(began: Timestamp) -> Timestamp {
    let an_hour_on = began + SignedDuration::from_hours(1);
    let whole = an_hour_on.as_second().div_euclid(60) * 60;
    let minute = Timestamp::from_second(whole).expect("a whole minute");
    if minute == an_hour_on {
        minute
    } else {
        minute + SignedDuration::from_mins(1)
    }
}

// The node takes a note back where its own start of a session was
// refused, whoever asked the carry, and a person's carry is noted
// by nothing. A note that isn't there takes none of the others with
// it, wherever its time falls among theirs, a nanosecond to either
// side of one of them too, nor does one of another session.
#[test]
fn a_note_never_laid_is_taken_back_from_nothing() {
    let now = Timestamp::now();
    let returns = noted(now, &[30, 20, 10]);
    for never_laid in [35, 25, 15, 5] {
        returns.forget("s-harbour", ago(now, never_laid));
    }
    for beside in [-1, 1] {
        returns.forget(
            "s-harbour",
            ago(now, 20) + SignedDuration::from_nanos(beside),
        );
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

// A fourth noted of a carry begun before the three kept, as a
// later look notes an older carry, is kept behind them: with the
// last of the three taken back it is counted, and the wait is from
// it.
#[test]
fn a_fourth_begun_before_the_three_kept_is_kept_behind_them() {
    let now = Timestamp::now();
    let returns = noted(now, &[30, 20, 10, 40]);
    returns.forget("s-harbour", ago(now, 10));
    assert!(
        returns.again("s-harbour", now).is_some(),
        "the fourth and two of the three are the session's most"
    );
    assert_eq!(
        returns.again("s-harbour", now),
        noted(now, &[40, 30, 20]).again("s-harbour", now),
        "the wait is from the fourth, the one begun first"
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
    assert_eq!(
        held,
        Some(lifts_at(ago(now, 20))),
        "the two and the one dated ahead hold it, until an hour after the earlier of the two"
    );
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
    assert_eq!(
        returns.again("s-harbour", ago(now, -89)),
        Some(lifts_at(ago(now, -30))),
        "a minute short of an hour past its date it is one of three, the wait counted from it"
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
    assert_eq!(
        from_the_three_after,
        Some(lifts_at(ago(now, -70))),
        "three dated more than an hour ahead are the session's most, the wait from the earliest"
    );
    assert_eq!(
        noted(now, &[-30, -70, -80, -90]).again("s-harbour", now),
        from_the_three_after,
        "the wait is counted from the earliest of the three begun after it"
    );
    assert_eq!(
        noted(now, &[-70, -80, -100_800]).again("s-harbour", now),
        Some(lifts_at(ago(now, -70))),
        "one dated ten weeks ahead is counted with two of them, the wait from the earlier"
    );
    let from_it = noted(now, &[-30, -30, -30]).again("s-harbour", now);
    assert_eq!(
        from_it,
        Some(lifts_at(ago(now, -30))),
        "three of its date are a session's most, the wait an hour past that date"
    );
    assert_eq!(
        noted(now, &[-30, -70, -80]).again("s-harbour", now),
        from_it,
        "where with two begun after it the wait is counted from it"
    );
}

// The count keeps four at most of a session, the one begun first
// let go as a fifth is noted, so a carry dated ahead is let go as
// a fourth begun after it is noted, and stays gone as two of those
// are taken back: the two left hold nothing, though its own note
// was never taken back. With three begun after it, one of them
// taken back has the wait counted from it. This pins that edge as
// it is.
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
    assert_eq!(
        kept.again("s-harbour", now),
        Some(lifts_at(ago(now, -30))),
        "where it was kept, one taken back of three after it has the wait counted from it"
    );
}

/// One thing done to the count: a carry begun so many minutes ago
/// noted, or its note taken back.
#[derive(Clone, Copy, Debug)]
enum Done {
    Noted(i64),
    TakenBack(i64),
}

/// Every run of at most `most` of `steps`, the empty one among
/// them.
fn runs_of(steps: &[Done], most: usize) -> Vec<Vec<Done>> {
    let mut runs = vec![Vec::new()];
    let mut longest = 0;
    for _ in 0..most {
        let from = longest;
        longest = runs.len();
        for at in from..longest {
            for step in steps {
                let mut run = runs[at].clone();
                run.push(*step);
                runs.push(run);
            }
        }
    }
    runs
}

/// What is to be kept of a session after `done`, in minutes ago
/// and the one begun first first: each kept by when it began, the
/// one begun first let go as a fifth is noted, and one note of a
/// time gone as that time is taken back.
fn kept_after(done: &[Done]) -> Vec<i64> {
    let mut kept: Vec<i64> = Vec::new();
    for one in done {
        match *one {
            Done::Noted(began) => {
                let before = kept.iter().take_while(|ago| **ago >= began).count();
                kept.insert(before, began);
                if kept.len() > 4 {
                    kept.remove(0);
                }
            }
            Done::TakenBack(began) => {
                if let Some(at) = kept.iter().position(|ago| *ago == began) {
                    kept.remove(at);
                }
            }
        }
    }
    kept
}

/// Holds that the count answers after `done` as [`kept_after`]
/// has it: none where fewer than three are kept, else the wait
/// from the third last of them ([`lifts_at`]). Each time tried is
/// within the hour before `now`, so each kept is one counted.
fn answers_as_what_is_kept(now: Timestamp, done: &[Done]) {
    let returns = Returns::default();
    for one in done {
        match *one {
            Done::Noted(began) => returns.note("s-harbour", ago(now, began)),
            Done::TakenBack(began) => returns.forget("s-harbour", ago(now, began)),
        }
    }
    let kept = kept_after(done);
    let third_last = kept.iter().rev().nth(2);
    assert_eq!(
        returns.again("s-harbour", now),
        third_last.map(|began| lifts_at(ago(now, *began))),
        "the wait is from the third last of what is to be kept, or none is, after {done:?}"
    );
}

// Notes and take-backs of three times in every order, six at most:
// a time noted twice, taken back before it is noted, and noted
// again after it is taken back are among them.
#[test]
fn runs_of_notes_and_take_backs_of_three_times_answer_as_what_is_kept() {
    let now = Timestamp::now();
    let steps = [
        Done::Noted(30),
        Done::Noted(20),
        Done::Noted(10),
        Done::TakenBack(30),
        Done::TakenBack(20),
        Done::TakenBack(10),
    ];
    for done in runs_of(&steps, 6) {
        answers_as_what_is_kept(now, &done);
    }
}

// Five notes at most of five times in every order, a time noted
// more than once among them, and then two take-backs at most: a
// fifth falls before, among and after the four kept, and what is
// taken back is each of the four and one let go.
#[test]
fn five_notes_then_two_take_backs_answer_as_what_is_kept() {
    let now = Timestamp::now();
    let times = [50, 40, 30, 20, 10];
    let notes = runs_of(&times.map(Done::Noted), 5);
    let take_backs = runs_of(&times.map(Done::TakenBack), 2);
    for laid in &notes {
        for taken_back in &take_backs {
            answers_as_what_is_kept(now, &[laid.as_slice(), taken_back.as_slice()].concat());
        }
    }
}
