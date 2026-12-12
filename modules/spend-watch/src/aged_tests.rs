use super::*;
use crate::logs::{Cost, Event, Kind, Tokens, Turn};
use rusqlite::params;

/// A time the tests call now: far enough on that days before it are
/// times too.
pub(super) const NOW: f64 = 400.0 * DAY;

/// A turn of `session` `days` before now, a minute on for each turn
/// held already, costing `cost`, as a log's reading adds one.
pub(super) fn turn(history: &History, session: &str, days: f64, cost: f64) {
    let at = NOW - days * DAY + sum(history, "SELECT COUNT(*) * 60.0 FROM turns");
    history
        .add_event(&Event::Turn(logged(session, at, cost)))
        .expect("a turn is added");
}

/// A turn as a log says one.
pub(super) fn logged(session: &str, at: f64, cost: f64) -> Turn {
    Turn {
        session: session.into(),
        at,
        model: "opus".into(),
        provider: "anthropic".into(),
        kind: Kind::Agent,
        tokens: Tokens::default(),
        cost: Cost {
            total: cost,
            ..Cost::default()
        },
        quest: None,
        budget: None,
        gap: None,
        rebuilt: 0.0,
        rebuilt_cost: 0.0,
        cause: None,
    }
}

pub(super) fn count(history: &History, read: &str) -> i64 {
    history
        .db
        .query_row(read, [], |row| row.get(0))
        .expect("a count")
}

fn sum(history: &History, read: &str) -> f64 {
    history
        .db
        .query_row(read, [], |row| row.get(0))
        .expect("a sum")
}

/// The cut-off kept for `session`, or none where no turn of its went.
pub(super) fn cut_off(history: &History, session: &str) -> Option<f64> {
    history
        .db
        .query_row(
            "SELECT upto FROM aged_sessions WHERE session = ?1",
            [session],
            |row| row.get(0),
        )
        .optional()
        .expect("a cut-off is read")
}

/// How a test lets old turns go: `let_go`, or as an earlier spend-watch.
type Way = fn(&History, f64) -> Result<usize, String>;

/// Lets old turns go and leaves the history as a spend-watch of 12
/// December 2026 left one: a floor for every session, sixty-three days
/// back, and no session's cut-off.
fn let_go_under_one_floor(history: &History, now: f64) -> Result<usize, String> {
    let gone = let_go(history, now)?;
    if gone > 0 {
        history.set_meta(FLOOR, &(now - 63.0 * DAY).to_string())?;
        history
            .db
            .execute("DELETE FROM aged_sessions", [])
            .map_err(sql)?;
    }
    Ok(gone)
}

/// Three turns from seventy days back, one from a day back and one from
/// now.
fn old_and_new() -> History {
    let history = History::memory();
    turn(&history, "old", 70.0, 1.0);
    turn(&history, "old", 70.0, 2.0);
    turn(&history, "older", 71.0, 4.0);
    turn(&history, "new", 1.0, 8.0);
    turn(&history, "new", 0.0, 16.0);
    history
}

#[test]
fn old_turns_go_and_their_hours_keep_what_they_cost() {
    let history = old_and_new();
    let moved = count(&history, "SELECT MAX(move) FROM hour_moves");
    let gone = let_go(&history, NOW).expect("old turns are let go");
    assert_eq!(gone, 3, "the three turns past the days kept didn't all go");
    assert_eq!(
        count(&history, "SELECT COUNT(*) FROM turns"),
        2,
        "a turn inside the days kept went, or an old one stayed"
    );
    let hours = sum(&history, "SELECT SUM(cost) FROM turn_hours");
    assert!(
        (hours - 31.0).abs() < 1e-9,
        "the hours hold {hours} and not the 31 every turn cost: old spend got cheaper"
    );
    let waste = sum(&history, "SELECT SUM(cost) FROM waste_hours");
    assert!(
        (waste - 31.0).abs() < 1e-9,
        "the waste hours hold {waste} and not the 31 every turn cost"
    );
    assert_eq!(
        count(&history, "SELECT MAX(move) FROM hour_moves"),
        moved,
        "an hour was said to have moved, though its sums stand"
    );
}

