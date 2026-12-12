//! The history: everything read, kept for good in SQLite, and rebuildable
//! from its sources, so it needs no backup. One thing is not kept for
//! good: a turn older than eight days is let go, its hour keeping what it
//! cost (`aged`), and where pi's logs of that time have been cleared
//! away, the hours are the only record of that spend and no source builds
//! them again. Each feed is told what's kept
//! of its bill as it starts (`feed::kept_line`), so one built afresh is
//! told it again. A shape that only grows is brought up to date where it
//! stands, which costs no backfill; one that doesn't read is set aside and
//! the sources read again; and one a newer spend-watch keeps is left as it
//! is, since that one still reads all of it.
//!
//! The daemon writes it and the command line reads it, both at once, so it
//! runs in WAL mode with a patient lock.

use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension, params};
use std::path::Path;
use std::time::Duration;

/// Bumped whenever a table's shape or meaning changes.
pub const SCHEMA: i64 = 12;

/// The most the write-ahead log keeps on disk once checkpointed. SQLite
/// otherwise keeps it at the largest it ever grew: on 7 November 321 MB,
/// beside a 400 MB history, every frame of it already checkpointed.
const WAL_LIMIT: i64 = 32 * 1024 * 1024;
/// Whether another log holds a session, asked as a log is forgotten. It
/// reads only the session index, and a test asks SQLite's plan for this
/// very text so the two can't drift apart.
const OTHERS_HOLD_SESSION: &str =
    "SELECT EXISTS (SELECT 1 FROM files WHERE session = ?1 AND path != ?2)";

/// Keeps, in the transaction that forgets a session's turns and before
/// they go, that the session is owed them and how far down: the one
/// floor an earlier spend-watch left where the history holds one, or
/// the session's oldest turn where that is older, as one that came back
/// in under an earlier forgetting is, and 0 where it holds no floor.
/// None of its turns is let go until its log is read again to its end,
/// and under that floor they come back in down to there (`aged`). A
/// session owed already keeps what it was first
/// owed down to. The log forgotten is kept beside it, at `path`, since
/// only that log read to its end has said them all again.
fn owed(forget: &Connection, session: &str, path: &str) -> Result<(), String> {
    let floor: Option<String> = forget
        .query_row(
            "SELECT value FROM meta WHERE key = ?1",
            [crate::aged::FLOOR],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql)?;
    let floor = floor.and_then(|floor| floor.parse::<f64>().ok());
    let oldest: Option<f64> = forget
        .query_row(
            "SELECT MIN(at) FROM turns WHERE session = ?1",
            [session],
            |row| row.get(0),
        )
        .map_err(sql)?;
    let down_to = floor.unwrap_or(0.0).min(oldest.unwrap_or(f64::INFINITY));
    for (key, value) in [
        (crate::aged::OWED, down_to.to_string()),
        (crate::aged::OWED_LOG, path.to_owned()),
    ] {
        forget
            .execute(
                "INSERT OR IGNORE INTO meta VALUES (?1 || ?2, ?3)",
                params![key, session, value],
            )
            .map_err(sql)?;
    }
    Ok(())
}

/// Each hour's turns summed by what the picture splits them by, kept as
/// they're added and forgotten. Every pass reads every hour, and summing
/// the turns again each time cost most of a pass once they were counted
/// in hundreds of thousands; these are a fiftieth as many. A turn's
/// provider and the budget its log said are among what they're split by,
/// since the budget a turn draws on is worked out from both.
macro_rules! hours {
    () => {
        "
CREATE TABLE turn_hours (
    hour INTEGER NOT NULL, session TEXT NOT NULL, quest TEXT, model TEXT NOT NULL,
    kind TEXT NOT NULL, provider TEXT NOT NULL, budget TEXT, turns INTEGER NOT NULL,
    cost REAL NOT NULL);
CREATE INDEX turn_hours_key ON turn_hours (hour, session, quest, model, kind);
CREATE TRIGGER turn_hours_add AFTER INSERT ON turns BEGIN
    INSERT INTO turn_hours SELECT NEW.hour, NEW.session, NEW.quest, NEW.model, NEW.kind,
        NEW.provider, NEW.budget, 0, 0
        WHERE NOT EXISTS (SELECT 1 FROM turn_hours WHERE hour = NEW.hour
            AND session = NEW.session AND quest IS NEW.quest AND model = NEW.model
            AND kind = NEW.kind AND provider = NEW.provider AND budget IS NEW.budget);
    UPDATE turn_hours SET turns = turns + 1, cost = cost + NEW.cost
        WHERE hour = NEW.hour AND session = NEW.session AND quest IS NEW.quest
            AND model = NEW.model AND kind = NEW.kind AND provider = NEW.provider
            AND budget IS NEW.budget;
END;
CREATE TRIGGER turn_hours_take AFTER DELETE ON turns BEGIN
    UPDATE turn_hours SET turns = turns - 1, cost = cost - OLD.cost
        WHERE hour = OLD.hour AND session = OLD.session AND quest IS OLD.quest
            AND model = OLD.model AND kind = OLD.kind AND provider = OLD.provider
            AND budget IS OLD.budget;
    DELETE FROM turn_hours WHERE turns = 0 AND hour = OLD.hour AND session = OLD.session
        AND quest IS OLD.quest AND model = OLD.model AND kind = OLD.kind
        AND provider = OLD.provider AND budget IS OLD.budget;
END;
CREATE TRIGGER turns_stay BEFORE UPDATE ON turns BEGIN
    SELECT RAISE(ABORT, 'a turn is added or forgotten, never changed');
END;
"
    };
}

/// The hours as the fourth shape first kept them, before they were split
/// by provider and budget, which taking a third shape up builds.
macro_rules! hours_4 {
    () => {
        "
CREATE TABLE turn_hours (
    hour INTEGER NOT NULL, session TEXT NOT NULL, quest TEXT, model TEXT NOT NULL,
    kind TEXT NOT NULL, turns INTEGER NOT NULL, cost REAL NOT NULL);
CREATE INDEX turn_hours_key ON turn_hours (hour, session, quest, model, kind);
CREATE TRIGGER turn_hours_add AFTER INSERT ON turns BEGIN
    INSERT INTO turn_hours SELECT NEW.hour, NEW.session, NEW.quest, NEW.model, NEW.kind, 0, 0
        WHERE NOT EXISTS (SELECT 1 FROM turn_hours WHERE hour = NEW.hour
            AND session = NEW.session AND quest IS NEW.quest AND model = NEW.model
            AND kind = NEW.kind);
    UPDATE turn_hours SET turns = turns + 1, cost = cost + NEW.cost
        WHERE hour = NEW.hour AND session = NEW.session AND quest IS NEW.quest
            AND model = NEW.model AND kind = NEW.kind;
END;
CREATE TRIGGER turn_hours_take AFTER DELETE ON turns BEGIN
    UPDATE turn_hours SET turns = turns - 1, cost = cost - OLD.cost
        WHERE hour = OLD.hour AND session = OLD.session AND quest IS OLD.quest
            AND model = OLD.model AND kind = OLD.kind;
    DELETE FROM turn_hours WHERE turns = 0 AND hour = OLD.hour AND session = OLD.session
        AND quest IS OLD.quest AND model = OLD.model AND kind = OLD.kind;
END;
CREATE TRIGGER turns_stay BEFORE UPDATE ON turns BEGIN
    SELECT RAISE(ABORT, 'a turn is added or forgotten, never changed');
END;
"
    };
}

/// Each hour's turns summed by what the waste and work figures split them
/// by, kept as they're added and forgotten, for the reason `turn_hours`
/// is: a week's or a month's figures summed from the turns fetched each
/// one at random through `turns_at`, and on 21 November a pass read 22 GB
/// that way from a history of 2 GB. Kept apart from `turn_hours`, which
/// every pass reads for every hour, since splitting those by cause too
/// would grow every one of those reads. Its sums are the turns' but for
/// rounding, as `turn_hours`' are: each adds and takes a turn as it comes.
macro_rules! waste_hours {
    () => {
        "
CREATE TABLE waste_hours (
    hour INTEGER NOT NULL, session TEXT NOT NULL, quest TEXT, model TEXT NOT NULL,
    kind TEXT NOT NULL, cause TEXT, turns INTEGER NOT NULL, cost REAL NOT NULL,
    cost_cache_write REAL NOT NULL, rebuilt_cost REAL NOT NULL, cache_read REAL NOT NULL,
    prompt REAL NOT NULL);
CREATE INDEX waste_hours_key ON waste_hours (hour, session, quest, model, kind, cause);
CREATE TRIGGER waste_hours_add AFTER INSERT ON turns BEGIN
    INSERT INTO waste_hours SELECT NEW.hour, NEW.session, NEW.quest, NEW.model, NEW.kind,
        NEW.cause, 0, 0, 0, 0, 0, 0
        WHERE NOT EXISTS (SELECT 1 FROM waste_hours WHERE hour = NEW.hour
            AND session = NEW.session AND quest IS NEW.quest AND model = NEW.model
            AND kind = NEW.kind AND cause IS NEW.cause);
    UPDATE waste_hours SET turns = turns + 1, cost = cost + NEW.cost,
        cost_cache_write = cost_cache_write + NEW.cost_cache_write,
        rebuilt_cost = rebuilt_cost + NEW.rebuilt_cost,
        cache_read = cache_read + NEW.cache_read,
        prompt = prompt + NEW.input + NEW.cache_read + NEW.cache_write
        WHERE hour = NEW.hour AND session = NEW.session AND quest IS NEW.quest
            AND model = NEW.model AND kind = NEW.kind AND cause IS NEW.cause;
END;
CREATE TRIGGER waste_hours_take AFTER DELETE ON turns BEGIN
    UPDATE waste_hours SET turns = turns - 1, cost = cost - OLD.cost,
        cost_cache_write = cost_cache_write - OLD.cost_cache_write,
        rebuilt_cost = rebuilt_cost - OLD.rebuilt_cost,
        cache_read = cache_read - OLD.cache_read,
        prompt = prompt - OLD.input - OLD.cache_read - OLD.cache_write
        WHERE hour = OLD.hour AND session = OLD.session AND quest IS OLD.quest
            AND model = OLD.model AND kind = OLD.kind AND cause IS OLD.cause;
    DELETE FROM waste_hours WHERE turns = 0 AND hour = OLD.hour AND session = OLD.session
        AND quest IS OLD.quest AND model = OLD.model AND kind = OLD.kind
        AND cause IS OLD.cause;
END;
"
    };
}

/// Which hours' turns moved last, by a count every turn added or forgotten
/// raises, so a daemon keeping the hours gone in memory rereads only those
/// that moved since it read them. Reading every hour of `turn_hours` again
/// each pass read it back off the disk once the machine had dropped it
/// from memory, as it did within 30 seconds on 24 November: about 60 MB a
/// pass, 1.3 to 3.6 MB a second. A move's own count is the most yet plus
/// one, found through its index, so a turn costs two small writes more.
macro_rules! moves {
    () => {
        "
CREATE TABLE hour_moves (hour INTEGER PRIMARY KEY, move INTEGER NOT NULL);
CREATE INDEX hour_moves_move ON hour_moves (move);
CREATE TRIGGER hour_moves_add AFTER INSERT ON turns BEGIN
    INSERT INTO hour_moves
        VALUES (NEW.hour, (SELECT COALESCE(MAX(move), 0) + 1 FROM hour_moves))
        ON CONFLICT (hour) DO UPDATE SET move = excluded.move;
END;
CREATE TRIGGER hour_moves_take AFTER DELETE ON turns BEGIN
    INSERT INTO hour_moves
        VALUES (OLD.hour, (SELECT COALESCE(MAX(move), 0) + 1 FROM hour_moves))
        ON CONFLICT (hour) DO UPDATE SET move = excluded.move;
END;
"
    };
}

/// Each budget a session asked for and couldn't draw on, and why, from
/// the harness's budget entries.
macro_rules! unresolved {
    () => {
        "
CREATE TABLE unresolved (session TEXT NOT NULL, at REAL NOT NULL, budget TEXT NOT NULL,
    missing TEXT NOT NULL);
"
    };
}

/// Each turn, refusal and unresolved budget once, whichever log said it.
/// A session copied to another machine and gone on there keeps its id, so
/// both machines' logs hold the turns from before the copy, and each holds
/// its own after; read together they're the session's turns once. A turn
/// is told by its kind and tokens as well as its instant, so two calls
/// logged in the same millisecond are still two.
macro_rules! once {
    () => {
        "
CREATE UNIQUE INDEX turns_once ON turns (session, at, model, kind, input, output);
CREATE UNIQUE INDEX refusals_once ON refusals (session, at, model);
CREATE UNIQUE INDEX unresolved_once ON unresolved (session, at, budget);
"
    };
}

/// Each time an allowance went over: from when, until when it came back
/// under (none while it's over), and what every source said as it went,
/// kept here as well as in the report written from it.
macro_rules! crossings {
    () => {
        "
CREATE TABLE crossings (
    budget TEXT NOT NULL, allowance TEXT NOT NULL, at REAL NOT NULL, back REAL,
    path TEXT NOT NULL, said TEXT NOT NULL, PRIMARY KEY (budget, allowance, at));
"
    };
}

