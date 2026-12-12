//! Letting old turns go, so the history stops growing: on 12 December 2026
//! it was 3 GB, nearly all of it 6.6 million turns, and nothing had ever
//! taken one out. What reads a turn itself reads the last weeks alone: the
//! burn by the minute over `detect::BURN_DAYS`, yesterday's notice, a
//! span's unfinished hour. Everything older is read from the hours the
//! history sums as turns are added (`turn_hours`, `waste_hours`), and
//! those keep what a turn let go cost: where pi's old logs have been
//! cleared away the history is the only record of that spend, and it must
//! not get cheaper with age. The backtest alone replays every minute there ever was, so
//! each minute's spend is kept for it as its turns go (`aged_minutes`).
//!
//! A turn let go must never be counted again. A log read again from its
//! start says every turn it ever held, and the hours would take an old one
//! a second time, so the history keeps a floor, the latest time it let go
//! up to, and takes no turn from before it (`History::add_event`). A log
//! first met with turns older than the floor adds nothing for them.
//!
//! Nothing is vacuumed: the pages a turn leaves are written over by the
//! turns that come, so the file holds its size and doesn't shrink.

use crate::history::{History, sql};
use crate::time::DAY;
use rusqlite::OptionalExtension;

/// How many days of turns are kept as turns: the eight weeks the burn
/// reads by the minute, and a week more, so a burn judged late or a clock
/// set back still finds its weeks whole.
pub const KEPT_DAYS: usize = crate::detect::BURN_DAYS + 7;

/// The most turns one pass lets go, so a history bounded for the first
/// time, with months to let go, lets them go over hundreds of passes and
/// holds none of them for all of it. Where 68,000 turns come in a day,
/// as on 12 December 2026, this is some three and a half hours of them.
/// How long a pass takes to let this many go isn't measured.
pub const MOST: i64 = 10_000;

/// The key the floor is kept under: the time before which no turn is
/// held or taken, in seconds.
pub const FLOOR: &str = "turns_floor";

/// What takes a turn's cost out of the hours as it's forgotten, and says
/// its hour moved: off while old turns go, since their hours keep them.
const TAKES: [&str; 3] = ["turn_hours_take", "waste_hours_take", "hour_moves_take"];

/// Each minute's spend of the turns let go, added to as more go.
const MINUTES: &str = "CREATE TABLE IF NOT EXISTS aged_minutes \
                       (minute INTEGER PRIMARY KEY, cost REAL NOT NULL)";

/// The time before which the history holds and takes no turn, or none
/// where it has let none go.
#[must_use]
pub fn floor(history: &History) -> Option<f64> {
    history.meta(FLOOR)?.parse().ok()
}

/// Lets go of turns older than `KEPT_DAYS` at `now`, at most `MOST` of
/// them, and says how many went. See `let_go_at_most`.
///
/// # Errors
///
/// When the history can't be read or written, or lacks one of the three
/// triggers this turns off: nothing is let go then.
pub fn let_go(history: &History, now: f64) -> Result<usize, String> {
    let_go_at_most(history, now, MOST)
}

/// Lets go of the oldest turns from before `KEPT_DAYS` at `now`, about
/// `most` of them, once a day's worth has aged: the hours keep what they
/// cost, each minute's spend is kept for the backtest, and the floor
/// rises to the time let go up to. Waiting for a day's worth means the
/// triggers are taken off and put back once a day, not every pass: each
/// time, every statement any reader holds is made again.
///
/// # Errors
///
/// As `let_go`.
pub fn let_go_at_most(history: &History, now: f64, most: i64) -> Result<usize, String> {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of days, far below where a float loses a whole number"
    )]
    let aged = now - KEPT_DAYS as f64 * DAY;
    let oldest: Option<f64> = history
        .db
        .query_row("SELECT MIN(at) FROM turns", [], |row| row.get(0))
        .map_err(sql)?;
    let Some(oldest) = oldest.filter(|at| *at < aged - DAY) else {
        return Ok(0);
    };
    // Up to the turn `most` on from the oldest, or all that aged where
    // there are fewer. Turns at the oldest instant itself, more of them
    // than `most`, would otherwise never go.
    let upto: Option<f64> = history
        .db
        .query_row(
            "SELECT at FROM turns WHERE at < ?1 ORDER BY at LIMIT 1 OFFSET ?2",
            rusqlite::params![aged, most],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql)?;
    let upto = upto.filter(|at| *at > oldest).unwrap_or(aged);
    history.within(|| gone_before(history, upto))
}