#[test]
fn a_turn_forgotten_after_old_ones_went_still_leaves_its_hour() {
    let history = old_and_new();
    let_go(&history, NOW).expect("old turns are let go");
    history
        .db
        .execute("DELETE FROM turns WHERE cost = 16.0", [])
        .expect("a turn is forgotten");
    let hours = sum(&history, "SELECT SUM(cost) FROM turn_hours");
    assert!(
        (hours - 15.0).abs() < 1e-9,
        "the hours hold {hours}, not 15: a forgotten turn's cost was not taken out again"
    );
    let waste = sum(&history, "SELECT SUM(cost) FROM waste_hours");
    assert!(
        (waste - 15.0).abs() < 1e-9,
        "the waste hours hold {waste}, not 15, after a turn was forgotten"
    );
}

#[test]
fn a_turn_its_session_let_go_is_never_counted_again() {
    let history = old_and_new();
    let_go(&history, NOW).expect("old turns are let go");
    let upto = cut_off(&history, "old").expect("a session whose turns went has a cut-off");
    assert!(
        (upto - (NOW - 70.0 * DAY + 60.0)).abs() < 1e-6,
        "the cut-off of `old` is {upto}, not when its latest turn let go was"
    );
    // A log read again from its start says its old turns once more.
    // The statement that adds one is the one every spend-watch before
    // cut-offs runs, so one of those is refused the same.
    for at in [NOW - 70.0 * DAY, upto] {
        history
            .add_event(&Event::Turn(logged("old", at, 1.0)))
            .expect("an old turn is passed over");
    }
    assert_eq!(
        count(&history, "SELECT COUNT(*) FROM turns"),
        2,
        "a turn from its session's cut-off or before was held again"
    );
    let hours = sum(&history, "SELECT SUM(cost) FROM turn_hours");
    assert!(
        (hours - 31.0).abs() < 1e-9,
        "the hours hold {hours}, not 31: a turn let go was counted twice"
    );
    history
        .add_event(&Event::Turn(logged("old", upto + 1.0, 32.0)))
        .expect("a turn after the cut-off is added");
    assert_eq!(
        count(&history, "SELECT COUNT(*) FROM turns"),
        3,
        "a turn from after its session's cut-off wasn't taken"
    );
}

// A log met late, one brought from another machine say, says turns
// older than any held. No turn of its session ever went, so they are
// counted, and go at the next letting-go, never to be counted again.
#[test]
fn a_session_met_late_has_its_old_turns_counted_once() {
    let history = old_and_new();
    let_go(&history, NOW).expect("old turns are let go");
    let late_says_its_turn = || {
        history
            .add_event(&Event::Turn(logged("late", NOW - 80.0 * DAY, 32.0)))
            .expect("a turn is added or passed over");
    };
    late_says_its_turn();
    assert!(
        history.holds_turns("late", NOW),
        "a turn older than any held was refused, though no turn of its session ever went: \
         it is in neither the turns nor the hours"
    );
    assert_eq!(
        let_go(&history, NOW),
        Ok(1),
        "the late session's old turn stayed"
    );
    late_says_its_turn();
    let hours = hours(&history);
    assert!(
        !history.holds_turns("late", NOW) && (hours - 63.0).abs() < 1e-9,
        "the hours hold {hours}, not the 63 every turn cost: a late session's turn was \
         counted again once let go"
    );
}

// A history an earlier spend-watch let turns go from keeps its one
// floor where it stood: nothing let go since is from before it, and
// raised, it would refuse a late session's turns from after it.
#[test]
fn the_one_floor_of_an_earlier_spend_watch_stays_where_it_stood() {
    let history = old_and_new();
    let_go_under_one_floor(&history, NOW).expect("old turns are let go");
    let floor = history.meta(FLOOR);
    turn(&history, "new", -60.0, 32.0);
    assert_eq!(
        let_go(&history, NOW + 60.0 * DAY),
        Ok(2),
        "the turns from a day back and from then, two months old by now, stayed"
    );
    assert_eq!(
        history.meta(FLOOR),
        floor,
        "the one floor an earlier spend-watch left was raised"
    );
}