/// What a feed billed, by everything a record keys it by: an empty budget
/// is the feed's own.
macro_rules! billed {
    ($name:literal) => {
        concat!(
            "CREATE TABLE ",
            $name,
            " (
    feed TEXT NOT NULL, source TEXT NOT NULL, hour INTEGER NOT NULL, tool TEXT NOT NULL,
    model TEXT NOT NULL, vendor TEXT NOT NULL, session TEXT NOT NULL, agent TEXT NOT NULL,
    token TEXT NOT NULL, input REAL NOT NULL, cached REAL NOT NULL, cache_write REAL NOT NULL,
    output REAL NOT NULL, dollars REAL NOT NULL, provisional INTEGER NOT NULL,
    at REAL NOT NULL, budget TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (feed, source, hour, tool, model, vendor, session, agent, token, budget));
"
        )
    };
}

/// Each reading of a feed's caps, for its budget: an empty one is the
/// feed's own. A share's is what's used, and nothing spent.
macro_rules! caps {
    ($name:literal) => {
        concat!(
            "CREATE TABLE ",
            $name,
            " (
    feed TEXT NOT NULL, name TEXT NOT NULL, at REAL NOT NULL, label TEXT NOT NULL,
    allowance REAL, window_hours INTEGER NOT NULL, spent REAL NOT NULL, warn REAL NOT NULL,
    fallback REAL, state TEXT NOT NULL, ends TEXT, ends_known INTEGER NOT NULL,
    resets REAL, budget TEXT NOT NULL DEFAULT '', unit TEXT NOT NULL DEFAULT 'dollars',
    used REAL, PRIMARY KEY (feed, budget, name, at));
"
        )
    };
}

macro_rules! cap_events {
    ($name:literal) => {
        concat!(
            "CREATE TABLE ",
            $name,
            " (
    feed TEXT NOT NULL, name TEXT NOT NULL, at REAL NOT NULL, kind TEXT NOT NULL,
    before REAL, after REAL, spent REAL NOT NULL, budget TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (feed, budget, name, at, kind));
"
        )
    };
}

/// What brings each older shape up to the next, where only something was
/// added: `UPGRADES[n - 1]` takes shape n to n + 1.
const UPGRADES: [&str; 11] = [
    "ALTER TABLE caps ADD COLUMN resets REAL;",
    "ALTER TABLE health ADD COLUMN since REAL;",
    concat!(
        hours_4!(),
        "INSERT INTO turn_hours SELECT hour, session, quest, model, kind, COUNT(*), SUM(cost)
         FROM turns GROUP BY hour, session, quest, model, kind;"
    ),
    "ALTER TABLE sessions ADD COLUMN kind TEXT; ALTER TABLE sessions ADD COLUMN name TEXT;",
    // A turn read before budgets were has none its log said, so it draws
    // on the budget claiming its provider, or the default.
    concat!(
        "ALTER TABLE turns ADD COLUMN budget TEXT;
         DROP TRIGGER turn_hours_add; DROP TRIGGER turn_hours_take; DROP TRIGGER turns_stay;
         DROP TABLE turn_hours;",
        hours!(),
        "INSERT INTO turn_hours SELECT hour, session, quest, model, kind, provider, budget,
         COUNT(*), SUM(cost) FROM turns
         GROUP BY hour, session, quest, model, kind, provider, budget;"
    ),
    // What a feed said before a record could name its budget was its own,
    // and a cap before shares were was in dollars. The budget is part of
    // what keys each, so a feed can say two budgets' alike, and SQLite
    // only keys a table as it's made.
    concat!(
        billed!("billed_7"),
        "INSERT INTO billed_7 SELECT *, '' FROM billed; DROP TABLE billed;
         ALTER TABLE billed_7 RENAME TO billed; CREATE INDEX billed_hour ON billed (hour);",
        caps!("caps_7"),
        "INSERT INTO caps_7 SELECT *, '', 'dollars', NULL FROM caps; DROP TABLE caps;
         ALTER TABLE caps_7 RENAME TO caps;",
        cap_events!("cap_events_7"),
        "INSERT INTO cap_events_7 SELECT *, '' FROM cap_events; DROP TABLE cap_events;
         ALTER TABLE cap_events_7 RENAME TO cap_events;"
    ),
    crossings!(),
    unresolved!(),
    concat!(
        // A session read before machines were is this machine's, and a
        // turn kept twice before is kept once.
        "ALTER TABLE sessions ADD COLUMN machine TEXT;
         DELETE FROM turns WHERE rowid NOT IN
             (SELECT MIN(rowid) FROM turns GROUP BY session, at, model, kind, input, output);
         DELETE FROM refusals WHERE rowid NOT IN
             (SELECT MIN(rowid) FROM refusals GROUP BY session, at, model);
         DELETE FROM unresolved WHERE rowid NOT IN
             (SELECT MIN(rowid) FROM unresolved GROUP BY session, at, budget);",
        once!()
    ),
    concat!(
        waste_hours!(),
        "INSERT INTO waste_hours SELECT hour, session, quest, model, kind, cause, COUNT(*),
         SUM(cost), SUM(cost_cache_write), SUM(rebuilt_cost), SUM(cache_read),
         SUM(input + cache_read + cache_write) FROM turns
         GROUP BY hour, session, quest, model, kind, cause;"
    ),
    // Every hour already summed moved once, which a daemon reading them
    // for the first time reads whole anyway. A history taken back to the
    // eleventh shape by its schema alone still holds the table and its
    // triggers, which would refuse this step and so the history, so they
    // go first.
    concat!(
        "DROP TRIGGER IF EXISTS hour_moves_add; DROP TRIGGER IF EXISTS hour_moves_take;
         DROP TABLE IF EXISTS hour_moves;",
        moves!(),
        "INSERT INTO hour_moves SELECT hour, 1 FROM turn_hours GROUP BY hour;"
    ),
];

const TABLES: &str = concat!(
    "
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE files (
    path TEXT PRIMARY KEY, identity TEXT NOT NULL, offset INTEGER NOT NULL,
    carry TEXT NOT NULL, session TEXT);
CREATE INDEX files_session ON files (session);
CREATE TABLE sessions (
    id TEXT PRIMARY KEY, cwd TEXT NOT NULL, repo TEXT NOT NULL, started REAL NOT NULL,
    kind TEXT, name TEXT,
    machine TEXT);
CREATE TABLE turns (
    session TEXT NOT NULL, at REAL NOT NULL, hour INTEGER NOT NULL, model TEXT NOT NULL,
    provider TEXT NOT NULL, kind TEXT NOT NULL, quest TEXT,
    input REAL NOT NULL, output REAL NOT NULL, cache_read REAL NOT NULL,
    cache_write REAL NOT NULL, cache_write_long REAL NOT NULL,
    cost REAL NOT NULL, cost_cache_write REAL NOT NULL, cost_output REAL NOT NULL,
    gap REAL, rebuilt REAL NOT NULL, rebuilt_cost REAL NOT NULL, cause TEXT,
    budget TEXT);
CREATE INDEX turns_hour ON turns (hour);
CREATE INDEX turns_at ON turns (at);
CREATE TABLE refusals (session TEXT NOT NULL, at REAL NOT NULL, model TEXT NOT NULL,
    said TEXT NOT NULL);
",
    unresolved!(),
    "
CREATE TABLE runs (
    run TEXT NOT NULL, agent TEXT NOT NULL, kind TEXT NOT NULL, model TEXT NOT NULL,
    persona TEXT NOT NULL, parent TEXT, started REAL NOT NULL, ended REAL,
    cost REAL NOT NULL, input REAL NOT NULL, output REAL NOT NULL,
    cache_read REAL NOT NULL, cache_write REAL NOT NULL, sessions TEXT NOT NULL,
    PRIMARY KEY (run, agent));
CREATE TABLE quests (
    id TEXT PRIMARY KEY, title TEXT NOT NULL, kind TEXT NOT NULL, parent TEXT,
    status TEXT NOT NULL, started TEXT, updated TEXT, prs INTEGER NOT NULL,
    sessions TEXT NOT NULL);
",
    billed!("billed"),
    "CREATE INDEX billed_hour ON billed (hour);
CREATE TABLE settled (feed TEXT NOT NULL, source TEXT NOT NULL, through INTEGER NOT NULL,
    PRIMARY KEY (feed, source));
",
    caps!("caps"),
    cap_events!("cap_events"),
    "CREATE TABLE health (feed TEXT NOT NULL, source TEXT NOT NULL, state TEXT NOT NULL,
    message TEXT NOT NULL, sign_in TEXT, at REAL NOT NULL,
    since REAL, PRIMARY KEY (feed, source));
CREATE TABLE actions (feed TEXT NOT NULL, id TEXT NOT NULL, name TEXT NOT NULL,
    run TEXT NOT NULL, fits TEXT NOT NULL, PRIMARY KEY (feed, id));
CREATE TABLE reads (feed TEXT NOT NULL, source TEXT NOT NULL, at REAL NOT NULL,
    bytes REAL NOT NULL, millis REAL NOT NULL, job TEXT NOT NULL);
CREATE TABLE said (feed TEXT NOT NULL, severity TEXT NOT NULL, text TEXT NOT NULL,
    at REAL NOT NULL, PRIMARY KEY (feed, text));
CREATE TABLE findings (
    key TEXT PRIMARY KEY, detector TEXT NOT NULL, severity TEXT NOT NULL,
    title TEXT NOT NULL, detail TEXT NOT NULL, dollars REAL NOT NULL, surprise REAL NOT NULL,
    started REAL NOT NULL, updated REAL NOT NULL, cleared REAL, action TEXT,
    session TEXT, quest TEXT);
CREATE TABLE marks (key TEXT PRIMARY KEY, mark TEXT NOT NULL, at REAL NOT NULL);
CREATE TABLE notices (key TEXT NOT NULL, at REAL NOT NULL, cap INTEGER NOT NULL,
    id INTEGER NOT NULL, withdrawn REAL);
",
    crossings!(),
    hours!(),
    once!(),
    waste_hours!(),
    moves!()
);

pub struct History {
    pub db: Connection,
}

/// A database error as the text every caller reports, for `map_err`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "map_err hands over the error by value, and this is the fn it calls"
)]
pub fn sql(error: rusqlite::Error) -> String {
    error.to_string()
}

/// Whether `error` is another connection holding the history, by SQLite's
/// own code rather than its words: busy while it writes. Locked isn't
/// that: without a shared cache it's a clash inside one connection, which
/// no other connection's write ends, so it's said rather than waited on.
fn held(error: &rusqlite::Error) -> bool {
    error.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy)
}

/// Whether `error` says the history doesn't read, by SQLite's own codes
/// for a file that isn't a database or is damaged. Nothing else sets a
/// history aside: a writer holding it, a lock, a failing disk or a want
/// of memory says nothing about the history, and setting it aside on a
/// wrong guess loses every kept bill, where failing the open costs one.
fn unreadable(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase)
    )
}

/// Whether `error` says the file isn't a database at all: its header isn't
/// SQLite's. Damage is the other half of `unreadable`, but a connection's
/// first read of the schema says damaged too for a schema this SQLite
/// can't parse, as an older system booted again would read a newer
/// spend-watch's, so only this half sets a history aside as it connects.
fn not_a_database(error: &rusqlite::Error) -> bool {
    error.sqlite_error_code() == Some(rusqlite::ErrorCode::NotADatabase)
}

/// Why a history that failed to `read` is kept, naming where it is. A
/// busy one keeps SQLite's words alone, since another connection writing
/// it is waited out rather than stepped past, and moving a history another
/// connection writes would split what it writes. A locked one does too:
/// without a shared cache that's a clash inside this connection, which no
/// move of the file mends. Any other failure may come again at every
/// start, so it names the step out, the history with the two files a
/// write-ahead log keeps beside it.
fn kept(read: &str, path: &Path, error: &rusqlite::Error) -> String {
    let locked = error.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseLocked);
    if held(error) || locked {
        return format!("couldn't {read} {}: {error}", path.display());
    }
    format!(
        "couldn't {read} {}: {error}. If it fails the same way again, moving it and its \
         -wal and -shm aside lets spend-watch start a new one beside them",
        path.display()
    )
}

/// The files a history at `path` is kept in: itself, and the two a
/// write-ahead log keeps beside it.
fn kept_in(path: &Path) -> [std::path::PathBuf; 3] {
    ["", "-wal", "-shm"].map(|suffix| format!("{}{suffix}", path.display()).into())
}

