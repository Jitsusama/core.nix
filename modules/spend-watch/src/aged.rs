//! Letting old turns go, so the history stops growing: on 12 December 2026
//! it was 3 GB, nearly all of it 6.6 million turns, and nothing had ever
//! taken one out. Nine weeks of turns were kept at first, and nine tenths
//! of those 6.6 million were inside them, so nearly nothing went. What
//! reads a turn itself reads the last week alone: yesterday's notice, a
//! refusal's provider, the ragged first hour of this week's span.
//! Everything older is read from the hours the history sums as turns are
//! added (`turn_hours`, `waste_hours`), and those keep what a turn let go
//! cost: where pi's old logs have been cleared away the history is the
//! only record of that spend, and it must not get cheaper with age. The
//! burn over `detect::BURN_DAYS` and the backtest read spend by the
//! minute, further back than turns are kept, so each minute's spend is
//! kept for them as its turns go (`aged_minutes`). A span with a ragged
//! edge further back than that starts at its hour (`held_from`).
//!
//! A turn let go must never be counted again. A log read again from its
//! start says every turn it ever held, and the hours would take an old one
//! a second time, so the history keeps each session a cut-off, the time of
//! its latest turn let go (`aged_sessions`), and takes no turn of that
//! session from then or before. The history itself refuses one, by a
//! trigger on its turns (`CUT`), so a spend-watch from before cut-offs,
//! opening this history after a system is taken back, counts none twice
//! either. A cut-off is its session's alone: a log met late, one brought
//! from another machine say, whose session has let nothing go here, is
//! counted however old its turns are, and they go at the next
//! letting-go.
//!
//! A spend-watch of 12 December 2026 kept one floor for every session
//! instead (`FLOOR`), the latest time it had let go up to, and refused
//! any turn from before it. A history that holds one keeps it where it
//! stood, with its trigger (`GUARD`), since the turns let go under it
//! have no cut-off: there alone a log first met with turns older than
//! that floor adds nothing for them.
//!
//! Three things keep a turn from being lost. The days are counted back
//! from the newest turn held where the clock reads later than that, so a
//! clock read years ahead as a machine starts lets nothing go. A log
//! forgotten has its turns taken out of the hours until it is read
//! again, so a forgetting says its session is owed them (`OWED`), and
//! until that log has been read to its end none of the session's turns
//! is let go: a cut-off laid part of the way through would refuse a turn
//! the log says later for an earlier time, and under a floor kept from
//! before, its turns come back in down to that floor as it stood. A log
//! that never reads holds back its own session's turns alone. And all of
//! one letting-go is one transaction.
//!
//! One turn can be said under two sessions: pi copies a session's log
//! into the one forked from it, and the copy's turns from before the
//! fork are its parent's to count (`logs::copies`). A cut-off is its
//! session's alone, so two things keep such a turn to one count. A
//! parent whose turns went still counts as held (`went`), so a copy met
//! after counts its own turns alone. And a copy read whole, its parent
//! not here, is owed its turns as a forgotten session is (`awaits`):
//! none of them goes until the parent lands and those copied come out
//! of the hours. A copy whose parent never lands keeps its turns for
//! good.
//!
//! Nothing is vacuumed: the pages a turn leaves are written over by the
//! turns that come, so the file holds its size and doesn't shrink.

use crate::history::{History, sql};
use crate::time::DAY;
use rusqlite::OptionalExtension;

/// How many days of turns are kept as turns: the week a span reads from
/// its first day's start, which in a zone not a whole number of hours
/// from UTC is a ragged hour read from the turns, and a day more, so a
/// clock set back an hour or a log read late still finds that week whole.
pub const KEPT_DAYS: usize = 8;

/// The most turns one pass lets go, so a history bounded for the first
/// time, with months to let go, lets them go over hundreds of passes and
/// holds none of them for all of it. Where 68,000 turns come in a day,
/// as on 12 December 2026, this is some three and a half hours of them.
/// How long a pass takes to let this many go isn't measured.
pub const MOST: i64 = 10_000;

