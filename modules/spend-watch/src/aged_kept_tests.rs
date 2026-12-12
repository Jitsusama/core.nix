//! The tests of what a keep of days, not weeks, rests on beside the
//! letting-go itself: the index that goes with it, and the instant a
//! reader of turns may trust them from.

use super::tests::{NOW, count, cut_off, turn};
use super::*;

/// How many indexes of turns by their session alone the history holds.
fn by_session(history: &History) -> i64 {
    count(
        history,
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = 'turns_session'",
    )
}

// A history from before 12 December 2026 holds an index of turns by
// their session alone, a ninth of its size then. Nothing reads by it
// that the index keeping each turn once doesn't serve.
#[test]
fn the_index_of_turns_by_session_alone_goes_as_old_turns_are_looked_for() {
    let history = History::memory();
    assert_eq!(
        by_session(&history),
        0,
        "a history was built with an index of turns by session alone"
    );
    history
        .db
        .execute_batch("CREATE INDEX turns_session ON turns (session)")
        .expect("the index an earlier history holds");
    turn(&history, "a", 0.0, 1.0);
    assert_eq!(let_go(&history, NOW), Ok(0), "a turn from now went");
    assert_eq!(
        by_session(&history),
        0,
        "the index of turns by session alone stayed, though old turns were looked for"
    );
    let plan: String = history
        .db
        .query_row(
            "EXPLAIN QUERY PLAN SELECT MIN(at) FROM turns WHERE session = 'a'",
            [],
            |row| row.get(3),
        )
        .expect("the plan is read");
    assert!(
        plan.contains("INDEX turns_once"),
        "a session's turns are read with no index once that one went: {plan}"
    );
}

// What reads a turn itself asks from when the turns are all still here.
// The days kept are counted back from the newest turn held, or from a
// clock reading earlier, so a day inside them is always held.
#[test]
fn turns_are_trusted_from_a_day_inside_the_days_kept() {
    let history = History::memory();
    assert_eq!(
        held_from(&history),
        Ok(f64::INFINITY),
        "a history holding no turn said its turns are whole from some instant"
    );
    turn(&history, "a", 9.0, 1.0);
    turn(&history, "a", 7.5, 2.0);
    turn(&history, "a", 0.0, 4.0);
    let held = held_from(&history).expect("the newest turn is read");
    let_go(&history, NOW + 3650.0 * DAY).expect("old turns are let go");
    let gone = cut_off(&history, "a").expect("the turn from nine days back went");
    assert!(
        gone < held,
        "turns are said whole from {held}, and one from {gone} was let go"
    );
    // The newest is two minutes past now, a minute for each turn before it.
    let week = NOW + 120.0 - 7.0 * DAY;
    assert!(
        held <= week,
        "turns are said whole from {held}, which is less than the week back to {week}"
    );
}