/// Moves the history at `path`, with its -wal and -shm, to `aside` by
/// `rename`, which never replaces. A move that fails puts back what moved
/// before it, the history first, so the next open finds the history where
/// it was and fails the same way, named, rather than building a new one
/// beside a log that stayed, which SQLite would replay into it. A history
/// whose put-back is blocked, by one another opener built since, stays
/// set aside with whichever of its logs moved with it.
///
/// A history already gone is another opener's to set aside, and what's
/// beside it by then may be the new history's own log, so nothing else is
/// moved. A -wal or -shm that isn't there is a history with no log open.
fn set_aside(
    path: &Path,
    aside: &Path,
    rename: impl Fn(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), String> {
    let mut moved = Vec::new();
    for (index, (from, to)) in kept_in(path).into_iter().zip(kept_in(aside)).enumerate() {
        match rename(&from, &to) {
            Ok(()) => moved.push((from, to)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && index == 0 => {
                return Ok(());
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                let mut why = vec![format!(
                    "couldn't set {} aside as {}: {error}",
                    from.display(),
                    to.display()
                )];
                // The history goes back first, and its logs only after it:
                // a log put back beside a history another opener built
                // since would be replayed into that one. A put-back that
                // can't be made leaves the rest with the copy set aside.
                for (put, (from, to)) in moved.iter().enumerate() {
                    if let Err(back) = rename(to, from) {
                        // Only the history's own put-back keeps its logs
                        // with it, and only when one moved after it; a
                        // log's comes after the history is back.
                        let with = match (put, moved.len()) {
                            (0, 1) => "alone, as nothing moved with it",
                            (0, _) => "with what moved with it",
                            _ => "apart from its history, which is back",
                        };
                        why.push(format!(
                            "couldn't put {} back, so it's kept at {}, {with}: {back}",
                            from.display(),
                            to.display()
                        ));
                        break;
                    }
                }
                return Err(why.join("; and "));
            }
        }
    }
    Ok(())
}

/// Moves `from` to `to` only where nothing is at `to`, in one step the
/// kernel makes whole: a plain rename would replace a file at `to`
/// unsaid, and with two openers about, that file can be the history the
/// other just built or one set aside before. A link and an unlink would
/// leave a moment where the old name, once another opener has taken it
/// for a new history, is unlinked from under it. Only a filesystem that
/// can't refuse to replace gets a look and a rename, which leaves the
/// moment between the two.
fn move_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    use rustix::io::Errno;
    match renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE) {
        Err(Errno::INVAL | Errno::NOSYS) => move_looked(from, to),
        moved => moved.map_err(Into::into),
    }
}

