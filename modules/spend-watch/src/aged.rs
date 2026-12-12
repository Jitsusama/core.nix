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
//! so a forgetting keeps, for its session, the floor as it stood then
//! (`OWED`), and until that session's log has been read to its end its
//! turns come back in down to that floor and none of them is let go. The
//! floor rises freely meanwhile, and a log that never reads holds back
//! its own session's turns alone. And all of one letting-go is one
//! transaction.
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

/// What begins the key a forgotten session's floor is kept under, its
/// session after it: the floor as it stood when its only log was
/// forgotten and its turns taken out of the hours, 0 where none was
/// kept. It stays until the log forgotten is read to its end.
pub const OWED: &str = "turns_owed:";

/// What begins the key the forgotten log's path is kept under, its
/// session after it, beside what the session is owed. A session owed
/// with none, as a spend-watch of 12 December 2026 left it, is owed
/// nothing more once any log of it is read to its end.
pub const OWED_LOG: &str = "turns_owed_log:";

/// The sessions owed their turns, as a query a statement reads them by.
const OWED_SESSIONS: &str = "(SELECT substr(key, 12) FROM meta \
                             WHERE key >= 'turns_owed:' AND key < 'turns_owed;')";

/// The key the reason old turns last weren't let go is kept under, so it
/// is said once while it stands, through a restart too.
const UNAGED: &str = "turns_unaged";

/// What keeps a turn from before the floor out, whoever adds it: the
/// insert of that one turn is passed over, as one held already is, but
/// for a session owed its turns, down to the floor kept for it. Where no
/// floor is kept it passes nothing over. Every letting-go makes it where
/// it is missing or reads otherwise, whether or not anything goes, so a
/// shape that makes `turns` again loses it for a pass at most.
const GUARD: &str = "BEFORE INSERT ON turns \
                     WHEN NEW.at < (SELECT CAST(value AS REAL) FROM meta \
                     WHERE key = 'turns_floor') \
                     AND NEW.at < COALESCE((SELECT CAST(value AS REAL) FROM meta \
                     WHERE key = 'turns_owed:' || NEW.session), 1e308) \
                     BEGIN SELECT RAISE(IGNORE); END";

/// The oldest turn that may be let go, read from the oldest end of the
/// index of turns by time, and the newest turn held, from its other end:
/// asked for in one statement, SQLite walks the whole index.
const OLDEST: &str = "SELECT at FROM turns WHERE session NOT IN {owed} ORDER BY at LIMIT 1";
const NEWEST: &str = "SELECT MAX(at) FROM turns";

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
/// days are counted back from the newest turn held where `now` is later,
/// and no turn of a session owed its turns goes (`OWED`).
///
/// # Errors
///
/// As `let_go`.
pub fn let_go_at_most(history: &History, now: f64, most: i64) -> Result<usize, String> {
    guarded(history)?;
    let oldest: Option<f64> = history
        .db
        .query_row(&OLDEST.replace("{owed}", OWED_SESSIONS), [], |row| {
            row.get(0)
        })
        .optional()
        .map_err(sql)?;
    let newest: Option<f64> = history
        .db
        .query_row(NEWEST, [], |row| row.get(0))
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
            &format!(
                "SELECT at FROM turns WHERE at < ?1 AND session NOT IN {OWED_SESSIONS} \
                 ORDER BY at LIMIT 1 OFFSET ?2"
            ),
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
    let old = format!("at < ?1 AND session NOT IN {OWED_SESSIONS}");
    history
        .db
        .execute(
            &format!(
                "INSERT INTO aged_minutes SELECT CAST(at / 60 AS INTEGER), SUM(cost) FROM turns
                 WHERE {old} GROUP BY 1
                 ON CONFLICT (minute) DO UPDATE SET cost = cost + excluded.cost"
            ),
            [upto],
        )
        .map_err(sql)?;
    let gone = history
        .db
        .execute(&format!("DELETE FROM turns WHERE {old}"), [upto])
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

/// Makes what refuses a turn from before the floor where the history
/// lacks it or holds another text of it.
fn guarded(history: &History) -> Result<(), String> {
    if made_by(history, "turns_floor")?.is_some_and(|text| text.ends_with(GUARD)) {
        return Ok(());
    }
    history.within(|| {
        history
            .db
            .execute_batch(&format!(
                "DROP TRIGGER IF EXISTS turns_floor; CREATE TRIGGER turns_floor {GUARD}"
            ))
            .map_err(sql)
    })
}

/// Says the log of `session` at `log` has been read to its end. Where it
/// is the log whose forgetting the session is owed turns by, the session
/// is owed none any more: its turns from before the floor are let go as
/// any are, and none comes back in. Another log of that session leaves
/// it owed, since the forgotten one may have turns to say yet.
///
/// # Errors
///
/// When the history can't be written.
pub fn returned(history: &History, session: &str, log: &str) -> Result<(), String> {
    let other: bool = history
        .db
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM meta WHERE key = ?1 || ?2 AND value != ?3)",
            rusqlite::params![OWED_LOG, session, log],
            |row| row.get(0),
        )
        .map_err(sql)?;
    if other {
        return Ok(());
    }
    history
        .db
        .execute(
            "DELETE FROM meta WHERE key IN (?1 || ?3, ?2 || ?3)",
            rusqlite::params![OWED, OWED_LOG, session],
        )
        .map(|_| ())
        .map_err(sql)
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
#[path = "aged_tests.rs"]
mod tests;