#[test]
fn nothing_goes_until_a_day_of_turns_has_aged() {
    let history = History::memory();
    turn(&history, "a", 8.5, 1.0);
    turn(&history, "a", 0.0, 2.0);
    let gone = let_go(&history, NOW).expect("the history is read");
    assert_eq!(gone, 0, "a turn went before a day's worth had aged");
    assert_eq!(
        cut_off(&history, "a"),
        None,
        "a cut-off was laid though nothing went"
    );
    turn(&history, "a", -1.0, 4.0);
    let gone = let_go(&history, NOW + DAY).expect("old turns are let go");
    assert_eq!(gone, 1, "a turn a day past the days kept stayed");
}

#[test]
fn a_pass_lets_go_of_its_most_and_the_cut_off_rises_only_that_far() {
    let history = History::memory();
    for _ in 0..5 {
        turn(&history, "old", 80.0, 1.0);
    }
    turn(&history, "new", 0.0, 0.0);
    let gone = let_go_at_most(&history, NOW, 2).expect("old turns are let go");
    assert_eq!(gone, 2, "a pass let go of more or fewer than its most");
    let upto = cut_off(&history, "old").expect("a session whose turns went has a cut-off");
    let below: i64 = history
        .db
        .query_row(
            "SELECT COUNT(*) FROM turns WHERE session = 'old' AND at <= ?1",
            params![upto],
            |row| row.get(0),
        )
        .expect("a count");
    assert_eq!(
        below, 0,
        "a turn from its session's cut-off or before is still held"
    );
    assert!(
        upto < NOW - 80.0 * DAY + 120.0,
        "the cut-off rose to the turns still to go, to {upto}: one read again would be lost"
    );
    let gone = let_go_at_most(&history, NOW, 2).expect("old turns are let go");
    assert_eq!(
        gone, 2,
        "the next pass didn't go on from where the last ended"
    );
    let gone = let_go_at_most(&history, NOW, 2).expect("old turns are let go");
    assert_eq!(gone, 1, "the last old turn stayed");
    let hours = sum(&history, "SELECT SUM(cost) FROM turn_hours");
    assert!(
        (hours - 5.0).abs() < 1e-9,
        "the hours hold {hours}, not the 5 the turns cost"
    );
}

#[test]
fn a_session_s_cut_off_never_falls() {
    let history = old_and_new();
    let_go(&history, NOW).expect("old turns are let go");
    let upto = cut_off(&history, "old").expect("a session whose turns went has a cut-off");
    // Turns of its from before the cut-off, as could only be added where
    // what refuses them is gone, as after a shape that made turns again.
    history
        .db
        .execute_batch("DROP TRIGGER turns_aged")
        .expect("what refuses a turn from before a cut-off is dropped");
    for minute in 0..3 {
        history
            .db
            .execute(
                "INSERT INTO turns (session, at, hour, model, provider, kind, quest, input,
                 output, cache_read, cache_write, cache_write_long, cost, cost_cache_write,
                 cost_output, gap, rebuilt, rebuilt_cost, cause) VALUES
                 ('old', ?1, ?2, 'opus', 'anthropic', 'agent', NULL,
                 0, 0, 0, 0, 0, 1, 0, 0, NULL, 0, 0, NULL)",
                params![
                    NOW - 80.0 * DAY + f64::from(minute) * 60.0,
                    crate::time::hour_of(NOW - 80.0 * DAY)
                ],
            )
            .expect("a turn from before the cut-off is added");
    }
    let gone = let_go_at_most(&history, NOW, 1).expect("old turns are let go");
    assert_eq!(gone, 1, "a pass let go of more or fewer than its most");
    assert_eq!(
        cut_off(&history, "old"),
        Some(upto),
        "the cut-off fell to the turn just let go, so a turn let go before could be \
         counted again"
    );
}

