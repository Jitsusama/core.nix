//! Letting old turns go, so the history stops growing: on 12 December 2026
//! it was 3 GB, nearly all of it 6.6 million turns, and nothing had ever
//! taken one out. What reads a turn itself reads the last weeks alone: the
//! burn by the minute over `detect::BURN_DAYS`, yesterday's notice, a
//! span's unfinished hour. Everything older is read from the hours the
//! history sums as turns are added (`turn_hours`, `waste_hours`), and
//! those keep what a turn let go cost: where pi's old logs have been
//! cleared away the history is the only record of that spend, and it must
//! not get cheaper with age. The backtest alone replays every minute
//! there ever was, so each minute's spend is kept for it as its turns go
//! (`aged_minutes`).
//!
//! A turn let go must never be counted again. A log read again from its
//! start says every turn it ever held, and the hours would take an old one
//! a second time, so the history keeps a floor, the latest time it let go
//! up to, and takes no turn from before it. The history itself refuses
//! one, by a trigger on its turns (`GUARD`), so a spend-watch from before
//! floors, opening this history after a system is taken back, counts none
//! twice either. A log first met with turns older than the floor adds
//! nothing for them.
//!
//! Three things keep a turn from being lost. The days are counted back
//! from the newest turn held where the clock reads later than that, so a
//! clock read years ahead as a machine starts lets nothing go. A log
//! forgotten has its turns taken out of the hours until it is read again,
//! and were the floor to rise meanwhile they would be refused for good:
//! nothing is let go from a log's forgetting until every log has been
//! read whole (`OWED`). And all of one letting-go is one transaction.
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

/// The key that says a log was forgotten and its turns taken out of the
/// hours, until every log has been read whole again: "1" while it is so.
pub const OWED: &str = "turns_owed";

/// The key the reason old turns last weren't let go is kept under, so it
/// is said once while it stands, through a restart too.
const UNAGED: &str = "turns_unaged";