/// Takes the turns from before `upto` out, inside the transaction it is
/// called in, their hours keeping what they cost and their minutes kept:
/// the three triggers that would take them from the hours are dropped,
/// the turns deleted and the triggers made again by their own text, so a
/// failure anywhere leaves all of it as it was.
fn gone_before(history: &History, upto: f64) -> Result<usize, String> {
    let mut made = Vec::new();
    for name in TAKES {
        let text = made_by(history, name)?.ok_or_else(|| {
            format!(
                "the history has no trigger {name}, which takes a forgotten turn from its \
                 hour, so no old turn is let go"
            )
        })?;
        history
            .db
            .execute_batch(&format!("DROP TRIGGER {name}"))
            .map_err(sql)?;
        made.push(text);
    }
    history.db.execute_batch(MINUTES).map_err(sql)?;
    history
        .db
        .execute(
            "INSERT INTO aged_minutes SELECT CAST(at / 60 AS INTEGER), SUM(cost) FROM turns
             WHERE at < ?1 GROUP BY 1
             ON CONFLICT (minute) DO UPDATE SET cost = cost + excluded.cost",
            [upto],
        )
        .map_err(sql)?;
    let gone = history
        .db
        .execute("DELETE FROM turns WHERE at < ?1", [upto])
        .map_err(sql)?;
    for text in &made {
        history.db.execute_batch(text).map_err(sql)?;
    }
    let floor = floor(history).map_or(upto, |floor| floor.max(upto));
    history.set_meta(FLOOR, &floor.to_string())?;
    Ok(gone)
}

/// What the daemon's journal says of one pass's letting go: nothing where
/// nothing went, how many went, or why none could. A reason is said once
/// while it stands, kept in `last`, since a history that can't let go
/// fails the same way at every pass.
pub fn said(outcome: Result<usize, String>, last: &mut Option<String>) -> Option<String> {
    match outcome {
        Ok(gone) => {
            *last = None;
            (gone > 0).then(|| {
                format!(
                    "let go of {gone} turns older than {KEPT_DAYS} days; their hours keep \
                     what they cost"
                )
            })
        }
        Err(why) if last.as_ref() == Some(&why) => None,
        Err(why) => {
            let line = format!("old turns weren't let go: {why}");
            *last = Some(why);
            Some(line)
        }
    }
}

/// Each minute anything was spent in by pi's logs, with what was spent,
/// in order: the turns held, and the turns let go by their kept minutes.
///
/// # Errors
///
/// When the history can't be read.
pub fn minutes(history: &History) -> Result<Vec<(i64, f64)>, String> {
    let aged: bool = history
        .db
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'aged_minutes')",
            [],
            |row| row.get(0),
        )
        .map_err(sql)?;
    let held = "SELECT CAST(at / 60 AS INTEGER) AS minute, cost FROM turns";
    let read = if aged {
        format!(
            "SELECT minute, SUM(cost) FROM ({held} UNION ALL SELECT minute, cost \
             FROM aged_minutes) GROUP BY 1 ORDER BY 1"
        )
    } else {
        format!("SELECT minute, SUM(cost) FROM ({held}) GROUP BY 1 ORDER BY 1")
    };
    let mut statement = history.db.prepare(&read).map_err(sql)?;
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(sql)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sql)
}