#[test]
fn turns_at_one_instant_all_go_rather_than_none() {
    let history = History::memory();
    for session in ["a", "b", "c"] {
        history
            .add_event(&Event::Turn(logged(session, NOW - 80.0 * DAY, 1.0)))
            .expect("a turn is added");
    }
    turn(&history, "new", 0.0, 0.0);
    let gone = let_go_at_most(&history, NOW, 2).expect("old turns are let go");
    assert_eq!(
        gone, 3,
        "turns logged at one instant, more than a pass's most, never went"
    );
}

#[test]
fn each_minute_s_spend_is_kept_as_its_turns_go() {
    let history = old_and_new();
    let before = minutes(&history).expect("the minutes are read");
    assert_eq!(before.len(), 5, "each turn here is in a minute of its own");
    let_go(&history, NOW).expect("old turns are let go");
    let after = minutes(&history).expect("the minutes are read");
    assert_eq!(
        before, after,
        "a minute's spend changed as its turns were let go"
    );
}

// Two turns of one minute can go in two passes: the second adds to
// the minute the first kept, and doesn't take its place.
#[test]
fn a_minute_whose_turns_go_in_two_passes_keeps_both() {
    let history = History::memory();
    let then = NOW - 80.0 * DAY;
    for (seconds, cost) in [(0.0, 1.0), (10.0, 2.0)] {
        history
            .add_event(&Event::Turn(logged("old", then + seconds, cost)))
            .expect("a turn is added");
    }
    history
        .add_event(&Event::Turn(logged("new", NOW, 4.0)))
        .expect("a turn is added");
    for pass in 1..=2 {
        let gone = let_go_at_most(&history, NOW, 1).expect("old turns are let go");
        assert_eq!(gone, 1, "pass {pass} let go of more or fewer than one turn");
    }
    let minutes = minutes(&history).expect("the minutes are read");
    assert_eq!(
        minutes.len(),
        2,
        "the two old turns share a minute: {minutes:?}"
    );
    assert!(
        (minutes[0].1 - 3.0).abs() < 1e-9,
        "the minute holds {}, not the 3 its two turns cost",
        minutes[0].1
    );
}

// A clock read years ahead, as a machine starts before its time is
// set, must not take every turn for old: every one held would go, and
// what reads a turn itself would find none of the weeks it reads.
#[test]
fn a_clock_read_ahead_lets_nothing_go() {
    let history = History::memory();
    turn(&history, "a", 5.0, 1.0);
    turn(&history, "a", 0.0, 2.0);
    let gone = let_go(&history, NOW + 3650.0 * DAY).expect("the history is read");
    assert_eq!(
        gone, 0,
        "turns inside the days kept went by a clock read ahead"
    );
    assert_eq!(
        cut_off(&history, "a"),
        None,
        "a cut-off was laid by a clock read ahead"
    );
}

/// When the session `gone` said its one old turn, costing 32.
const THEN: f64 = NOW - 69.0 * DAY;

/// The session `gone` says its old turn, as its log read does.
fn gone_says_its_turn(history: &History) {
    history
        .add_event(&Event::Turn(logged("gone", THEN, 32.0)))
        .expect("a turn is added or passed over");
}

/// Forgets the only log of the session `gone`, as one replaced is.
fn gone_is_forgotten(history: &History) {
    history
        .set_file("gone.jsonl", "identity", 10, "{}", Some("gone"))
        .expect("a log is kept");
    history
        .forget_file("gone.jsonl")
        .expect("the log is forgotten");
}

fn hours(history: &History) -> f64 {
    sum(history, "SELECT SUM(cost) FROM turn_hours")
}