/// The key the one floor of a spend-watch of 12 December 2026 is kept
/// under, in a history that let turns go by it: the time before which it
/// holds and takes no turn, in seconds. Nothing raises it any more.
pub const FLOOR: &str = "turns_floor";

/// Each session's cut-off: the time of its latest turn let go, in
/// seconds. One row a session any of whose turns went, of 56,626
/// sessions held on 12 December 2026.
const CUT_OFFS: &str = "CREATE TABLE IF NOT EXISTS aged_sessions \
                        (session TEXT PRIMARY KEY, upto REAL NOT NULL) WITHOUT ROWID";

/// What keeps out a turn from a session's cut-off or before, whoever
/// adds it: the insert of that one turn is passed over, as one held
/// already is. A session with no cut-off has none passed over. It is
/// made as `GUARD` is.
const CUT: &str = "BEFORE INSERT ON turns \
                   WHEN NEW.at <= (SELECT upto FROM aged_sessions \
                   WHERE session = NEW.session) \
                   BEGIN SELECT RAISE(IGNORE); END";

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

/// What stands where the forgotten log's path does for a session that
/// waits on its parent (`awaits`): no log is at it, so none read to its
/// end ends what the session is owed.
const PARENT: &str = "its parent";

/// The sessions owed their turns, as a query a statement reads them by.
const OWED_SESSIONS: &str = "(SELECT substr(key, 12) FROM meta \
                             WHERE key >= 'turns_owed:' AND key < 'turns_owed;')";

/// The key the reason old turns last weren't let go is kept under, so it
/// is said once while it stands, through a restart too.
const UNAGED: &str = "turns_unaged";

/// What keeps a turn from before the one floor out, whoever adds it: the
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

/// The index of turns by their session alone, which a history from
/// before 12 December 2026 holds: 344 MB of 3 GB then, and nothing reads
/// by it that `turns_once`, which begins with the session, doesn't
/// serve. It goes as old turns are first looked for, and no history is
/// built with one.
const BY_SESSION: &str = "turns_session";

/// Each minute's spend of the turns let go, added to as more go.
const MINUTES: &str = "CREATE TABLE IF NOT EXISTS aged_minutes \
                       (minute INTEGER PRIMARY KEY, cost REAL NOT NULL)";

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
/// cost, each minute's spend is kept for the backtest, and each session's
/// cut-off rises to its latest turn let go. Waiting for a day's worth means the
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
/// called in, their hours keeping what they cost, their minutes kept and
/// their sessions' cut-offs raised, none ever lowered:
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
    history
        .db
        .execute(
            &format!(
                "INSERT INTO aged_sessions SELECT session, MAX(at) FROM turns
                 WHERE {old} GROUP BY session
                 ON CONFLICT (session) DO UPDATE SET upto = MAX(upto, excluded.upto)"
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

/// Makes what refuses a turn from a session's cut-off or before, and one
/// from before the one floor, each where the history lacks it or holds
/// another text of it, and the cut-offs' table with them: the trigger
/// that reads it fails every insert where it is missing. The index of
/// turns by session alone goes here too, where a history holds one
/// (`BY_SESSION`).
fn guarded(history: &History) -> Result<(), String> {
    let mut made = Vec::new();
    for (name, text) in [("turns_floor", GUARD), ("turns_aged", CUT)] {
        if !made_by(history, name)?.is_some_and(|held| held.ends_with(text)) {
            made.push(format!(
                "DROP TRIGGER IF EXISTS {name}; CREATE TRIGGER {name} {text};"
            ));
        }
    }
    if holds(history, "index", BY_SESSION)? {
        made.push(format!("DROP INDEX IF EXISTS {BY_SESSION};"));
    }
    if made.is_empty() {
        return Ok(());
    }
    history.within(|| {
        history
            .db
            .execute_batch(&format!("{CUT_OFFS}; {}", made.concat()))
            .map_err(sql)
    })
}

/// Says the log of `session` at `log` has been read to its end. Where it
/// is the log whose forgetting the session is owed turns by, the session
/// is owed none any more: its old turns are let go as any are, and none
/// let go comes back in. Another log of that session leaves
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

/// Whether any turn of `session` went by its cut-off: the hours hold
/// what they cost, though the history holds none of them. A history
/// that has let nothing go by cut-offs has no table of them, and says
/// no.
#[must_use]
pub fn went(history: &History, session: &str) -> bool {
    history
        .db
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM aged_sessions WHERE session = ?1)",
            [session],
            |row| row.get(0),
        )
        .unwrap_or(false)
}