/// The text a trigger was made by, or none where the history has none of
/// that name.
fn made_by(history: &History, name: &str) -> Result<Option<String>, String> {
    history
        .db
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'trigger' AND name = ?1",
            [name],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logs::{Cost, Event, Kind, Tokens, Turn};
    use rusqlite::params;

    /// A time the tests call now: far enough on that days before it are
    /// times too.
    const NOW: f64 = 400.0 * DAY;

    /// A turn of `session` `days` before now, a minute on for each turn
    /// held already, costing `cost`, as a log's reading adds one.
    fn turn(history: &History, session: &str, days: f64, cost: f64) {
        let held: i64 = count(history, "SELECT COUNT(*) FROM turns");
        #[expect(
            clippy::cast_precision_loss,
            reason = "a handful of turns, far below where a float loses a whole number"
        )]
        let at = NOW - days * DAY + held as f64 * 60.0;
        history
            .add_event(&Event::Turn(logged(session, at, cost)))
            .expect("a turn is added");
    }

    /// A turn as a log says one.
    fn logged(session: &str, at: f64, cost: f64) -> Turn {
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

    fn count(history: &History, read: &str) -> i64 {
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

    /// Three turns from seventy days back and two from ten.
    fn old_and_new() -> History {
        let history = History::memory();
        turn(&history, "old", 70.0, 1.0);
        turn(&history, "old", 70.0, 2.0);
        turn(&history, "older", 71.0, 4.0);
        turn(&history, "new", 10.0, 8.0);
        turn(&history, "new", 10.0, 16.0);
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
    fn a_turn_from_before_the_floor_is_never_counted_again() {
        let history = old_and_new();
        let_go(&history, NOW).expect("old turns are let go");
        let floor = floor(&history).expect("a floor is kept once turns went");
        assert!(
            (floor - (NOW - 63.0 * DAY)).abs() < 1e-6,
            "the floor is {floor}, not sixty-three days back"
        );
        // A log read again from its start says its old turn once more.
        history
            .add_event(&Event::Turn(logged("old", NOW - 70.0 * DAY, 1.0)))
            .expect("an old turn is passed over");
        assert_eq!(
            count(&history, "SELECT COUNT(*) FROM turns"),
            2,
            "a turn from before the floor was held again"
        );
        let hours = sum(&history, "SELECT SUM(cost) FROM turn_hours");
        assert!(
            (hours - 31.0).abs() < 1e-9,
            "the hours hold {hours}, not 31: a turn let go was counted twice"
        );
        history
            .add_event(&Event::Turn(logged("new", floor, 32.0)))
            .expect("a turn at the floor is added");
        assert_eq!(
            count(&history, "SELECT COUNT(*) FROM turns"),
            3,
            "a turn at the floor itself wasn't taken"
        );
    }

    #[test]
    fn nothing_goes_until_a_day_of_turns_has_aged() {
        let history = History::memory();
        turn(&history, "a", 63.5, 1.0);
        turn(&history, "a", 10.0, 2.0);
        let gone = let_go(&history, NOW).expect("the history is read");
        assert_eq!(gone, 0, "a turn went before a day's worth had aged");
        assert_eq!(
            floor(&history),
            None,
            "a floor was laid though nothing went"
        );
        let gone = let_go(&history, NOW + DAY).expect("old turns are let go");
        assert_eq!(gone, 1, "a turn a day past the days kept stayed");
    }

    #[test]
    fn a_pass_lets_go_of_its_most_and_the_floor_rises_only_that_far() {
        let history = History::memory();
        for _ in 0..5 {
            turn(&history, "old", 80.0, 1.0);
        }
        let gone = let_go_at_most(&history, NOW, 2).expect("old turns are let go");
        assert_eq!(gone, 2, "a pass let go of more or fewer than its most");
        let floor = floor(&history).expect("a floor is kept once turns went");
        let below: i64 = history
            .db
            .query_row(
                "SELECT COUNT(*) FROM turns WHERE at < ?1",
                params![floor],
                |row| row.get(0),
            )
            .expect("a count");
        assert_eq!(below, 0, "a turn from before the floor is still held");
        assert!(
            floor < NOW - 79.0 * DAY,
            "the floor rose past the turns still to go, to {floor}: one read again would be lost"
        );
        let gone = let_go_at_most(&history, NOW, 2).expect("old turns are let go");
        assert_eq!(gone, 2, "the next pass didn't go on from the floor");
        let gone = let_go_at_most(&history, NOW, 2).expect("old turns are let go");
        assert_eq!(gone, 1, "the last old turn stayed");
        let hours = sum(&history, "SELECT SUM(cost) FROM turn_hours");
        assert!(
            (hours - 5.0).abs() < 1e-9,
            "the hours hold {hours}, not the 5 the turns cost"
        );
    }

    #[test]
    fn the_floor_never_falls() {
        let history = old_and_new();
        let_go(&history, NOW).expect("old turns are let go");
        let floor = floor(&history).expect("a floor is kept once turns went");
        // Turns from before the floor, as a spend-watch from before floors
        // would add them were the system taken back a while.
        for minute in 0..3 {
            history
                .db
                .execute(
                    "INSERT INTO turns (session, at, hour, model, provider, kind, quest, input,
                     output, cache_read, cache_write, cache_write_long, cost, cost_cache_write,
                     cost_output, gap, rebuilt, rebuilt_cost, cause) VALUES
                     ('back', ?1, ?2, 'opus', 'anthropic', 'agent', NULL,
                     0, 0, 0, 0, 0, 1, 0, 0, NULL, 0, 0, NULL)",
                    params![
                        NOW - 80.0 * DAY + f64::from(minute) * 60.0,
                        crate::time::hour_of(NOW - 80.0 * DAY)
                    ],
                )
                .expect("a turn is added as an older spend-watch adds one");
        }
        let gone = let_go_at_most(&history, NOW, 1).expect("old turns are let go");
        assert_eq!(gone, 1, "a pass let go of more or fewer than its most");
        assert_eq!(
            super::floor(&history),
            Some(floor),
            "the floor fell to the turns just let go, so a turn let go before could be \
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
        // More go later, some in a minute kept already.
        history
            .db
            .execute(
                "INSERT INTO aged_minutes VALUES (?1, 0.5)
                 ON CONFLICT (minute) DO UPDATE SET cost = cost + 0.5",
                params![after[0].0],
            )
            .expect("a kept minute is added to");
        let more = minutes(&history).expect("the minutes are read");
        assert!(
            (more[0].1 - after[0].1 - 0.5).abs() < 1e-9,
            "a minute kept twice isn't summed: {more:?}"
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
            Some("let go of 3 turns older than 63 days; their hours keep what they cost"),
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
            floor(&history),
            None,
            "a floor was laid though nothing went"
        );
    }
}