/// What keeps a turn from before the floor out, whoever adds it: the
/// insert of that one turn is passed over, as one held already is. Where
/// no floor is kept it passes nothing over. A shape that makes `turns`
/// again loses it until the next letting-go makes it again.
const GUARD: &str = "CREATE TRIGGER IF NOT EXISTS turns_floor BEFORE INSERT ON turns \
                     WHEN NEW.at < (SELECT CAST(value AS REAL) FROM meta \
                     WHERE key = 'turns_floor') \
                     BEGIN SELECT RAISE(IGNORE); END";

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
/// triggers are taken off and put back a few times a day, not every
/// pass: each time, every statement any reader holds is made again. The
/// days are counted back from the newest turn held where `now` is later.
///
/// # Errors
///
/// As `let_go`, and while a log forgotten hasn't been read again whole.
pub fn let_go_at_most(history: &History, now: f64, most: i64) -> Result<usize, String> {
    if history.meta(OWED).as_deref() == Some("1") {
        return Err(
            "a log was forgotten and not every log has been read whole since, so its \
             turns may be out of the hours yet"
                .into(),
        );
    }
    let (oldest, newest): (Option<f64>, Option<f64>) = history
        .db
        .query_row("SELECT MIN(at), MAX(at) FROM turns", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .map_err(sql)?;
    let (Some(oldest), Some(newest)) = (oldest, newest) else {
        return Ok(0);
    };
    let aged = now.min(newest) - crate::stats::count(KEPT_DAYS) * DAY;
    if oldest >= aged - DAY {
        return Ok(0);
    }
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
    history.db.execute_batch(GUARD).map_err(sql)?;
    let floor = floor(history).map_or(upto, |floor| floor.max(upto));
    history.set_meta(FLOOR, &floor.to_string())?;
    Ok(gone)
}

/// What the daemon's journal says of one pass's letting go: nothing where
/// nothing went, how many went, or why none could. A reason is said once
/// while it stands, kept in `last`, since a history that can't let go
/// fails the same way at every pass.
fn said(outcome: Result<usize, String>, last: &mut Option<String>) -> Option<String> {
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

/// Lets old turns go as `let_go` does, and answers the line the journal
/// is owed, if any. Why none could go is kept in the history, so it is
/// said once while it stands, not at every pass nor again at each start.
pub fn told(history: &History, now: f64) -> Option<String> {
    let before = history.meta(UNAGED).filter(|why| !why.is_empty());
    let mut last = before.clone();
    let line = said(let_go(history, now), &mut last);
    if last != before {
        // Unkept, the reason is only said again at the next pass.
        let _ = history.set_meta(UNAGED, last.as_deref().unwrap_or(""));
    }
    line
}

/// Says every log has been read whole, so no log forgotten is owed its
/// turns any more and old turns may be let go.
///
/// # Errors
///
/// When the history can't be written.
pub fn read_whole(history: &History) -> Result<(), String> {
    if history.meta(OWED).as_deref() == Some("1") {
        history.set_meta(OWED, "")?;
    }
    Ok(())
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
        let at = NOW - days * DAY + sum(history, "SELECT COUNT(*) * 60.0 FROM turns");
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

    /// Three turns from seventy days back, one from ten and one from now.
    fn old_and_new() -> History {
        let history = History::memory();
        turn(&history, "old", 70.0, 1.0);
        turn(&history, "old", 70.0, 2.0);
        turn(&history, "older", 71.0, 4.0);
        turn(&history, "new", 10.0, 8.0);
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
    fn a_turn_from_before_the_floor_is_never_counted_again() {
        let history = old_and_new();
        let_go(&history, NOW).expect("old turns are let go");
        let floor = floor(&history).expect("a floor is kept once turns went");
        assert!(
            (floor - (NOW - 63.0 * DAY)).abs() < 1e-6,
            "the floor is {floor}, not sixty-three days back"
        );
        // A log read again from its start says its old turn once more.
        // The statement that adds it is the one every spend-watch before
        // floors runs, so one of those is refused the same.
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
        turn(&history, "a", 0.0, 2.0);
        let gone = let_go(&history, NOW).expect("the history is read");
        assert_eq!(gone, 0, "a turn went before a day's worth had aged");
        assert_eq!(
            floor(&history),
            None,
            "a floor was laid though nothing went"
        );
        turn(&history, "a", -1.0, 4.0);
        let gone = let_go(&history, NOW + DAY).expect("old turns are let go");
        assert_eq!(gone, 1, "a turn a day past the days kept stayed");
    }

    #[test]
    fn a_pass_lets_go_of_its_most_and_the_floor_rises_only_that_far() {
        let history = History::memory();
        for _ in 0..5 {
            turn(&history, "old", 80.0, 1.0);
        }
        turn(&history, "new", 0.0, 0.0);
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
        // Turns from before the floor, as could only be added where what
        // refuses them is gone, as after a shape that made turns again.
        history
            .db
            .execute_batch("DROP TRIGGER turns_floor")
            .expect("what refuses a turn from before the floor is dropped");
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
                .expect("a turn from before the floor is added");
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
    // set, must not take every turn for old: the floor would then stand in
    // the future and refuse every turn the logs say until time caught up.
    #[test]
    fn a_clock_read_ahead_lets_nothing_go() {
        let history = History::memory();
        turn(&history, "a", 30.0, 1.0);
        turn(&history, "a", 0.0, 2.0);
        let gone = let_go(&history, NOW + 3650.0 * DAY).expect("the history is read");
        assert_eq!(
            gone, 0,
            "turns inside the days kept went by a clock read ahead"
        );
        assert_eq!(
            floor(&history),
            None,
            "a floor was laid by a clock read ahead"
        );
    }

    // A log forgotten has its turns out of the hours until it is read
    // again. Were the floor to rise meanwhile, those it rose past would
    // be refused as the log is read: in neither the turns nor the hours.
    #[test]
    fn nothing_goes_while_a_forgotten_log_is_not_yet_read_again() {
        let history = old_and_new();
        turn(&history, "other", 5.0, 32.0);
        history
            .set_file("other.jsonl", "identity", 10, "{}", Some("other"))
            .expect("a log is kept");
        history
            .forget_file("other.jsonl")
            .expect("the log is forgotten");
        let refused = let_go(&history, NOW).expect_err("a forgotten log holds old turns in");
        assert!(
            refused.contains("forgotten"),
            "the refusal doesn't say a log was forgotten: {refused}"
        );
        assert_eq!(
            (
                count(&history, "SELECT COUNT(*) FROM turns"),
                floor(&history)
            ),
            (5, None),
            "a turn went, or a floor was laid, while a forgotten log was unread"
        );
        read_whole(&history).expect("the logs are said read whole");
        let gone = let_go(&history, NOW).expect("old turns are let go");
        assert_eq!(gone, 3, "old turns stayed once every log was read whole");
        history
            .forget_copied("new", NOW)
            .expect("a copy's turns are forgotten");
        assert_eq!(
            history.meta(OWED).as_deref(),
            Some("1"),
            "a copy's turns were forgotten and nothing says they're owed"
        );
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
            Some("let go of 3 turns older than 63 days; their hours keep what they cost"),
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