/// Moves `from` to `to` after a look that nothing is at `to`, for a
/// filesystem that can't refuse to replace. A `from` that's gone is said
/// first, as the kernel says it, so a history another opener has moved
/// reads as moved, not as blocked. Only a `to` found missing is clear: one
/// the look can't read, such as for want of leave, is that error, since a
/// rename past it could replace what's there. The look and the rename are
/// two steps, so only the lock keeps another opener from filling `to`
/// between them.
fn move_looked(from: &Path, to: &Path) -> std::io::Result<()> {
    from.symlink_metadata()?;
    match to.symlink_metadata() {
        Ok(_) => return Err(std::io::ErrorKind::AlreadyExists.into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    std::fs::rename(from, to)
}

/// Runs `step` with SQLite's sorts going through files, then puts them back
/// in memory whether it worked or not. A step sorts every turn at once,
/// unlike a pass, and once rather than every few minutes: on a history of
/// 3.7 M turns the eleventh shape's took 640 MB in memory and 18 MB
/// through files, so the disk takes it, and the passes after go back to
/// memory.
fn on_disk<T>(db: &Connection, step: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    db.pragma_update(None, "temp_store", "FILE").map_err(sql)?;
    let stepped = step();
    let restored = db.pragma_update(None, "temp_store", "MEMORY").map_err(sql);
    stepped.and_then(|done| restored.map(|()| done))
}

/// How long a connection waits on another's write before it's told the
/// history is busy.
pub(crate) const WAIT: Duration = Duration::from_secs(10);

/// How long a connection to the history at `path` waits on another's
/// write: [`WAIT`], whatever the path.
#[cfg(not(test))]
fn wait_at(_path: &Path) -> Duration {
    WAIT
}

/// How long a connection to the history at `path` waits on another's
/// write: [`WAIT`], but for a history a test has said waits longer
/// ([`waits_long`]).
#[cfg(test)]
fn wait_at(path: &Path) -> Duration {
    let waits = LONG_WAITS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    waits
        .iter()
        .find(|(long, _)| long == path)
        .map_or(WAIT, |(_, wait)| *wait)
}

/// The histories a test has said wait longer on a writer than [`WAIT`].
#[cfg(test)]
static LONG_WAITS: std::sync::Mutex<Vec<(std::path::PathBuf, Duration)>> =
    std::sync::Mutex::new(Vec::new());

/// Makes every connection to the history at `path` wait `wait` on a
/// writer, for a test that tells a wait on the writer from a busy
/// machine's slowness: ten seconds is a wait a loaded machine runs past
/// with no fault, so the test makes it one no load reaches, and still
/// ends as soon as what it looks for is seen.
#[cfg(test)]
pub(crate) fn waits_long(path: &Path, wait: Duration) {
    LONG_WAITS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push((path.to_owned(), wait));
}

/// Why a reader without the lock leaves a history it would build or bring
/// up, in the words a reader's failure is told apart by.
pub const ONLY_THE_HOLDER: &str = "only the spend-watch holding its lock may, and another holds it";

/// Why a history a newer spend-watch keeps, at `shape`, isn't opened.
fn kept_by_newer(path: &Path, shape: i64) -> String {
    format!(
        "{} is kept by a newer spend-watch, at shape {shape} where this one reads up to \
         {SCHEMA}, so it's left as it is",
        path.display()
    )
}

/// What an open found: a history that reads, or one that has to be built
/// again, with the shape it said it had and whether a file was there to
/// set aside.
enum Opened {
    Read(History),
    Unread { schema: Option<i64>, existing: bool },
}

impl History {
    /// Opens the history, setting aside one that doesn't read so it's
    /// built again from the sources. One a newer spend-watch keeps is left
    /// as it is and refused: an older system booted again shouldn't cost
    /// the bill the newer one was told.
    ///
    /// Only whatever holds spend-watch's lock opens it this way, since a
    /// set-aside is three moves and a build, and two openers making them
    /// at once can each set aside or build over the other's. Anything else
    /// opens it with `open_taking`.
    pub fn open(path: &Path) -> Result<History, String> {
        match History::opened(path, true)? {
            Opened::Read(history) => Ok(history),
            Opened::Unread { schema, existing } => History::built(path, schema, existing),
        }
    }

    /// Opens the history for one that doesn't hold spend-watch's lock, as
    /// a reader beside the watch: one that reads at this shape is opened as
    /// it is, and one to be built or brought up waits on `take`, which
    /// takes the lock, or answers none while another holds it. The open is
    /// then made again under it, since whatever held the lock may have
    /// built the history meanwhile, and the lock is held until it's done.
    pub fn open_taking<Held>(
        path: &Path,
        take: impl FnOnce() -> Result<Option<Held>, String>,
    ) -> Result<History, String> {
        if let Opened::Read(history) = History::opened(path, false)? {
            return Ok(history);
        }
        let Some(_held) = take()? else {
            return Err(format!(
                "the history at {} has to be built or brought up, which {ONLY_THE_HOLDER}",
                path.display()
            ));
        };
        History::open(path)
    }

    /// The history at `path` when it reads, or what's to be built when it
    /// doesn't. Only one that `holds` the lock brings an older shape up or
    /// makes the file where none is; for anything else those are left for
    /// the holder, as a history to be built.
    fn opened(path: &Path, holds: bool) -> Result<Opened, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        if let Some(shape) = History::newer(path) {
            return Err(kept_by_newer(path, shape));
        }
        let existing = path.exists();
        // A file that isn't a database fails as the connection first reads
        // it, before any shape is read, so it's set aside here. A schema
        // that doesn't parse fails here too, as damage, but so does one a
        // newer SQLite wrote, which `newer` can't read either, so that
        // history is kept and named rather than lost to a rollback.
        let history = match History::connected(path, holds) {
            Ok(history) => Some(history),
            // Only where none was there to open, since the file isn't made;
            // one that's there and can't be opened is the open's error.
            Err(error)
                if !holds
                    && !existing
                    && error.sqlite_error_code() == Some(ErrorCode::CannotOpen) =>
            {
                return Ok(Opened::Unread {
                    schema: None,
                    existing,
                });
            }
            Err(error) if not_a_database(&error) => None,
            Err(error) => return Err(kept("open the history at", path, &error)),
        };
        let schema = match &history {
            Some(history) => history.shaped(path)?,
            None => None,
        };
        // The look before the connection takes any error for no answer, so
        // a history busy then passes it unread; a newer shape read here is
        // as much the newer spend-watch's, and is left as it is all the same.
        if let Some(shape) = schema.filter(|shape| *shape > SCHEMA) {
            return Err(kept_by_newer(path, shape));
        }
        if let Some(history) = history {
            if schema == Some(SCHEMA) {
                history.index_sessions(wait_at(path))?;
                return Ok(Opened::Read(history));
            }
            if let Some(from) = schema.filter(|from| (1..SCHEMA).contains(from))
                && holds
            {
                history.upgrade(from)?;
                history.index_sessions(wait_at(path))?;
                return Ok(Opened::Read(history));
            }
            // Closed before it's set aside, or brought up by the holder, so
            // its last close folds the write-ahead log into the file that's
            // moved.
            drop(history);
        }
        Ok(Opened::Unread { schema, existing })
    }

    /// A history built at `path`, with what was there set aside first.
    fn built(path: &Path, schema: Option<i64>, existing: bool) -> Result<History, String> {
        if existing {
            let aside = History::aside(path, schema.unwrap_or(0));
            set_aside(path, &aside, move_new)?;
        }
        let history = History::connect(path)?;
        history.db.execute_batch(TABLES).map_err(sql)?;
        history
            .db
            .execute(
                "INSERT INTO meta VALUES ('schema', ?1)",
                [SCHEMA.to_string()],
            )
            .map_err(sql)?;
        Ok(history)
    }

    /// The shape this history says it has, or none when it says none or
    /// says it in a way that doesn't read. Only a history that doesn't read
    /// is taken as having none; any other failure fails the open, named,
    /// since SQLite's words alone don't say which read it was, by `kept`.
    fn shaped(&self, path: &Path) -> Result<Option<i64>, String> {
        let read = self
            .db
            .query_row("SELECT value FROM meta WHERE key = 'schema'", [], |row| {
                row.get::<_, String>(0)
            })
            .optional();
        match read {
            Ok(value) => Ok(value.and_then(|value| value.parse().ok())),
            Err(error) if unreadable(&error) => Ok(None),
            Err(error) => Err(kept("read the shape of the history at", path, &error)),
        }
    }

    /// Indexes which session each log holds, in a history kept before the
    /// index was. Forgetting a log asks whether another holds its session,
    /// and without the index that read every row: 43.6 MB a log on a
    /// history of 39,486 logs on 25 November. It's no change of shape,
    /// since an older spend-watch reads the history the same with it, so
    /// it's made where it's missing rather than as a step.
    ///
    /// A history that has it opens without a write: SQLite makes nothing
    /// for an index that's there, which was measured beside a writer
    /// holding the history. One that's missing it needs a write, and
    /// that's tried without waiting: every pi session's reader opens the
    /// history, and one waiting the database's ten seconds on a writer
    /// would hold up its answer, or the watch's start, for an index the
    /// next open makes. One a writer holds is gone on from unsaid, since
    /// without it the history still reads the same, only slower to forget
    /// a log, and a reader asked for JSON keeps its stderr for the error
    /// alone. Any other failure is the open's, as it was before the try
    /// went without waiting, so one that would recur at every open, never
    /// making the index, is said rather than gone on from each time. The
    /// connection is left waiting `wait` on a writer, as it was opened.
    fn index_sessions(&self, wait: Duration) -> Result<(), String> {
        self.db.busy_timeout(Duration::ZERO).map_err(sql)?;
        let made = self
            .db
            .execute_batch("CREATE INDEX IF NOT EXISTS files_session ON files (session);");
        self.db.busy_timeout(wait).map_err(sql)?;
        match made {
            // Left for the next open, which makes it once no writer holds it.
            Err(error) if held(&error) => Ok(()),
            // Named, since the open's error is all a reader sees, and
            // SQLite's words alone don't say it was the index that failed.
            made => made.map_err(|error| format!("couldn't make the sessions index: {error}")),
        }
    }

    /// The shape of the history at `path`, when a newer spend-watch keeps
    /// it, read without writing anything.
    pub fn newer(path: &Path) -> Option<i64> {
        History::shape(path).filter(|shape| *shape > SCHEMA)
    }

    /// The shape of the history at `path`, when opening it would bring it
    /// up to this one's first, read without writing anything. On a large
    /// history that takes minutes and holds it throughout.
    pub fn older(path: &Path) -> Option<i64> {
        History::shape(path).filter(|shape| (1..SCHEMA).contains(shape))
    }

    fn shape(path: &Path) -> Option<i64> {
        History::looking(path)?
            .query_row("SELECT value FROM meta WHERE key = 'schema'", [], |row| {
                row.get::<_, String>(0)
            })
            .ok()?
            .parse()
            .ok()
    }

    /// A connection that only reads the history at `path`, waiting on
    /// a writer as long as any connection to it does, or none where it
    /// can't be made: a history that isn't there has no shape to read.
    fn looking(path: &Path) -> Option<Connection> {
        let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
        let db = Connection::open_with_flags(path, flags).ok()?;
        db.busy_timeout(wait_at(path)).ok()?;
        Some(db)
    }

    /// Where a history of `shape` is set aside: a name nothing holds yet,
    /// for the history or either file beside it, a dangling link included,
    /// since one set aside before may be all that's left of its bill, and a
    /// move into a name half held would fail the open.
    fn aside(path: &Path, shape: i64) -> std::path::PathBuf {
        let named = |count: u32| {
            let tail = if count == 1 {
                String::new()
            } else {
                format!(".{count}")
            };
            path.with_extension(format!("db.schema-{shape}{tail}"))
        };
        (1..=u32::MAX)
            .map(named)
            .find(|aside| {
                kept_in(aside)
                    .iter()
                    .all(|file| file.symlink_metadata().is_err())
            })
            .expect("a free name")
    }

    /// Brings a history of an older shape up to this one, all at once or
    /// not at all.
    fn upgrade(&self, from: i64) -> Result<(), String> {
        let first = usize::try_from(from - 1)
            .map_err(|_| format!("the history's shape {from} has no upgrade"))?;
        let steps: String = UPGRADES[first..].concat();
        on_disk(&self.db, || {
            self.db
                .execute_batch(&format!(
                    "BEGIN IMMEDIATE; {steps} UPDATE meta SET value = '{SCHEMA}' \
                     WHERE key = 'schema'; COMMIT;"
                ))
                .map_err(|error| {
                    let _ = self.db.execute_batch("ROLLBACK;");
                    format!("the history couldn't be brought up to date: {error}")
                })
        })
    }

    /// An empty history in memory, for tests.
    pub fn memory() -> History {
        let db = Connection::open_in_memory().expect("an in-memory database");
        db.execute_batch(TABLES).expect("the schema");
        History { db }
    }

    /// How many rows this history's connection has written since it
    /// opened, for tests of what a store leaves unwritten. A row replaced
    /// counts once.
    #[cfg(test)]
    pub fn written(&self) -> i64 {
        self.db
            .query_row("SELECT total_changes()", [], |row| row.get(0))
            .expect("the count of rows written")
    }

    fn connect(path: &Path) -> Result<History, String> {
        History::connected(path, true).map_err(sql)
    }

    /// A connection to the history at `path`, with SQLite's own error for
    /// one that can't be made, so the open can tell a file that doesn't
    /// read from one it can't reach for now. It makes the file only where
    /// it may `create` it.
    fn connected(path: &Path, create: bool) -> Result<History, rusqlite::Error> {
        let flags = if create {
            OpenFlags::default()
        } else {
            OpenFlags::default() - OpenFlags::SQLITE_OPEN_CREATE
        };
        let db = Connection::open_with_flags(path, flags)?;
        db.busy_timeout(wait_at(path))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "journal_size_limit", WAL_LIMIT)?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        // A pass's picture sorts and groups more turns than SQLite keeps in
        // memory, and by default it spills them to files in the temporary
        // folder: four of them, about 62 MB, every pass. Writeback reaches
        // them before they're deleted, so on a busy day the watch wrote
        // about 200 GB to the disk, ahead of Joel's own saves in its queue.
        // In memory they cost about that much RAM for the length of a pass.
        db.pragma_update(None, "temp_store", "MEMORY")?;
        // Without the table, the schema reads as none.
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        )?;
        Ok(History { db })
    }

    pub fn meta(&self, key: &str) -> Option<String> {
        self.db
            .query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()
            .ok()
            .flatten()
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<(), String> {
        self.db
            .execute(
                "INSERT OR REPLACE INTO meta VALUES (?1, ?2)",
                params![key, value],
            )
            .map(|_| ())
            .map_err(sql)
    }

    /// Begins a transaction, first rolling back one an earlier error left
    /// open, so one failure can't wedge every write after it.
    pub fn begin(&self) -> Result<(), String> {
        if !self.db.is_autocommit() {
            self.db.execute_batch("ROLLBACK").map_err(sql)?;
        }
        self.db.execute_batch("BEGIN").map_err(sql)
    }

    /// Runs what's given in one transaction: all of it kept, or none.
    pub fn within<T>(&self, work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        self.begin()?;
        match work() {
            Ok(done) => {
                self.commit()?;
                Ok(done)
            }
            Err(error) => {
                let _ = self.db.execute_batch("ROLLBACK");
                Err(error)
            }
        }
    }

    pub fn commit(&self) -> Result<(), String> {
        self.db.execute_batch("COMMIT").map_err(sql)
    }

    /// Where reading a log stopped, and what it carried, if it's the same
    /// file as before: a log replaced under the same name starts over.
    pub fn file(&self, path: &str, identity: &str) -> Option<(u64, String)> {
        // A row kept before 25 November says `device:inode`; only its inode
        // is held against the log's, so a history that moved to the inode
        // alone reads none of its logs again for it.
        self.db
            .query_row(
                "SELECT offset, carry FROM files
                 WHERE path = ?1 AND substr(identity, instr(identity, ':') + 1) = ?2",
                params![path, identity],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .ok()
            .flatten()
            // Only offsets from `set_file` are kept, and none is below zero.
            .and_then(|(offset, carry)| Some((u64::try_from(offset).ok()?, carry)))
    }

    /// Forgets a log, for one replaced or read again from its start. A
    /// session's only log takes its turns with it, so what the log no
    /// longer says is no longer counted. One of several keeps them, since
    /// which log said what isn't kept: reading it again from its start
    /// counts only turns not held already, and the turn first read stays.
    /// A log gone from disk still counts as one of them: what it said was
    /// spent, and the history is the only record left of it, so clearing
    /// old logs away never lowers what was counted.
    pub fn forget_file(&self, path: &str) -> Result<(), String> {
        let forget = self.db.unchecked_transaction().map_err(sql)?;
        let session: Option<String> = forget
            .query_row("SELECT session FROM files WHERE path = ?1", [path], |row| {
                row.get(0)
            })
            .optional()
            .map_err(sql)?
            .flatten();
        if let Some(session) = session {
            let others: bool = forget
                .query_row(OTHERS_HOLD_SESSION, params![session, path], |row| {
                    row.get(0)
                })
                .map_err(sql)?;
            if !others {
                owed(&forget, &session, path)?;
                for table in ["turns", "refusals", "unresolved"] {
                    forget
                        .execute(
                            &format!("DELETE FROM {table} WHERE session = ?1"),
                            [&session],
                        )
                        .map_err(sql)?;
                }
            }
        }
        forget
            .execute("DELETE FROM files WHERE path = ?1", [path])
            .map_err(sql)?;
        forget.commit().map_err(sql)
    }

    /// Whether turns of a session from no later than `until` are counted
    /// under it, as a parent's are once its log is read up to a fork.
    pub fn holds_turns(&self, id: &str, until: f64) -> bool {
        self.db
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM turns WHERE session = ?1 AND at <= ?2)",
                rusqlite::params![id, until],
                |row| row.get(0),
            )
            .unwrap_or(false)
    }

    /// When a session of this machine's began, as its log here says, or
    /// none for a session that isn't this machine's.
    pub fn this_machines_start(&self, id: &str) -> Option<f64> {
        self.db
            .query_row(
                "SELECT started FROM sessions WHERE id = ?1 AND machine IS NULL",
                [id],
                |row| row.get(0),
            )
            .ok()
    }

    /// Where each log read for a session lies, this machine's own and
    /// brought ones alike; none where they can't be read.
    pub fn logs_of(&self, id: &str) -> Vec<String> {
        let Ok(mut held) = self.db.prepare("SELECT path FROM files WHERE session = ?1") else {
            return Vec::new();
        };
        held.query_map([id], |row| row.get(0))
            .map(|paths| paths.flatten().collect())
            .unwrap_or_default()
    }

    /// Forgets what a session was counted for before `until`, for a copy
    /// pi carried it into that was read whole before its parent was
    /// known: those turns are its parent's, counted under the parent.
    pub fn forget_copied(&self, session: &str, until: f64) -> Result<(), String> {
        let forget = self.db.unchecked_transaction().map_err(sql)?;
        for table in ["turns", "refusals", "unresolved"] {
            forget
                .execute(
                    &format!("DELETE FROM {table} WHERE session = ?1 AND at < ?2"),
                    params![session, until],
                )
                .map_err(sql)?;
        }
        forget.commit().map_err(sql)
    }

    pub fn set_file(
        &self,
        path: &str,
        identity: &str,
        offset: u64,
        carry: &str,
        session: Option<&str>,
    ) -> Result<(), String> {
        // No file is longer than an i64 can count, so this always fits.
        let offset = i64::try_from(offset)
            .map_err(|_| format!("{path} is read past where an offset can be kept"))?;
        self.db
            .execute(
                "INSERT OR REPLACE INTO files VALUES (?1, ?2, ?3, ?4, ?5)",
                params![path, identity, offset, carry, session],
            )
            .map(|_| ())
            .map_err(sql)
    }

    pub fn add_event(&self, event: &crate::logs::Event) -> Result<(), String> {
        use crate::logs::Event;
        match event {
            Event::Session {
                id,
                cwd,
                at,
                kind,
                machine,
            } => {
                // A log read again keeps the name its session was given. A
                // session once read from a log here stays this machine's, as
                // it was here first, and what a brought log says of it
                // changes nothing. One only elsewhere is the machine's whose
                // log was read from its start last, so a machine renamed, or
                // its logs brought somewhere new, takes its sessions along.
                self.db
                    .execute(
                        "INSERT INTO sessions VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6)
                         ON CONFLICT (id) DO UPDATE SET cwd = excluded.cwd,
                             repo = excluded.repo, started = excluded.started,
                             kind = excluded.kind, machine = excluded.machine
                         WHERE sessions.machine IS NOT NULL OR excluded.machine IS NULL",
                        params![id, cwd, crate::logs::repo_of(cwd), at, kind, machine],
                    )
                    .map_err(sql)?;
            }
            Event::Named { session, name } => {
                self.db
                    .execute(
                        "UPDATE sessions SET name = ?2 WHERE id = ?1",
                        params![session, name],
                    )
                    .map_err(sql)?;
            }
            Event::Turn(turn) => {
                // A turn its session let go is passed over by the
                // history itself, as one held already is (`aged`).
                self.db
                    .execute(
                        "INSERT OR IGNORE INTO turns VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9,
                         ?10, ?11,
                         ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
                        params![
                            turn.session,
                            turn.at,
                            crate::time::hour_of(turn.at),
                            turn.model,
                            turn.provider,
                            turn.kind.name(),
                            turn.quest,
                            turn.tokens.input,
                            turn.tokens.output,
                            turn.tokens.cache_read,
                            turn.tokens.cache_write,
                            turn.tokens.cache_write_long,
                            turn.cost.total,
                            turn.cost.cache_write,
                            turn.cost.output,
                            turn.gap,
                            turn.rebuilt,
                            turn.rebuilt_cost,
                            turn.cause.as_ref().map(crate::logs::Cause::name),
                            turn.budget,
                        ],
                    )
                    .map_err(sql)?;
            }
            Event::Refusal {
                session,
                at,
                model,
                said,
            } => {
                self.db
                    .execute(
                        "INSERT OR IGNORE INTO refusals VALUES (?1, ?2, ?3, ?4)",
                        params![session, at, model, said],
                    )
                    .map_err(sql)?;
            }
            Event::Unresolved {
                session,
                at,
                budget,
                missing,
            } => {
                self.db
                    .execute(
                        "INSERT OR IGNORE INTO unresolved VALUES (?1, ?2, ?3, ?4)",
                        params![session, at, budget, missing],
                    )
                    .map_err(sql)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_history_sorts_in_memory() {
        let dir = tempfile::tempdir().unwrap();
        let history = History::open(&dir.path().join("history.db")).unwrap();
        let store: i64 = history
            .db
            .pragma_query_value(None, "temp_store", |row| row.get(0))
            .unwrap();
        // 2 is MEMORY.
        assert_eq!(store, 2);
    }

    #[test]
    fn on_disk_sorts_through_files_and_then_in_memory_again() {
        let history = History::memory();
        let store = || -> i64 {
            history
                .db
                .pragma_query_value(None, "temp_store", |row| row.get(0))
                .unwrap()
        };
        // 1 is FILE and 2 is MEMORY.
        assert_eq!(
            on_disk(&history.db, || Ok(store())),
            Ok(1),
            "a step sorted other than through files"
        );
        assert_eq!(store(), 2, "the passes after a step sort through files");
        let failed: Result<(), String> = on_disk(&history.db, || Err("it failed".into()));
        assert_eq!(
            failed,
            Err("it failed".into()),
            "a failed step said something else"
        );
        assert_eq!(
            store(),
            2,
            "the passes after a failed step sort through files"
        );
    }

    #[test]
    fn the_log_shrinks_back_once_a_large_write_is_checkpointed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let history = History::open(&path).unwrap();
        let large = 2 * WAL_LIMIT;
        history
            .db
            .execute_batch(&format!(
                "CREATE TABLE big (b BLOB); INSERT INTO big VALUES (zeroblob({large}));"
            ))
            .unwrap();
        let log = dir.path().join("history.db-wal");
        let size = |limit: i64| u64::try_from(limit).unwrap();
        let grown = fs::metadata(&log).unwrap().len();
        assert!(
            grown > size(large),
            "the log held {grown} bytes after a large write"
        );
        history
            .db
            .query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |_| Ok(()))
            .unwrap();
        history.set_meta("after", "a small write").unwrap();
        let shrunk = fs::metadata(&log).unwrap().len();
        assert!(
            shrunk <= size(WAL_LIMIT),
            "the log kept {shrunk} bytes after its checkpoint, past its limit"
        );
    }

    #[test]
    fn an_older_shape_is_set_aside_and_built_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let history = History::open(&path).unwrap();
            history.set_meta("schema", "0").unwrap();
            history.set_meta("kept", "yes").unwrap();
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        assert_eq!(history.meta("kept"), None);
        assert!(
            dir.path().join("history.db.schema-0").exists(),
            "a history of a shape too old wasn't set aside"
        );
    }

    // A machine booted into an older system runs an older watch on the
    // history a newer one kept, whose feeds won't say their bill again.
    #[test]
    fn a_newer_shape_is_left_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let newer = (SCHEMA + 1).to_string();
        {
            let history = History::open(&path).unwrap();
            history.set_meta("schema", &newer).unwrap();
            history.set_meta("kept", "yes").unwrap();
        }
        let before = std::fs::read(&path).unwrap();
        assert_eq!(History::newer(&path), Some(SCHEMA + 1));
        let refused = History::open(&path).err().unwrap();
        assert!(refused.contains("a newer spend-watch"), "{refused}");
        assert_eq!(std::fs::read(&path).unwrap(), before);
        // SQLite's own files beside it are the history's, not a copy.
        let names: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| !name.starts_with("history.db") || name.contains("schema"))
            .collect();
        assert_eq!(names, Vec::<String>::new());
        let db = Connection::open(&path).unwrap();
        let kept: String = db
            .query_row("SELECT value FROM meta WHERE key = 'kept'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(kept, "yes");
    }

    #[test]
    fn a_history_kept_before_its_logs_sessions_were_indexed_gains_the_index() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        History::open(&path)
            .unwrap()
            .db
            .execute_batch("DROP INDEX files_session;")
            .unwrap();
        let history = History::open(&path).unwrap();
        let plan: Vec<String> = history
            .db
            .prepare(&format!("EXPLAIN QUERY PLAN {OTHERS_HOLD_SESSION}"))
            .unwrap()
            .query_map(params!["teal", "ochre"], |row| row.get(3))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(
            plan.iter().any(|step| step.contains("files_session")),
            "forgetting a log still reads every log's row to learn whether another holds its \
             session: {plan:?}"
        );
    }

    // A history missing its index opens beside a writer at once, without
    // it, rather than waiting the database's ten seconds to make it and
    // failing, as a reader did at a switch; the next open makes it.
    #[test]
    fn a_history_without_its_index_opens_beside_a_writer_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        History::open(&path)
            .unwrap()
            .db
            .execute_batch("DROP INDEX files_session;")
            .unwrap();
        let writer = Connection::open(&path).unwrap();
        writer.execute_batch("BEGIN IMMEDIATE;").unwrap();
        let began = std::time::Instant::now();
        let opened = History::open(&path);
        assert!(
            opened.is_ok(),
            "a reader couldn't open the history beside a writer: {:?}",
            opened.err()
        );
        // Bounded by what waiting on the writer would take, so a busy
        // machine's slow open isn't taken for it.
        assert!(
            began.elapsed() < WAIT,
            "a reader waited on the writer to make the index"
        );
        let opened = opened.unwrap();
        let waits: u64 = opened
            .db
            .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
            .unwrap();
        assert_eq!(
            Duration::from_millis(waits),
            WAIT,
            "the open didn't put back its wait on a writer after trying the index"
        );
        // A guard on the test itself rather than the open: no connection
        // could make the index past the writer, so this holds whatever
        // the open does, and only says the writer really held it.
        assert!(
            !indexed(&opened),
            "the index was made beside the writer, so the writer didn't hold the history"
        );
        writer.execute_batch("COMMIT;").unwrap();
        assert!(
            indexed(&History::open(&path).unwrap()),
            "the open after the writer let go didn't make the index"
        );
    }

    // Only a writer holding the history leaves the index for the next
    // open: a failure that would recur at every open is the open's, so it's
    // said rather than gone on from with the index never made.
    #[test]
    fn an_index_that_cant_be_made_fails_the_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        History::open(&path)
            .unwrap()
            .db
            .execute_batch("DROP INDEX files_session; DROP TABLE files;")
            .unwrap();
        let opened = History::open(&path);
        assert!(
            opened
                .as_ref()
                .is_err_and(|why| why.contains("sessions index") && why.contains("no such table")),
            "an index that can't be made was gone on from: {:?}",
            opened.err()
        );
    }

    // A test that says its history waits long is held to that wait by
    // each connection made to it, the look at its shape first, which is
    // the first a command makes: a wait that missed one would leave such
    // a test bounded by ten seconds it believes are two minutes. No
    // other history waits so.
    #[test]
    fn a_history_said_to_wait_long_is_opened_waiting_so() {
        let dir = tempfile::tempdir().unwrap();
        let (long, plain) = (dir.path().join("long.db"), dir.path().join("plain.db"));
        waits_long(&long, Duration::from_secs(77));
        let waits = |db: &Connection| {
            let wait = db.query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0));
            u128::try_from(wait.unwrap()).expect("a wait of no less than nothing")
        };
        let opened = History::open(&long).unwrap();
        let beside = History::open_taking(&long, || Ok(None::<()>)).unwrap();
        let looking = History::looking(&long).expect("a look at the history's shape");
        assert_eq!(
            (waits(&opened.db), waits(&beside.db), waits(&looking)),
            (77_000, 77_000, 77_000),
            "a history said to wait 77 s was opened or looked at waiting otherwise"
        );
        let plainly = waits(&History::open(&plain).unwrap().db);
        assert!(
            plainly == WAIT.as_millis() && plainly != 77_000,
            "a history no test spoke of waits {plainly} ms: other than as every history does, \
             or as the one said to wait long"
        );
    }

    // Most of these can't be made in a test, so their codes are built: only
    // a file that isn't a database or is damaged reads as unreadable, and
    // only a writer holding the history is left to the next open.
    #[test]
    fn only_a_history_that_doesnt_read_is_unreadable() {
        let failed = |code| rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None);
        for code in [rusqlite::ffi::SQLITE_CORRUPT, rusqlite::ffi::SQLITE_NOTADB] {
            assert!(
                unreadable(&failed(code)),
                "a history that doesn't read, code {code}, would be kept"
            );
        }
        for code in [
            rusqlite::ffi::SQLITE_BUSY,
            rusqlite::ffi::SQLITE_LOCKED,
            rusqlite::ffi::SQLITE_IOERR,
            rusqlite::ffi::SQLITE_NOMEM,
            rusqlite::ffi::SQLITE_PROTOCOL,
            rusqlite::ffi::SQLITE_CANTOPEN,
        ] {
            assert!(
                !unreadable(&failed(code)),
                "code {code}, which says nothing of the history, would set it aside"
            );
        }
        assert!(
            held(&failed(rusqlite::ffi::SQLITE_BUSY)),
            "a writer holding the history wasn't taken as held"
        );
        assert!(
            !held(&failed(rusqlite::ffi::SQLITE_LOCKED)),
            "a locked index would be left unsaid for an open that meets it again"
        );
    }

    // The open's own guard, not just its classifier: a schema read failing
    // with an error that isn't SQLite's word for damage, here a view over a
    // table that's gone, fails the open and leaves the history where it is.
    #[test]
    fn a_shape_that_fails_to_read_keeps_the_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let history = History::open(&path).unwrap();
            history
                .db
                .execute_batch(
                    "DROP TABLE meta; CREATE TABLE gone (key TEXT, value TEXT); \
                     CREATE VIEW meta AS SELECT key, value FROM gone; DROP TABLE gone; \
                     CREATE TABLE only_kept (x);",
                )
                .unwrap();
        }
        let opened = History::open(&path);
        let why = opened.as_ref().err().cloned().unwrap_or_default();
        assert!(
            why.contains("couldn't read the shape of the history") && why.contains("gone"),
            "a shape that failed to read didn't fail the open, named: {why:?}"
        );
        assert!(
            why.contains(&path.display().to_string()) && why.contains("aside"),
            "a shape that fails at every open didn't say where the history is and \
             the step out: {why:?}"
        );
        assert!(
            !dir.path().join("history.db.schema-0").exists(),
            "a history whose shape failed to read was set aside"
        );
        // Only the kept history has this table: one built again doesn't.
        let kept = Connection::open(&path).unwrap();
        let tables: i64 = kept
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'only_kept'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(tables, 1, "the history was built again rather than kept");
    }

    // A schema that doesn't parse fails as the connection first reads it,
    // as damage, the same as one a newer SQLite wrote reads to an older
    // one, so it's kept as it is and named, where setting it aside would
    // lose a newer system's bill to a rollback.
    #[test]
    fn a_schema_that_doesnt_parse_as_it_connects_keeps_the_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        drop(History::open(&path).unwrap());
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch(
                "PRAGMA writable_schema = ON; \
                 UPDATE sqlite_master SET sql = 'a newer shape' WHERE name = 'files'; \
                 PRAGMA writable_schema = OFF;",
            )
            .unwrap();
        }
        let before = fs::read(&path).unwrap();
        let opened = History::open(&path);
        let why = opened.as_ref().err().cloned().unwrap_or_default();
        assert!(
            opened.is_err(),
            "a schema that doesn't parse opened rather than kept the history"
        );
        assert!(
            why.contains(&path.display().to_string()) && why.contains("aside"),
            "a history kept at every open didn't say where it is and the step out: {why:?}"
        );
        assert!(
            !dir.path().join("history.db.schema-0").exists(),
            "a schema that didn't parse as it connected was set aside"
        );
        assert_eq!(
            fs::read(&path).unwrap(),
            before,
            "a history whose schema didn't parse wasn't left as it was"
        );
    }

    // A writer holding the history is waited out, and a lock is a clash
    // inside one connection that no move mends, so their words say where
    // the history is but never to move it; any other failure names the
    // step out.
    #[test]
    fn a_busy_or_locked_history_is_never_told_to_be_moved() {
        let path = Path::new("/kept/history.db");
        let failed = |code| rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None);
        for code in [rusqlite::ffi::SQLITE_BUSY, rusqlite::ffi::SQLITE_LOCKED] {
            let why = kept("open the history at", path, &failed(code));
            assert!(
                why.contains("/kept/history.db") && !why.contains("aside"),
                "a busy or locked history, code {code}, was told to be moved: {why}"
            );
        }
        // SQLite's own words for a busy history, which the daemon waits on.
        let busy = rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
            Some("database is locked".to_owned()),
        );
        let why = kept("open the history at", path, &busy);
        assert!(
            crate::daemon::busy(&why),
            "a busy history, named, wasn't tried again: {why}"
        );
        let why = kept(
            "open the history at",
            path,
            &failed(rusqlite::ffi::SQLITE_IOERR),
        );
        assert!(
            why.contains("/kept/history.db") && why.contains("-wal and -shm aside"),
            "a failure that may come at every start didn't name the step out: {why}"
        );
    }

    // A file that isn't a database fails as the connection first reads it,
    // before any shape is read, and is set aside all the same.
    #[test]
    fn a_file_that_isnt_a_database_is_set_aside_and_built_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let words = "not a database, though it sits where the history goes".repeat(100);
        fs::write(&path, &words).unwrap();
        let history = History::open(&path);
        let why = history.as_ref().err().cloned().unwrap_or_default();
        assert!(
            history.is_ok(),
            "a file that isn't a database failed the open: {why:?}"
        );
        assert_eq!(
            history.unwrap().meta("schema"),
            Some(SCHEMA.to_string()),
            "the history wasn't built again at this shape"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("history.db.schema-0")).unwrap_or_default(),
            words,
            "the file that isn't a database wasn't set aside as it was"
        );
    }

    // A reader beside the lock's holder leaves a history that doesn't read
    // as it is, since only one may set it aside, and says so.
    #[test]
    fn a_reader_without_the_lock_leaves_a_damaged_history_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let words = "not a database, though it sits where the history goes".repeat(100);
        fs::write(&path, &words).unwrap();
        let why = History::open_taking(&path, || Ok::<Option<()>, String>(None))
            .err()
            .unwrap_or_default();
        assert!(
            why.contains(ONLY_THE_HOLDER) && why.contains(&path.display().to_string()),
            "a reader without the lock didn't say why it left the history: {why:?}"
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            words,
            "the history moved"
        );
        assert!(
            !dir.path().join("history.db.schema-0").exists(),
            "a reader without the lock set the history aside"
        );
    }

    // One that takes the lock sets it aside and builds it, as the holder
    // would.
    #[test]
    fn a_reader_that_takes_the_lock_builds_the_history_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let words = "not a database, though it sits where the history goes".repeat(100);
        fs::write(&path, &words).unwrap();
        let history = History::open_taking(&path, || Ok::<_, String>(Some(()))).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        assert_eq!(
            fs::read_to_string(dir.path().join("history.db.schema-0")).unwrap(),
            words,
            "the history wasn't set aside as it was"
        );
    }

    // Nor does a reader build a history that isn't there, which would race
    // the holder's own build, and it leaves no file behind.
    #[test]
    fn a_reader_without_the_lock_builds_no_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let why = History::open_taking(&path, || Ok::<Option<()>, String>(None))
            .err()
            .unwrap_or_default();
        assert!(
            why.contains(ONLY_THE_HOLDER),
            "not refused for the lock: {why:?}"
        );
        assert!(!path.exists(), "a reader without the lock made a history");
    }

    // A lock that can't be taken at all, as in a state folder that can't
    // be made, is its own error, not one another holder ends.
    #[test]
    fn a_lock_that_cant_be_taken_says_its_own_why() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let why = History::open_taking(&path, || Err::<Option<()>, _>("no folder".into()))
            .err()
            .unwrap_or_default();
        assert_eq!(why, "no folder");
    }

    // An older shape is brought up only by the lock's holder, since the
    // step writes the whole history, so a reader without it leaves it be.
    #[test]
    fn a_reader_without_the_lock_brings_no_older_shape_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch(&TABLES.replace(moves!(), "")).unwrap();
            db.execute_batch("INSERT INTO meta VALUES ('schema', '11');")
                .unwrap();
        }
        let why = History::open_taking(&path, || Ok::<Option<()>, String>(None))
            .err()
            .unwrap_or_default();
        assert!(
            why.contains(ONLY_THE_HOLDER),
            "not refused for the lock: {why:?}"
        );
        assert_eq!(History::older(&path), Some(11), "the shape was brought up");
    }

    // The lock is held until the history is built, not let go as it's
    // taken.
    #[test]
    fn the_lock_is_held_until_the_history_is_built() {
        // Records the history's shape as the lock goes, which is none
        // when it went before the build.
        struct Guard(
            std::path::PathBuf,
            std::rc::Rc<std::cell::Cell<Option<i64>>>,
        );
        impl Drop for Guard {
            fn drop(&mut self) {
                self.1.set(History::shape(&self.0));
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let shape_as_let_go = std::rc::Rc::new(std::cell::Cell::new(None));
        let history = History::open_taking(&path, || {
            Ok::<_, String>(Some(Guard(path.clone(), shape_as_let_go.clone())))
        })
        .unwrap();
        assert_eq!(
            shape_as_let_go.get(),
            Some(SCHEMA),
            "the lock went before the history was built"
        );
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
    }

    // A history that reads is opened without the lock, as every pi
    // session's reader opens it beside the watch.
    #[test]
    fn a_history_that_reads_is_opened_without_the_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        drop(History::open(&path).unwrap());
        let history = History::open_taking(&path, || -> Result<Option<()>, String> {
            panic!("the lock was asked for a history that reads")
        });
        assert!(history.is_ok(), "a history that reads wasn't opened");
    }

    // A shape that reads as damaged once connected, here the meta table's
    // own page overwritten, is a history that doesn't read, so it's set
    // aside and built again rather than failing every open.
    #[test]
    fn a_shape_that_reads_as_damaged_is_set_aside_and_built_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let (root, size): (i64, i64) = {
            let history = History::open(&path).unwrap();
            let root = history
                .db
                .query_row(
                    "SELECT rootpage FROM sqlite_master WHERE name = 'meta'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            let size = history
                .db
                .query_row("PRAGMA page_size", [], |row| row.get(0))
                .unwrap();
            (root, size)
        };
        let mut bytes = fs::read(&path).unwrap();
        let start = usize::try_from((root - 1) * size).unwrap();
        let end = start + usize::try_from(size).unwrap();
        bytes[start..end].fill(0xff);
        fs::write(&path, &bytes).unwrap();
        let history = History::open(&path);
        let why = history.as_ref().err().cloned().unwrap_or_default();
        assert!(
            history.is_ok(),
            "a shape that read as damaged failed the open: {why:?}"
        );
        assert_eq!(
            history.unwrap().meta("schema"),
            Some(SCHEMA.to_string()),
            "the history wasn't built again at this shape"
        );
        assert_eq!(
            fs::read(dir.path().join("history.db.schema-0")).unwrap_or_default(),
            bytes,
            "the damaged history wasn't set aside as it was"
        );
    }

    type Kept = std::path::PathBuf;

    /// A folder holding a history, its log and its index, each with its
    /// own words, and where a set-aside of it goes: the folder, the
    /// history, its log, its index and the set-aside, in that order.
    fn a_history_with_its_log() -> (tempfile::TempDir, Kept, Kept, Kept, Kept) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let wal = dir.path().join("history.db-wal");
        let shm = dir.path().join("history.db-shm");
        let aside = dir.path().join("history.db.schema-0");
        fs::write(&path, "kept").unwrap();
        fs::write(&wal, "its log").unwrap();
        fs::write(&shm, "its index").unwrap();
        (dir, path, wal, shm, aside)
    }

    // A move that fails partway puts back what it moved, so the history is
    // whole where it was and the next open meets the same failure.
    #[test]
    fn a_set_aside_that_fails_partway_puts_back_what_it_moved() {
        let (dir, path, wal, shm, aside) = a_history_with_its_log();
        let why = set_aside(&path, &aside, |from, to| {
            if from == shm {
                Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
            } else {
                move_new(from, to)
            }
        })
        .expect_err("a move that failed partway was taken as done");
        assert!(
            why.contains(&shm.display().to_string()) && why.contains("schema-0-shm"),
            "the failed move didn't say what stayed and where it was going: {why}"
        );
        assert!(
            !dir.path().join("history.db.schema-0-wal").exists(),
            "the log moved before the failure wasn't put back"
        );
        assert_eq!(fs::read_to_string(&shm).unwrap(), "its index");
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "kept",
            "the history wasn't put back"
        );
        assert_eq!(
            fs::read_to_string(&wal).unwrap(),
            "its log",
            "its log was moved"
        );
        assert!(!aside.exists(), "the history was left set aside");
    }

    // Where the filesystem can't refuse to replace, a move still never
    // replaces, and one whose file is gone says so ahead of one in its way,
    // so a set-aside another opener made reads as made.
    #[test]
    fn a_looked_move_says_gone_first_and_never_replaces() {
        let dir = tempfile::tempdir().unwrap();
        let from = dir.path().join("history.db");
        let to = dir.path().join("history.db.schema-0");
        fs::write(&to, "set aside before").unwrap();
        let gone = move_looked(&from, &to).expect_err("a move with nothing to move was made");
        assert_eq!(
            gone.kind(),
            std::io::ErrorKind::NotFound,
            "a gone file was said as {gone}"
        );
        fs::write(&from, "kept").unwrap();
        let blocked = move_looked(&from, &to).expect_err("a move replaced a file");
        assert_eq!(
            blocked.kind(),
            std::io::ErrorKind::AlreadyExists,
            "a move in another's way was said as {blocked}"
        );
        assert_eq!(
            fs::read_to_string(&to).unwrap(),
            "set aside before",
            "a move replaced the file in its way"
        );
        fs::remove_file(&to).unwrap();
        move_looked(&from, &to).expect("a move with its way clear wasn't made");
        assert_eq!(
            fs::read_to_string(&to).unwrap(),
            "kept",
            "the move didn't carry the file"
        );
        assert!(!from.exists(), "the file moved stayed where it was");
    }

    // A dangling link in a move's way is refused as a file would be, by the
    // kernel's move and the looked one alike, and stays as it was.
    #[test]
    fn a_move_never_replaces_a_dangling_link() {
        let dir = tempfile::tempdir().unwrap();
        let from = dir.path().join("history.db");
        let to = dir.path().join("history.db.schema-0");
        fs::write(&from, "kept").unwrap();
        std::os::unix::fs::symlink(dir.path().join("gone"), &to).unwrap();
        for (way, moved) in [
            ("kernel", move_new(&from, &to)),
            ("looked", move_looked(&from, &to)),
        ] {
            let why = moved.expect_err("a move replaced a dangling link");
            assert_eq!(
                why.kind(),
                std::io::ErrorKind::AlreadyExists,
                "the {way} move said a link in its way as {why}"
            );
        }
        assert!(
            to.symlink_metadata()
                .is_ok_and(|link| link.file_type().is_symlink()),
            "the link in the way didn't stay"
        );
        assert_eq!(
            fs::read_to_string(&from).unwrap(),
            "kept",
            "the file to move didn't stay"
        );
    }

    // A put-back that finds another's history where it was keeps the one it
    // moved where it is, and says so, rather than replacing the other.
    #[test]
    fn a_put_back_never_replaces_a_history_built_since() {
        let (dir, path, wal, shm, aside) = a_history_with_its_log();
        let why = set_aside(&path, &aside, |from, to| {
            if from == shm {
                fs::write(&path, "another's new history").unwrap();
                Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
            } else {
                move_new(from, to)
            }
        })
        .expect_err("a move that failed partway was taken as done");
        assert!(
            why.contains(&format!(
                "so it's kept at {}, with what moved",
                aside.display()
            )),
            "a put-back that couldn't be made didn't say where the history is: {why}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "another's new history");
        assert_eq!(fs::read_to_string(&aside).unwrap(), "kept");
        assert!(
            !wal.exists(),
            "a log was put back beside a history another opener built"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("history.db.schema-0-wal")).unwrap(),
            "its log",
            "the log wasn't kept with the history set aside"
        );
    }

    // A history whose put-back is blocked before any log moved is said as
    // kept alone, never with what moved with it, as nothing did.
    #[test]
    fn a_history_kept_aside_before_its_log_moved_is_said_alone() {
        let (_dir, path, wal, _shm, aside) = a_history_with_its_log();
        let why = set_aside(&path, &aside, |from, to| match from {
            from if from == wal => {
                fs::write(&path, "another's new history").unwrap();
                Err(std::io::ErrorKind::PermissionDenied.into())
            }
            _ => move_new(from, to),
        })
        .expect_err("a move whose log couldn't follow was taken as done");
        assert!(
            why.contains(&format!(
                "so it's kept at {}, alone, as nothing moved with it",
                aside.display()
            )) && !why.contains("with what moved"),
            "a history set aside alone was said as kept with what moved with it: {why}"
        );
        assert_eq!(
            fs::read_to_string(&wal).unwrap(),
            "its log",
            "the log that never moved didn't stay where it was"
        );
    }

    // A log whose put-back is blocked is said as apart from its history,
    // which went back first, never as kept with it.
    #[test]
    fn a_log_kept_aside_is_said_apart_from_its_history() {
        let (dir, path, wal, shm, aside) = a_history_with_its_log();
        let why = set_aside(&path, &aside, |from, to| {
            if from == shm {
                fs::write(&wal, "another's log").unwrap();
                Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
            } else {
                move_new(from, to)
            }
        })
        .expect_err("a move that failed partway was taken as done");
        let aside_wal = dir.path().join("history.db.schema-0-wal");
        assert!(
            why.contains(&format!(
                "so it's kept at {}, apart from its history, which is back",
                aside_wal.display()
            )),
            "a log kept aside wasn't said as apart from its history: {why}"
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "kept",
            "the history wasn't put back"
        );
        assert_eq!(
            fs::read_to_string(&aside_wal).unwrap(),
            "its log",
            "the log wasn't kept where it was moved"
        );
    }

    // A dangling link holds its name as much as a file does, since a move
    // that never replaces is refused onto it, so it's never chosen.
    #[test]
    fn a_set_aside_name_is_free_of_a_dangling_link() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        std::os::unix::fs::symlink(
            dir.path().join("gone"),
            dir.path().join("history.db.schema-0"),
        )
        .unwrap();
        assert_eq!(
            History::aside(&path, 0),
            dir.path().join("history.db.schema-0.2"),
            "a name a dangling link holds was chosen"
        );
    }

    #[test]
    fn a_move_never_replaces_what_is_there() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        fs::write(&from, "moving").unwrap();
        fs::write(&to, "there").unwrap();
        let error = move_new(&from, &to).expect_err("a move replaced what was there");
        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&to).unwrap(), "there");
        assert_eq!(fs::read_to_string(&from).unwrap(), "moving");
        fs::remove_file(&to).unwrap();
        move_new(&from, &to).unwrap();
        assert!(!from.exists(), "a move left its old name");
        assert_eq!(fs::read_to_string(&to).unwrap(), "moving");
    }

    // The open's own guard: a history that doesn't read and can't be moved,
    // here in a folder this user can't write, fails the open, named, and
    // stays where it is rather than having a new one built beside it.
    #[test]
    fn a_history_that_wont_move_fails_the_open_and_stays() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let held = dir.path().join("held");
        fs::create_dir(&held).unwrap();
        let path = held.join("history.db");
        let words = "not a database, though it sits where the history goes".repeat(100);
        fs::write(&path, &words).unwrap();
        let mode = |bits| fs::set_permissions(&held, fs::Permissions::from_mode(bits)).unwrap();
        mode(0o555);
        // Where a folder's mode doesn't bind, as for root, nothing fails
        // to move, so the test fails saying so rather than passing unread.
        // That fails the package's build as root too, as a single-user Nix
        // with no build users would make it; every build here goes through
        // the daemon's build users, so the trade is taken for a test that
        // always runs where it builds.
        let probed = fs::write(held.join("probe"), "");
        if probed.is_ok() {
            mode(0o755);
        }
        assert!(
            probed.is_err(),
            "this user writes into a folder whose mode says it can't, so nothing here can \
             fail to move: run it as a user a folder's mode binds, which the builders are"
        );
        let opened = History::open(&path);
        mode(0o755);
        let why = opened.err().unwrap_or_default();
        assert!(
            why.contains("couldn't set") && why.contains(&path.display().to_string()),
            "a history that wouldn't move didn't fail the open, named: {why:?}"
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            words,
            "the history didn't stay"
        );
    }

    // Another opener set the history aside first, so the log beside where
    // it was may be the new history's own, and is left where it is.
    #[test]
    fn a_history_already_set_aside_moves_nothing_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        let wal = dir.path().join("history.db-wal");
        let aside = dir.path().join("history.db.schema-0");
        fs::write(&wal, "the new history's log").unwrap();
        set_aside(&path, &aside, move_new).unwrap();
        assert_eq!(
            fs::read_to_string(&wal).unwrap(),
            "the new history's log",
            "a log beside a history already gone was moved"
        );
        assert!(
            !dir.path().join("history.db.schema-0-wal").exists(),
            "a log was set aside with a history it may not be"
        );
    }

    // A log left from a set-aside whose history is gone still holds its
    // name, since a move onto it would be refused.
    #[test]
    fn a_set_aside_name_is_free_for_the_files_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        fs::write(dir.path().join("history.db.schema-0-wal"), "an older log").unwrap();
        assert_eq!(
            History::aside(&path, 0),
            dir.path().join("history.db.schema-0.2"),
            "a name whose -wal is taken was chosen"
        );
    }

    fn indexed(history: &History) -> bool {
        history
            .db
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'files_session')",
                [],
                |row| row.get(0),
            )
            .unwrap()
    }

    #[test]
    fn a_shape_this_one_reads_is_not_newer() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        assert_eq!(History::newer(&path), None);
        History::open(&path).unwrap();
        assert_eq!(History::newer(&path), None);
    }

    #[test]
    fn a_history_set_aside_never_replaces_one_set_aside_before() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        for kept in ["first", "second"] {
            let history = History::open(&path).unwrap();
            history.set_meta("schema", "0").unwrap();
            history.set_meta("kept", kept).unwrap();
        }
        History::open(&path).unwrap();
        let kept = |name: &str| {
            let db = Connection::open(dir.path().join(name)).unwrap();
            db.query_row("SELECT value FROM meta WHERE key = 'kept'", [], |row| {
                row.get::<_, String>(0)
            })
            .unwrap()
        };
        assert_eq!(kept("history.db.schema-0"), "first");
        assert_eq!(kept("history.db.schema-0.2"), "second");
    }

    // The first shape, as a machine has it: its caps gain the column a
    // reset is kept in, its sources the one for how long they've stood,
    // and its bill stays where it is.
    #[test]
    fn the_first_shape_is_brought_up_to_date_where_it_stands() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch(
                &sixth_shape()
                    .replace(hours!(), "")
                    .replace("\n    resets REAL,", "")
                    .replace("\n    since REAL,", "")
                    .replace(SESSIONS_5, "")
                    .replace(TURNS_6, ""),
            )
            .unwrap();
            db.execute_batch(
                "INSERT INTO meta VALUES ('schema', '1');
                 INSERT INTO health VALUES ('proxy', 'meter', 'fine', '', NULL, 1.0);
                 INSERT INTO caps VALUES ('proxy', 'weekly', 1.0, 'weekly cap', 15000, 168,
                     3948.29, 0.9, 4000, 'ok', NULL, 0);",
            )
            .unwrap();
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        let caps = crate::caps::latest(&history).unwrap();
        assert_eq!(
            (caps.len(), caps[0].spent, caps[0].resets),
            (1, 3948.29, None)
        );
        let since: Option<f64> = history
            .db
            .query_row("SELECT since FROM health", [], |row| row.get(0))
            .unwrap();
        assert_eq!(since, None);
        assert!(
            !dir.path().join("history.db.schema-1").exists(),
            "the first shape was set aside rather than carried forward"
        );
    }

    fn turn(history: &History, session: &str, hour: i64, quest: Option<&str>, cost: f64) {
        history
            .db
            .execute(
                "INSERT INTO turns (session, at, hour, model, provider, kind, quest, input,
                 output, cache_read, cache_write, cache_write_long, cost, cost_cache_write,
                 cost_output, gap, rebuilt, rebuilt_cost, cause) VALUES
                 (?1, ?2 + (SELECT COUNT(*) FROM turns), ?3, 'opus', 'anthropic', 'agent', ?4,
                 0, 0, 0, 0, 0, ?5, 0, 0, NULL, 0, 0, NULL)",
                params![session, crate::time::hour_start(hour), hour, quest, cost],
            )
            .unwrap();
    }

    /// The hours as kept, against the turns summed afresh.
    fn hours_hold(history: &History) {
        let read = |sql: &str| -> Vec<(i64, String, Option<String>, i64, f64)> {
            let mut statement = history.db.prepare(sql).unwrap();
            statement
                .query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                })
                .unwrap()
                .map(Result::unwrap)
                .collect()
        };
        let kept = read(
            "SELECT hour, session, quest, turns, cost FROM turn_hours
             ORDER BY hour, session, quest",
        );
        let summed = read(
            "SELECT hour, session, quest, COUNT(*), SUM(cost) FROM turns
             GROUP BY hour, session, quest, model, kind ORDER BY hour, session, quest",
        );
        assert_eq!(kept.len(), summed.len(), "{kept:?} against {summed:?}");
        for (kept, summed) in kept.iter().zip(&summed) {
            assert_eq!(
                (&kept.0, &kept.1, &kept.2, kept.3),
                (&summed.0, &summed.1, &summed.2, summed.3)
            );
            assert!(
                (kept.4 - summed.4).abs() < 1e-9,
                "{kept:?} against {summed:?}"
            );
        }
    }

    #[test]
    fn each_hour_s_turns_are_kept_summed() {
        let history = History::memory();
        turn(&history, "a", 10, Some("q"), 1.25);
        turn(&history, "a", 10, Some("q"), 0.5);
        turn(&history, "a", 10, None, 2.0);
        turn(&history, "a", 10, None, 0.25);
        turn(&history, "b", 10, None, 3.0);
        turn(&history, "a", 11, Some("q"), 4.0);
        hours_hold(&history);
        let groups: i64 = history
            .db
            .query_row("SELECT COUNT(*) FROM turn_hours", [], |row| row.get(0))
            .unwrap();
        assert_eq!(groups, 4);
        // Forgetting part of an hour leaves the rest of it.
        history
            .db
            .execute("DELETE FROM turns WHERE cost = 0.5", [])
            .unwrap();
        hours_hold(&history);
        // A log read again from its start forgets its session's turns.
        history
            .db
            .execute("DELETE FROM turns WHERE session = 'a'", [])
            .unwrap();
        hours_hold(&history);
        turn(&history, "a", 10, None, 0.75);
        hours_hold(&history);
        history
            .db
            .execute("UPDATE turns SET cost = 9 WHERE session = 'b'", [])
            .expect_err("a kept turn's cost was changed in place");
    }

    // A history of the third shape has its turns summed as it's brought up
    // to date, so its picture reads as it did.
    #[test]
    fn the_third_shape_gains_its_hours() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let history = History {
                db: Connection::open(&path).unwrap(),
            };
            history
                .db
                .execute_batch(
                    &sixth_shape()
                        .replace(hours!(), "")
                        .replace(SESSIONS_5, "")
                        .replace(TURNS_6, ""),
                )
                .unwrap();
            history
                .db
                .execute_batch("INSERT INTO meta VALUES ('schema', '3');")
                .unwrap();
            turn(&history, "a", 10, Some("q"), 1.5);
            turn(&history, "a", 10, Some("q"), 2.5);
            turn(&history, "b", 12, None, 1.0);
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        hours_hold(&history);
        turn(&history, "b", 12, None, 1.0);
        hours_hold(&history);
    }

    /// What shape 5 added to a session.
    const SESSIONS_5: &str = ",\n    kind TEXT, name TEXT";

    /// What shape 6 added to a turn.
    const TURNS_6: &str = ",\n    budget TEXT";

    /// What shape 10 added to a session.
    const SESSIONS_10: &str = ",\n    machine TEXT";

    /// The tables as the fifth shape kept them.
    fn fifth_shape() -> String {
        sixth_shape()
            .replace(TURNS_6, "")
            .replace(hours!(), hours_4!())
    }

    /// The tables as the sixth shape kept them, before a feed's record
    /// could name its budget.
    fn sixth_shape() -> String {
        const BILLED: &str = "CREATE TABLE billed (
    feed TEXT NOT NULL, source TEXT NOT NULL, hour INTEGER NOT NULL, tool TEXT NOT NULL,
    model TEXT NOT NULL, vendor TEXT NOT NULL, session TEXT NOT NULL, agent TEXT NOT NULL,
    token TEXT NOT NULL, input REAL NOT NULL, cached REAL NOT NULL, cache_write REAL NOT NULL,
    output REAL NOT NULL, dollars REAL NOT NULL, provisional INTEGER NOT NULL,
    at REAL NOT NULL,
    PRIMARY KEY (feed, source, hour, tool, model, vendor, session, agent, token));