// A log forgotten has its turns out of the hours until it is read
// again, and the floor rises meanwhile, the log away for a pass or a
// week: its turns still come back in, and go once it is read to its
// end, never to be counted again.
fn forgotten_and_read_again(let_go: Way) {
    let history = old_and_new();
    gone_says_its_turn(&history);
    gone_is_forgotten(&history);
    assert_eq!(
        let_go(&history, NOW),
        Ok(3),
        "a session's forgetting kept the other sessions' old turns from going"
    );
    gone_says_its_turn(&history);
    assert!(
        history.holds_turns("gone", NOW),
        "a forgotten session's turn from before the floor was refused as its log was \
         read again: it is in neither the turns nor the hours"
    );
    assert_eq!(
        let_go(&history, NOW),
        Ok(0),
        "a turn of a session still owed its turns was let go"
    );
    returned(&history, "gone", "gone.jsonl").expect("its log is said read to its end");
    assert_eq!(
        let_go(&history, NOW),
        Ok(1),
        "the session's old turn stayed once its log was read to its end"
    );
    gone_says_its_turn(&history);
    assert!(
        !history.holds_turns("gone", NOW),
        "a turn let go was held again once its session was owed nothing"
    );
    let hours = hours(&history);
    assert!(
        (hours - 63.0).abs() < 1e-9,
        "the hours hold {hours}, not the 63 every turn cost"
    );
}

#[test]
fn a_forgotten_session_s_turns_come_back_and_go_once_its_log_is_read() {
    forgotten_and_read_again(let_go);
}

#[test]
fn a_forgotten_session_s_turns_come_back_under_a_floor_that_rose() {
    forgotten_and_read_again(let_go_under_one_floor);
}

// A log replaced twice, old turns let go between: the session's turns
// are held back from that letting-go, or under one floor the second
// forgetting would find none to take from the hours and the second
// reading add them.
fn forgotten_twice(let_go: Way) {
    let history = old_and_new();
    gone_says_its_turn(&history);
    gone_is_forgotten(&history);
    gone_says_its_turn(&history);
    assert_eq!(
        let_go(&history, NOW),
        Ok(3),
        "a turn of a session owed its turns went with the old ones, or an old one stayed"
    );
    gone_is_forgotten(&history);
    gone_says_its_turn(&history);
    let hours = hours(&history);
    assert!(
        (hours - 63.0).abs() < 1e-9,
        "the hours hold {hours}, not the 63 every turn cost: a session forgotten twice \
         was counted twice"
    );
    let minutes: f64 = minutes(&history)
        .expect("the minutes are read")
        .iter()
        .map(|(_, cost): &(i64, f64)| cost)
        .sum();
    assert!(
        (minutes - 63.0).abs() < 1e-9,
        "the minutes hold {minutes}, not 63: one was kept for a turn that didn't go"
    );
}

#[test]
fn a_session_forgotten_twice_is_counted_once() {
    forgotten_twice(let_go);
}

#[test]
fn a_session_forgotten_twice_under_one_floor_is_counted_once() {
    forgotten_twice(let_go_under_one_floor);
}

// What a session is owed is not everything: a turn of its that went
// before the forgetting stays gone, by its cut-off or by the floor as
// it stood, or its hour would hold it twice.
fn forgotten_after_its_turn_went(let_go: Way) {
    let history = old_and_new();
    gone_says_its_turn(&history);
    assert_eq!(
        let_go(&history, NOW),
        Ok(4),
        "the four turns past the days kept didn't all go"
    );
    gone_is_forgotten(&history);
    gone_says_its_turn(&history);
    let hours = hours(&history);
    assert!(
        !history.holds_turns("gone", NOW) && (hours - 63.0).abs() < 1e-9,
        "the hours hold {hours}, not 63: a turn let go before its session was forgotten \
         was counted again as its log was read"
    );
}

#[test]
fn a_forgotten_session_is_owed_nothing_its_cut_off_holds() {
    forgotten_after_its_turn_went(let_go);
}

#[test]
fn a_forgotten_session_is_owed_nothing_from_before_the_floor_it_was_forgotten_at() {
    forgotten_after_its_turn_went(let_go_under_one_floor);
}

// Forgotten a second time with the floor risen and its turns not yet
// said again, a session keeps what it was first owed down to.
fn forgotten_again_before_it_is_read(let_go: Way) {
    let history = old_and_new();
    gone_says_its_turn(&history);
    gone_is_forgotten(&history);
    let_go(&history, NOW).expect("old turns are let go");
    gone_is_forgotten(&history);
    gone_says_its_turn(&history);
    let hours = hours(&history);
    assert!(
        (hours - 63.0).abs() < 1e-9,
        "the hours hold {hours}, not the 63 every turn cost: forgotten again, a session \
         was owed its turns only down to the floor as it then stood"
    );
}