/// Says `session` is a copy read whole that waits on its parent: none of
/// its turns is let go until `parent_landed`, since those copied would
/// stay in the hours as the parent's own are counted. It is owed nothing
/// from before a floor, and a session owed already stays as it is.
///
/// # Errors
///
/// When the history can't be written.
pub fn awaits(history: &History, session: &str) -> Result<(), String> {
    history
        .db
        .execute(
            "INSERT OR IGNORE INTO meta VALUES (?1 || ?3, '1e308'), (?2 || ?3, ?4)",
            rusqlite::params![OWED, OWED_LOG, session, PARENT],
        )
        .map(|_| ())
        .map_err(sql)
}

/// Says the parent `session` waited on has landed, so it waits no more.
/// One owed its turns by a forgotten log stays owed them.
///
/// # Errors
///
/// When the history can't be written.
pub fn parent_landed(history: &History, session: &str) -> Result<(), String> {
    if history.meta(&format!("{OWED_LOG}{session}")).as_deref() != Some(PARENT) {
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

/// The sessions whose turns are out of the hours: each owed them since
/// its only log was forgotten, until that log is read again to its end,
/// so what the hours say of it meanwhile is a floor. One that waits on
/// its parent (`awaits`) is counted whole, and isn't among them.
///
/// # Errors
///
/// When the history can't be read.
pub fn short(history: &History) -> Result<std::collections::HashSet<String>, String> {
    let mut owed = history
        .db
        .prepare_cached(
            "SELECT substr(key, 12) FROM meta AS owed
             WHERE key >= 'turns_owed:' AND key < 'turns_owed;' AND NOT EXISTS
             (SELECT 1 FROM meta WHERE key = ?1 || substr(owed.key, 12) AND value = ?2)",
        )
        .map_err(sql)?;
    let sessions = owed
        .query_map([OWED_LOG, PARENT], |row| row.get(0))
        .map_err(sql)?;
    sessions.collect::<Result<_, _>>().map_err(sql)
}

/// The instant from which every turn there was is still held as a turn:
/// a day inside `KEPT_DAYS` back from the newest held, or from the
/// clock where it reads earlier, as the days old turns go by are
/// counted. A turn stamped ahead of the clock is the newest for as long
/// as it stands, and counted back from it alone this instant would be
/// ahead of now, with no turn of today trusted. Where no turn is held,
/// no instant is.
///
/// # Errors
///
/// When the history can't be read.
pub fn held_from(history: &History) -> Result<f64, String> {
    let newest: Option<f64> = history
        .db
        .query_row(NEWEST, [], |row| row.get(0))
        .map_err(sql)?;
    Ok(newest.map_or(f64::INFINITY, |newest| {
        newest.min(crate::time::now()) - crate::stats::count(KEPT_DAYS - 1) * DAY
    }))
}

/// Whether the history holds a table or an index, `kind`, named `name`.
pub(crate) fn holds(history: &History, kind: &str, name: &str) -> Result<bool, String> {
    history
        .db
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = ?1 AND name = ?2)",
            [kind, name],
            |row| row.get(0),
        )
        .map_err(sql)
}

/// Whether any minute's spend is kept for turns let go: a history that
/// has let nothing go has no table of them.
///
/// # Errors
///
/// When the history can't be read.
pub fn keeps_minutes(history: &History) -> Result<bool, String> {
    holds(history, "table", "aged_minutes")
}

/// Each minute anything was spent in by pi's logs, with what was spent,
/// in order: the turns held, and the turns let go by their kept minutes.
///
/// # Errors
///
/// When the history can't be read.
pub fn minutes(history: &History) -> Result<Vec<(i64, f64)>, String> {
    let aged = keeps_minutes(history)?;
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

#[cfg(test)]
#[path = "aged_kept_tests.rs"]
mod kept_tests;