";
        const CAPS: &str = "CREATE TABLE caps (
    feed TEXT NOT NULL, name TEXT NOT NULL, at REAL NOT NULL, label TEXT NOT NULL,
    allowance REAL, window_hours INTEGER NOT NULL, spent REAL NOT NULL, warn REAL NOT NULL,
    fallback REAL, state TEXT NOT NULL, ends TEXT, ends_known INTEGER NOT NULL,
    resets REAL, PRIMARY KEY (feed, name, at));
";
        const CAP_EVENTS: &str = "CREATE TABLE cap_events (
    feed TEXT NOT NULL, name TEXT NOT NULL, at REAL NOT NULL, kind TEXT NOT NULL,
    before REAL, after REAL, spent REAL NOT NULL, PRIMARY KEY (feed, name, at, kind));
";
        // The seventh shape kept no crossings, which the eighth gains, nor
        // unresolved budgets, which the ninth gains.
        TABLES
            .replace(crossings!(), "")
            .replace(unresolved!(), "")
            .replace(SESSIONS_10, "")
            .replace(once!(), "")
            .replace(waste_hours!(), "")
            .replace(moves!(), "")
            .replace(billed!("billed"), BILLED)
            .replace(caps!("caps"), CAPS)
            .replace(cap_events!("cap_events"), CAP_EVENTS)
    }

    // The sixth shape's bill and caps are each their feed's own budget's,
    // and its caps are in dollars, kept where they stand.
    #[test]
    fn a_feed_s_records_gain_a_budget_where_they_stand() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch(&sixth_shape()).unwrap();
            db.execute_batch(
                "INSERT INTO meta VALUES ('schema', '6');
                 INSERT INTO billed VALUES ('proxy', 'meter', 10, 'pi', 'm', 'v', '', '', '',
                     0, 0, 0, 0, 29.83, 1, 1.0);
                 INSERT INTO caps VALUES ('proxy', 'weekly', 1.0, 'weekly cap', 15000, 168,
                     3948.29, 0.9, 4000, 'ok', NULL, 0, NULL);
                 INSERT INTO cap_events VALUES ('proxy', 'weekly', 1.0, 'raised', 4000, 15000,
                     3948.29);",
            )
            .unwrap();
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        let billed: (String, f64) = history
            .db
            .query_row("SELECT budget, dollars FROM billed", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!(billed, (String::new(), 29.83));
        let caps = crate::caps::latest(&history).unwrap();
        assert_eq!(
            (caps[0].budget.as_str(), caps[0].unit, caps[0].spent),
            ("", crate::caps::Unit::Dollars, 3948.29)
        );
        assert_eq!(crate::caps::events(&history, 0.0).unwrap().len(), 1);
        assert!(
            !dir.path().join("history.db.schema-6").exists(),
            "the sixth shape was set aside rather than carried forward"
        );
    }

    // The fifth shape's turns, read before budgets were, gain a budget
    // none of their logs said, and each hour's sums are split by provider
    // and budget, so its picture reads as it did.
    #[test]
    fn turns_gain_a_budget_where_they_stand() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let history = History {
                db: Connection::open(&path).unwrap(),
            };
            history.db.execute_batch(&fifth_shape()).unwrap();
            history
                .db
                .execute_batch("INSERT INTO meta VALUES ('schema', '5');")
                .unwrap();
            turn(&history, "a", 10, Some("q"), 1.5);
            turn(&history, "a", 10, Some("q"), 2.5);
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        hours_hold(&history);
        let split: (String, Option<String>, i64) = history
            .db
            .query_row(
                "SELECT provider, budget, turns FROM turn_hours",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(split, ("anthropic".into(), None, 2));
        turn(&history, "a", 10, Some("q"), 1.0);
        hours_hold(&history);
        assert!(
            !dir.path().join("history.db.schema-5").exists(),
            "the fifth shape was set aside rather than carried forward"
        );
    }

    // The fourth shape's sessions gain a kind and a name, none for those
    // read before, and its turns stay.
    #[test]
    fn sessions_gain_a_kind_where_they_stand() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let history = History {
                db: Connection::open(&path).unwrap(),
            };
            history
                .db
                .execute_batch(&fifth_shape().replace(SESSIONS_5, ""))
                .unwrap();
            history
                .db
                .execute_batch(
                    "INSERT INTO meta VALUES ('schema', '4');
                     INSERT INTO sessions VALUES ('a', '/x', 'x', 1.0);",
                )
                .unwrap();
            turn(&history, "a", 10, Some("q"), 1.5);
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        let (kind, name): (Option<String>, Option<String>) = history
            .db
            .query_row(
                "SELECT kind, name FROM sessions WHERE id = 'a'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!((kind, name), (None, None));
        hours_hold(&history);
        assert!(
            !dir.path().join("history.db.schema-4").exists(),
            "the fourth shape was set aside rather than carried forward"
        );
    }

    // A session read again keeps its name.
    #[test]
    fn a_session_keeps_its_name() {
        use crate::logs::Event;
        let history = History::memory();
        let session = Event::Session {
            id: "a".into(),
            cwd: "/x".into(),
            at: 1.0,
            kind: Some("swarm".into()),
            machine: None,
        };
        history.add_event(&session).unwrap();
        history
            .add_event(&Event::Named {
                session: "a".into(),
                name: "acp@team".into(),
            })
            .unwrap();
        history.add_event(&session).unwrap();
        let row: (String, String) = history
            .db
            .query_row(
                "SELECT kind, name FROM sessions WHERE id = 'a'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, ("swarm".into(), "acp@team".into()));
    }

    // The eighth shape kept no budget a session couldn't draw on; the
    // ninth gains them, and keeps what was already there.
    #[test]
    fn the_eighth_shape_gains_unresolved_budgets() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch(
                &TABLES
                    .replace(unresolved!(), "")
                    .replace(SESSIONS_10, "")
                    .replace(once!(), "")
                    .replace(waste_hours!(), "")
                    .replace(moves!(), ""),
            )
            .unwrap();
            db.execute_batch(
                "INSERT INTO meta VALUES ('schema', '8');
                 INSERT INTO refusals VALUES ('s1', 1.0, 'm', 'over');",
            )
            .unwrap();
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        history
            .add_event(&crate::logs::Event::Unresolved {
                session: "s1".into(),
                at: 2.0,
                budget: "teal".into(),
                missing: "no key for it".into(),
            })
            .unwrap();
        let kept: (i64, i64) = history
            .db
            .query_row(
                "SELECT (SELECT COUNT(*) FROM refusals), (SELECT COUNT(*) FROM unresolved)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(kept, (1, 1));
    }

    // The ninth shape knew no machine; its sessions are this machine's,
    // and a session read after is kept under the machine its log was on.
    #[test]
    fn the_ninth_shape_gains_machines() {
        use crate::logs::Event;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch(
                &TABLES
                    .replace(SESSIONS_10, "")
                    .replace(once!(), "")
                    .replace(waste_hours!(), "")
                    .replace(moves!(), ""),
            )
            .unwrap();
            db.execute_batch(
                "INSERT INTO meta VALUES ('schema', '9');
                 INSERT INTO sessions VALUES ('here', '/x', 'x', 1.0, NULL, NULL);
                 INSERT INTO turns VALUES ('here', 5.0, 0, 'm', 'p', 'person', NULL,
                     1, 1, 0, 0, 0, 2.0, 0, 0, NULL, 0, 0, NULL, NULL);
                 INSERT INTO turns VALUES ('here', 5.0, 0, 'm', 'p', 'person', NULL,
                     1, 1, 0, 0, 0, 2.0, 0, 0, NULL, 0, 0, NULL, NULL);
                 INSERT INTO turns VALUES ('here', 5.0, 0, 'm', 'p', 'side', NULL,
                     1, 1, 0, 0, 0, 0.5, 0, 0, NULL, 0, 0, NULL, NULL);
                 INSERT INTO refusals VALUES ('here', 5.0, 'm', 'no');
                 INSERT INTO refusals VALUES ('here', 5.0, 'm', 'no');
                 INSERT INTO unresolved VALUES ('here', 5.0, 'teal', 'no key');
                 INSERT INTO unresolved VALUES ('here', 5.0, 'teal', 'no key');",
            )
            .unwrap();
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        history
            .add_event(&Event::Session {
                id: "there".into(),
                cwd: "/x".into(),
                at: 2.0,
                kind: None,
                machine: Some("teal".into()),
            })
            .unwrap();
        let machines: Vec<(String, Option<String>)> = history
            .db
            .prepare("SELECT id, machine FROM sessions ORDER BY id")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(
            machines,
            [("here".into(), None), ("there".into(), Some("teal".into()))],
            "a session kept before machines wasn't this machine's, or one read after lost its own"
        );
        // A turn held already, read again, is still kept once: the shape
        // keeps each turn by its key, not only by dropping what it held twice.
        history
            .db
            .execute_batch(
                "INSERT OR IGNORE INTO turns VALUES ('here', 5.0, 0, 'm', 'p', 'person', NULL,
                     1, 1, 0, 0, 0, 2.0, 0, 0, NULL, 0, 0, NULL, NULL);
                 INSERT OR IGNORE INTO refusals VALUES ('here', 5.0, 'm', 'no');
                 INSERT OR IGNORE INTO unresolved VALUES ('here', 5.0, 'teal', 'no key');",
            )
            .unwrap();
        let (turns, cost): (i64, f64) = history
            .db
            .query_row("SELECT SUM(turns), SUM(cost) FROM turn_hours", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!(
            (turns, cost),
            (2, 2.5),
            "a turn kept twice before machines wasn't kept once, or a side call in the same \
             millisecond was taken for it, with its hour's sum"
        );
        // The waste hours are summed after the turns kept twice are dropped,
        // so they count each once too, and a turn read again adds nothing.
        waste_hours_hold(&history);
        let kept: (i64, i64) = history
            .db
            .query_row(
                "SELECT (SELECT COUNT(*) FROM refusals), (SELECT COUNT(*) FROM unresolved)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            kept,
            (1, 1),
            "a refusal or unresolved budget kept twice before machines wasn't kept once"
        );
    }

    /// What a waste hour splits its turns by besides the hour, session and
    /// cause: the quest, model and kind.
    type Split<'a> = (Option<&'a str>, &'a str, &'a str);

    /// The split most turns here are taken under.
    const MOST: Split<'static> = (Some("q"), "opus", "agent");

    /// A turn as the waste figures read it: everything they sum, by what
    /// they split it by.
    fn wasted(
        history: &History,
        session: &str,
        at: f64,
        (quest, model, kind): Split<'_>,
        cause: Option<&str>,
        cost: f64,
    ) {
        history
            .db
            .execute(
                "INSERT INTO turns (session, at, hour, model, provider, kind, quest, input,
                 output, cache_read, cache_write, cache_write_long, cost, cost_cache_write,
                 cost_output, gap, rebuilt, rebuilt_cost, cause) VALUES
                 (?1, ?2, ?3, ?4, 'anthropic', ?5, ?6, 3, 1, 5, 7, 0, ?7, ?7 / 4,
                 0, NULL, 0, ?7 / 2, ?8)",
                params![
                    session,
                    at,
                    crate::time::hour_of(at),
                    model,
                    kind,
                    quest,
                    cost,
                    cause
                ],
            )
            .unwrap();
    }

    /// The waste hours as kept, against the turns summed afresh: every
    /// key alike, and every sum alike but for rounding, since a kept sum
    /// adds and takes each turn as it comes where a fresh one adds them
    /// all at once.
    fn waste_hours_hold(history: &History) {
        type Key = (i64, String, Option<String>, String, String, Option<String>);
        const KEY: &str = "hour, session, quest, model, kind, cause";
        let read = |sql: &str| -> Vec<(Key, [f64; 6])> {
            let mut statement = history.db.prepare(sql).unwrap();
            statement
                .query_map([], |row| {
                    let key = (
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    );
                    let mut sums = [0.0; 6];
                    for (at, sum) in sums.iter_mut().enumerate() {
                        *sum = row.get(6 + at)?;
                    }
                    Ok((key, sums))
                })
                .unwrap()
                .map(Result::unwrap)
                .collect()
        };
        let kept = read(&format!(
            "SELECT {KEY}, turns, cost, cost_cache_write, rebuilt_cost, cache_read, prompt
             FROM waste_hours ORDER BY {KEY}"
        ));
        let summed = read(&format!(
            "SELECT {KEY}, COUNT(*), SUM(cost), SUM(cost_cache_write), SUM(rebuilt_cost),
             SUM(cache_read), SUM(input + cache_read + cache_write)
             FROM turns GROUP BY {KEY} ORDER BY {KEY}"
        ));
        let keys =
            |rows: &[(Key, [f64; 6])]| rows.iter().map(|row| row.0.clone()).collect::<Vec<_>>();
        assert_eq!(
            keys(&kept),
            keys(&summed),
            "the waste hours kept other keys than their turns have"
        );
        for ((key, kept), (_, summed)) in kept.iter().zip(&summed) {
            assert!(
                kept.iter()
                    .zip(summed)
                    .all(|(one, other)| (one - other).abs() < 1e-9),
                "the waste hour {key:?} drifted from its turns: {kept:?} against {summed:?}"
            );
        }
    }

    // The tenth shape summed no waste by the hour; the eleventh builds the
    // sums from the turns it holds, and keeps them as turns come and go.
    #[test]
    fn the_tenth_shape_gains_waste_by_the_hour() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let history = History {
                db: Connection::open(&path).unwrap(),
            };
            history
                .db
                .execute_batch(&TABLES.replace(waste_hours!(), "").replace(moves!(), ""))
                .unwrap();
            history
                .db
                .execute_batch("INSERT INTO meta VALUES ('schema', '10');")
                .unwrap();
            wasted(&history, "a", 10.0, MOST, None, 0.1);
            wasted(&history, "a", 20.0, MOST, Some("gap"), 0.2);
            wasted(&history, "a", 30.0, MOST, Some("gap"), 0.3);
            wasted(
                &history,
                "a",
                35.0,
                (None, "opus", "agent"),
                Some("gap"),
                0.7,
            );
            wasted(
                &history,
                "a",
                36.0,
                (Some("q"), "sonnet", "agent"),
                Some("gap"),
                1.1,
            );
            wasted(
                &history,
                "a",
                37.0,
                (Some("q"), "opus", "side"),
                Some("gap"),
                1.3,
            );
            wasted(&history, "b", 4000.0, MOST, Some("fresh"), 8.0);
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        waste_hours_hold(&history);
        let rows = |history: &History| -> i64 {
            history
                .db
                .query_row("SELECT COUNT(*) FROM waste_hours", [], |row| row.get(0))
                .unwrap()
        };
        assert_eq!(
            rows(&history),
            6,
            "the step didn't sum one row for each hour, session, quest, model, kind and cause"
        );
        wasted(&history, "a", 40.0, MOST, Some("gap"), 0.4);
        wasted(
            &history,
            "a",
            41.0,
            (None, "opus", "agent"),
            Some("gap"),
            0.9,
        );
        waste_hours_hold(&history);
        // Part of a group forgotten, as a copy's turns before its fork are,
        // leaves the rest of it summed.
        history
            .db
            .execute("DELETE FROM turns WHERE session = 'a' AND at < 21.0", [])
            .unwrap();
        history
            .db
            .execute("DELETE FROM turns WHERE at = 41.0", [])
            .unwrap();
        waste_hours_hold(&history);
        assert_eq!(
            rows(&history),
            5,
            "a group with turns left was dropped, or one with none was kept"
        );
        history
            .db
            .execute("DELETE FROM turns WHERE session = 'b'", [])
            .unwrap();
        waste_hours_hold(&history);
        assert_eq!(
            rows(&history),
            4,
            "an hour whose turns were all forgotten was kept"
        );
    }

    // The eleventh shape kept no count of which hours moved; the twelfth
    // counts every hour it holds as moved once, and each turn added or
    // forgotten after moves its hour past every other.
    #[test]
    fn the_eleventh_shape_gains_its_hours_moves() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        {
            let history = History {
                db: Connection::open(&path).unwrap(),
            };
            history
                .db
                .execute_batch(&TABLES.replace(moves!(), ""))
                .unwrap();
            history
                .db
                .execute_batch("INSERT INTO meta VALUES ('schema', '11');")
                .unwrap();
            wasted(&history, "a", 10.0, MOST, None, 0.1);
            wasted(&history, "a", 20.0, MOST, None, 0.2);
            wasted(&history, "b", 4000.0, MOST, None, 0.3);
        }
        let history = History::open(&path).unwrap();
        assert_eq!(history.meta("schema"), Some(SCHEMA.to_string()));
        let moves = |history: &History| -> Vec<(i64, i64)> {
            let mut statement = history
                .db
                .prepare("SELECT hour, move FROM hour_moves ORDER BY hour")
                .unwrap();
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap();
            rows.map(Result::unwrap).collect()
        };
        assert_eq!(
            moves(&history),
            vec![(0, 1), (1, 1)],
            "the step didn't count each hour it holds as moved once"
        );
        wasted(&history, "c", 8000.0, MOST, None, 0.4);
        assert_eq!(
            moves(&history),
            vec![(0, 1), (1, 1), (2, 2)],
            "a turn in a new hour didn't move it past the rest"
        );
        wasted(&history, "a", 30.0, MOST, None, 0.5);
        assert_eq!(
            moves(&history),
            vec![(0, 3), (1, 1), (2, 2)],
            "a turn in an hour gone didn't move it past the rest"
        );
        history
            .db
            .execute("DELETE FROM turns WHERE session = 'b'", [])
            .unwrap();
        assert_eq!(
            moves(&history),
            vec![(0, 3), (1, 4), (2, 2)],
            "a turn forgotten didn't move its hour"
        );
        history
            .db
            .execute(
                "INSERT OR IGNORE INTO turns SELECT * FROM turns WHERE session = 'a' AND at = 30.0",
                [],
            )
            .unwrap();
        assert_eq!(
            moves(&history),
            vec![(0, 3), (1, 4), (2, 2)],
            "a turn read again and ignored moved its hour"
        );
        history
            .db
            .execute("DELETE FROM turns WHERE at < 9000.0", [])
            .unwrap();
        assert!(
            moves(&history)
                .iter()
                .all(|(hour, moved)| *hour == 1 || *moved > 4),
            "a forgetting across hours left one where it was: {:?}",
            moves(&history)
        );
        drop(history);
        // Taken back by its schema alone, the history is brought up again.
        History::open(&path)
            .unwrap()
            .set_meta("schema", "11")
            .unwrap();
        let history = History::open(&path).unwrap();
        assert_eq!(
            history.meta("schema"),
            Some(SCHEMA.to_string()),
            "a history taken back by its schema alone wasn't brought up again"
        );
        wasted(&history, "d", 12000.0, MOST, None, 0.6);
        assert_eq!(
            moves(&history),
            vec![(3, 1)],
            "the hours' moves brought up again didn't count a new turn"
        );
    }

    #[test]
    fn the_same_shape_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.db");
        History::open(&path)
            .unwrap()
            .set_meta("kept", "yes")
            .unwrap();
        assert_eq!(
            History::open(&path).unwrap().meta("kept").as_deref(),
            Some("yes")
        );
    }
}