#[test]
fn a_session_forgotten_again_unread_is_counted_once() {
    forgotten_again_before_it_is_read(let_go);
}

#[test]
fn a_session_forgotten_again_keeps_what_it_was_first_owed() {
    forgotten_again_before_it_is_read(let_go_under_one_floor);
}

// A session read to its end holds turns from before the floor until
// the next letting-go. Forgotten in between, it is owed those too.
fn forgotten_before_its_old_turns_went(let_go: Way) {
    let history = old_and_new();
    gone_says_its_turn(&history);
    gone_is_forgotten(&history);
    let_go(&history, NOW).expect("old turns are let go");
    gone_says_its_turn(&history);
    returned(&history, "gone", "gone.jsonl").expect("its log is said read to its end");
    gone_is_forgotten(&history);
    gone_says_its_turn(&history);
    let hours = hours(&history);
    assert!(
        (hours - 63.0).abs() < 1e-9,
        "the hours hold {hours}, not the 63 every turn cost: a turn held from before \
         the floor was forgotten and refused as its log was read again"
    );
}

#[test]
fn a_session_forgotten_before_its_old_turns_went_is_counted_once() {
    forgotten_before_its_old_turns_went(let_go);
}

#[test]
fn a_session_forgotten_before_its_old_turns_went_is_owed_them_too() {
    forgotten_before_its_old_turns_went(let_go_under_one_floor);
}

// A history that lost what refuses a turn its session let go, as a
// shape that makes `turns` again loses it, has it made at the next
// letting-go, though nothing goes then.
#[test]
fn what_refuses_a_turn_its_session_let_go_is_made_where_it_is_missing() {
    let history = old_and_new();
    let_go(&history, NOW).expect("old turns are let go");
    history
        .db
        .execute_batch("DROP TRIGGER turns_aged")
        .expect("what refuses a turn its session let go is dropped");
    assert_eq!(let_go(&history, NOW), Ok(0), "nothing more had aged");
    let made = made_by(&history, "turns_aged").expect("the schema is read");
    assert!(
        made.as_deref().is_some_and(|text| text.ends_with(CUT)),
        "a letting-go left what refuses a turn its session let go as {made:?}"
    );
    history
        .add_event(&Event::Turn(logged("old", NOW - 70.0 * DAY, 1.0)))
        .expect("an old turn is passed over");
    assert_eq!(
        count(&history, "SELECT COUNT(*) FROM turns"),
        2,
        "a turn its session let go was held again"
    );
}

// The same of what refuses a turn from before the one floor an earlier
// spend-watch left, and where the history holds the text a still
// earlier one made.
#[test]
fn what_refuses_an_old_turn_is_made_where_it_is_missing_or_reads_otherwise() {
    let earlier = "CREATE TRIGGER turns_floor BEFORE INSERT ON turns \
                   WHEN NEW.at < (SELECT CAST(value AS REAL) FROM meta \
                   WHERE key = 'turns_floor') BEGIN SELECT RAISE(IGNORE); END";
    for held in ["", earlier] {
        let history = old_and_new();
        let_go_under_one_floor(&history, NOW).expect("old turns are let go");
        history
            .db
            .execute_batch(&format!("DROP TRIGGER turns_floor; {held}"))
            .expect("what refuses an old turn is dropped, or made as it was before");
        assert_eq!(let_go(&history, NOW), Ok(0), "nothing more had aged");
        let made = made_by(&history, "turns_floor").expect("the schema is read");
        assert!(
            made.as_deref().is_some_and(|text| text.ends_with(GUARD)),
            "after {held:?}, a letting-go left what refuses an old turn as {made:?}"
        );
        turn(&history, "old", 70.0, 1.0);
        assert_eq!(
            count(&history, "SELECT COUNT(*) FROM turns"),
            2,
            "after {held:?}, a turn from before the floor was held again"
        );
    }
}

// Asked for in one statement, the oldest and the newest turn walk
// every turn's time; each asked alone reads one end of the index: the
// newest by a search, the oldest by a walk in order its limit ends.
#[test]
fn the_oldest_and_the_newest_turn_are_each_read_from_one_end() {
    let history = old_and_new();
    for (read, by) in [
        (
            OLDEST.replace("{owed}", OWED_SESSIONS),
            "SCAN turns USING INDEX turns_at",
        ),
        (NEWEST.into(), "SEARCH turns USING COVERING INDEX turns_at"),
    ] {
        let plan: Vec<String> = history
            .db
            .prepare(&format!("EXPLAIN QUERY PLAN {read}"))
            .expect("the plan is asked for")
            .query_map([], |row| row.get(3))
            .expect("the plan is read")
            .collect::<Result<_, _>>()
            .expect("the plan's steps");
        assert!(
            plan.first().is_some_and(|step| step == by)
                && !plan.iter().any(|step| step.contains("B-TREE")),
            "{read} doesn't read one end of the index of turns by time: {plan:?}"
        );
    }
}

// Why none could go is kept in the history, so a watch that starts
// again doesn't say it again.
#[test]
fn a_reason_that_stands_is_told_once_and_what_went_is_told() {
    let history = old_and_new();
    let takes = made_by(&history, "hour_moves_take")
        .expect("the schema is read")
        .expect("the history has the trigger");
    history
        .db
        .execute_batch("DROP TRIGGER hour_moves_take")
        .expect("a trigger is dropped");
    let first = told(&history, NOW).expect("why none went is told");
    assert!(
        first.contains("hour_moves_take"),
        "the line doesn't name the trigger that's missing: {first}"
    );
    assert_eq!(
        told(&history, NOW),
        None,
        "a reason that stands was told again"
    );
    history
        .db
        .execute_batch(&takes)
        .expect("the trigger is made again");
    assert_eq!(
        told(&history, NOW).as_deref(),
        Some("let go of 3 turns older than 8 days; their hours keep what they cost"),
        "what went wasn't told"
    );
}

#[test]
fn the_journal_says_what_went_and_a_reason_once_while_it_stands() {
    let mut last = None;
    assert_eq!(
        said(Ok(0), &mut last),
        None,
        "a pass that let nothing go said something"
    );
    assert_eq!(
        said(Ok(3), &mut last).as_deref(),
        Some("let go of 3 turns older than 8 days; their hours keep what they cost"),
        "what went wasn't said, with the days kept"
    );
    let first = said(Err("no trigger".into()), &mut last);
    assert_eq!(
        first.as_deref(),
        Some("old turns weren't let go: no trigger"),
        "why none went wasn't said"
    );
    assert_eq!(
        said(Err("no trigger".into()), &mut last),
        None,
        "a reason that stands was said again"
    );
    assert!(
        said(Err("a full disk".into()), &mut last).is_some(),
        "another reason wasn't said"
    );
    said(Ok(0), &mut last);
    assert!(
        said(Err("a full disk".into()), &mut last).is_some(),
        "a reason that came back after a pass that worked wasn't said"
    );
}

#[test]
fn a_history_without_one_of_the_triggers_lets_nothing_go() {
    let history = old_and_new();
    history
        .db
        .execute_batch("DROP TRIGGER hour_moves_take")
        .expect("a trigger is dropped");
    let refused = let_go(&history, NOW).expect_err("a history short a trigger is refused");
    assert!(
        refused.contains("hour_moves_take"),
        "the refusal doesn't name the trigger that's missing: {refused}"
    );
    assert_eq!(
        count(&history, "SELECT COUNT(*) FROM turns"),
        5,
        "a turn went from a history that was refused"
    );
    for name in ["turn_hours_take", "waste_hours_take"] {
        assert!(
            made_by(&history, name)
                .expect("the schema is read")
                .is_some(),
            "{name} was left off after a refusal"
        );
    }
    assert_eq!(
        count(&history, "SELECT COUNT(*) FROM aged_sessions"),
        0,
        "a cut-off was laid though nothing went"
    );
}
