//! The harness's runs of subagents, from its observability database, read
//! only. Subagents keep no log of their own, so this is where their spend
//! is known: each run names its agent, kind, persona and model, the
//! session that started it and, since the harness began recording them,
//! the sessions its agents ran as, which is what lets a feed's bill for a
//! subagent's session be traced back to the session and quest above it.

use rusqlite::{Connection, OpenFlags, params};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub run: String,
    pub agent: String,
    pub kind: String,
    pub model: String,
    pub persona: String,
    pub parent: Option<String>,
    pub started: f64,
    pub ended: Option<f64>,
    pub cost: f64,
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub sessions: Vec<String>,
}

/// Every run the harness recorded, or none when it has no database yet.
pub fn read(path: &Path) -> Result<Vec<Run>, String> {
    match open(path)? {
        Some(db) => recorded(&db),
        None => Ok(Vec::new()),
    }
}

/// The harness's database, read only, or none when it has none yet.
fn open(path: &Path) -> Result<Option<Connection>, String> {
    if !path.exists() {
        return Ok(None);
    }
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| format!("opening {}: {error}", path.display()))?;
    db.busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
    Ok(Some(db))
}

/// Every run the harness's database holds.
#[expect(
    clippy::cast_precision_loss,
    reason = "token counts are far below 2^52, so f64 holds them exactly"
)]
fn recorded(db: &Connection) -> Result<Vec<Run>, String> {
    let columns: Vec<String> = db
        .prepare("SELECT name FROM pragma_table_info('runs')")
        .and_then(|mut statement| {
            statement
                .query_map([], |row| row.get(0))?
                .collect::<Result<Vec<String>, _>>()
        })
        .map_err(|error| error.to_string())?;
    let has = |name: &str| columns.iter().any(|column| column == name);
    let optional = |name: &str| {
        if has(name) {
            name.to_owned()
        } else {
            "NULL".to_owned()
        }
    };
    let query = format!(
        "SELECT run_id, subagent_id, kind, model, persona, {}, started_at, {}, cost_total,
         tokens_input, tokens_output, tokens_cache_read, tokens_cache_write, {} FROM runs",
        optional("session_id"),
        optional("ended_at"),
        optional("subagent_session_ids"),
    );
    let mut statement = db.prepare(&query).map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([], |row| {
            let sessions: Option<String> = row.get(13)?;
            Ok(Run {
                run: row.get(0)?,
                agent: row.get(1)?,
                kind: row.get(2)?,
                model: bare(&row.get::<_, Option<String>>(3)?.unwrap_or_default()),
                persona: row.get(4)?,
                parent: row.get(5)?,
                started: crate::time::from_milliseconds(row.get::<_, i64>(6)?),
                ended: row
                    .get::<_, Option<i64>>(7)?
                    .map(crate::time::from_milliseconds),
                cost: row.get(8)?,
                input: row.get::<_, i64>(9)? as f64,
                output: row.get::<_, i64>(10)? as f64,
                cache_read: row.get::<_, i64>(11)? as f64,
                cache_write: row.get::<_, i64>(12)? as f64,
                sessions: sessions
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default(),
            })
        })
        .map_err(|error| error.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())
}

/// A model as pi's logs name it: a run names some with their provider
/// first ("anthropic/claude-opus-5"), which would split one model in two.
pub fn bare(model: &str) -> String {
    model.rsplit('/').next().unwrap_or(model).to_owned()
}

/// The runs the history holds, in no order. A run whose list of agents
/// can't be read names none, as every reader of the history takes it.
fn kept(db: &Connection) -> Result<Vec<Run>, String> {
    let mut statement = db
        .prepare(
            "SELECT run, agent, kind, model, persona, parent, started, ended, cost, input,
             output, cache_read, cache_write, sessions FROM runs",
        )
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([], |row| {
            let sessions: String = row.get(13)?;
            Ok(Run {
                run: row.get(0)?,
                agent: row.get(1)?,
                kind: row.get(2)?,
                model: row.get(3)?,
                persona: row.get(4)?,
                parent: row.get(5)?,
                started: row.get(6)?,
                ended: row.get(7)?,
                cost: row.get(8)?,
                input: row.get(9)?,
                output: row.get(10)?,
                cache_read: row.get(11)?,
                cache_write: row.get(12)?,
                sessions: serde_json::from_str(&sessions).unwrap_or_default(),
            })
        })
        .map_err(|error| error.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())
}

/// Brings the history's runs to what the harness holds now, writing only
/// those that differ: a run the harness dropped is removed, and one that
/// is new or changed is written. The harness is read every five minutes
/// and nearly all of its runs ended long ago, so replacing the table
/// whole, as this did until 8 December, wrote every one of 57,986 rows
/// and their index to the drive again at each read, changed or not.
pub fn store(history: &crate::history::History, runs: &[Run]) -> Result<(), String> {
    let db = &history.db;
    let held = kept(db)?;
    let was: BTreeMap<(&str, &str), &Run> = held
        .iter()
        .map(|run| ((run.run.as_str(), run.agent.as_str()), run))
        .collect();
    // Of two rows the harness holds for one run and agent, the later stands.
    let now: BTreeMap<(&str, &str), &Run> = runs
        .iter()
        .map(|run| ((run.run.as_str(), run.agent.as_str()), run))
        .collect();
    let mut remove = db
        .prepare("DELETE FROM runs WHERE run = ?1 AND agent = ?2")
        .map_err(|error| error.to_string())?;
    for (run, agent) in was.keys().filter(|key| !now.contains_key(*key)) {
        remove
            .execute(params![run, agent])
            .map_err(|error| error.to_string())?;
    }
    let mut insert = db
        .prepare(
            "INSERT OR REPLACE INTO runs VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
        )
        .map_err(|error| error.to_string())?;
    let differ = now
        .iter()
        .filter(|(key, run)| was.get(*key).copied() != Some(**run));
    for (_, run) in differ {
        insert
            .execute(params![
                run.run,
                run.agent,
                run.kind,
                run.model,
                run.persona,
                run.parent,
                run.started,
                run.ended,
                run.cost,
                run.input,
                run.output,
                run.cache_read,
                run.cache_write,
                serde_json::to_string(&run.sessions).unwrap_or_else(|_| "[]".into()),
            ])
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// What a database counts for one connection, which differs between two
/// asks only where another connection committed to it between them.
fn version(db: &Connection) -> Result<i64, String> {
    db.query_row("PRAGMA data_version", [], |row| row.get(0))
        .map_err(|error| error.to_string())
}

/// The file `path` names, by its device and its number there, or none
/// where it names none: a database made again under the same name is
/// another file, which a connection to the first never hears of.
fn identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let file = std::fs::metadata(path).ok()?;
    Some((file.dev(), file.ino()))
}

/// The harness's runs as the daemon last brought the history to them,
/// kept between its reads so that one which finds nothing moved reads
/// nothing.
///
/// The harness is read every five minutes. On 17 December its database
/// had not been written for six days, and each read still took its 57,986
/// runs whole, then the history's own whole to hold against them, and
/// wrote none. So the connection to the harness's database is kept open
/// and asked what it counts, which is exact where a file's size and time
/// are not. The history's runs are written by `store` alone, so they can
/// have left what the harness holds only where another connection
/// committed to the history, which its own count says.
#[derive(Default)]
pub struct Kept {
    brought: Option<Brought>,
    /// How many times the harness's runs were read, which the cases count.
    #[cfg(test)]
    read: usize,
}

/// What stood when the history was last brought to the harness's runs.
struct Brought {
    /// The file the harness's database was, none where it had none.
    identity: Option<(u64, u64)>,
    /// The connection it was read through, and what that counted before
    /// the read.
    harness: Option<(Connection, i64)>,
    /// What the history's own connection counted.
    history: i64,
}

impl Brought {
    /// Whether nothing moved since: the harness's database is the same
    /// file with nothing committed to it, and nothing but this connection
    /// committed to the history.
    fn stands(&self, identity: Option<(u64, u64)>, history: i64) -> bool {
        let counted = |(db, at): &(Connection, i64)| version(db).is_ok_and(|now| now == *at);
        self.identity == identity
            && self.history == history
            && self.harness.as_ref().is_none_or(counted)
    }
}

impl Kept {
    /// Brings the history's runs to what the harness at `path` holds, in
    /// one transaction, so a report never sees them half changed; nothing
    /// is read where nothing moved since the last time this worked. The
    /// error says whether the reading or the keeping failed.
    ///
    /// The harness's count is asked before its runs are read, so a run
    /// committed between the two is read again next time rather than
    /// missed, and what stood is marked only once the store has worked,
    /// so a read or a store that fails is made again whole.
    pub fn bring(&mut self, history: &crate::history::History, path: &Path) -> Result<(), String> {
        let reading = |error: String| format!("reading runs: {error}");
        let keeping = |error: String| format!("keeping runs: {error}");
        let identity = identity(path);
        let ours = version(&history.db).map_err(keeping)?;
        if (self.brought.as_ref()).is_some_and(|brought| brought.stands(identity, ours)) {
            return Ok(());
        }
        #[cfg(test)]
        {
            self.read += 1;
        }
        let harness = match open(path).map_err(reading)? {
            Some(db) => {
                let at = version(&db).map_err(reading)?;
                Some((db, at))
            }
            None => None,
        };
        let runs = match &harness {
            Some((db, _)) => recorded(db).map_err(reading)?,
            None => Vec::new(),
        };
        history.within(|| store(history, &runs)).map_err(keeping)?;
        // The pages the read took are handed back: the connection is
        // kept for the daemon's life and most of its reads take none.
        if let Some((db, _)) = &harness {
            let _ = db.execute_batch("PRAGMA shrink_memory");
        }
        self.brought = Some(Brought {
            identity,
            harness,
            history: ours,
        });
        Ok(())
    }
}

#[cfg(test)]
#[path = "runs_kept_tests.rs"]
mod kept_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::History;

    pub(super) fn run(id: &str, cost: f64) -> Run {
        Run {
            run: id.into(),
            agent: "a1".into(),
            kind: "fleet".into(),
            model: "opus".into(),
            persona: "critic".into(),
            parent: Some("me".into()),
            started: 1_791_950_171.0,
            ended: None,
            cost,
            input: 10.0,
            output: 20.0,
            cache_read: 30.0,
            cache_write: 40.0,
            sessions: vec!["s1".into()],
        }
    }

    #[test]
    fn runs_that_stand_as_they_were_are_not_written_again() {
        let history = History::memory();
        let runs = [run("r1", 1.5), run("r2", 2.5)];
        store(&history, &runs).unwrap();
        let before = history.written();
        store(&history, &runs).unwrap();
        assert_eq!(
            history.written(),
            before,
            "a second read of the same runs wrote rows"
        );
        let mut held = kept(&history.db).unwrap();
        held.sort_by(|one, other| one.run.cmp(&other.run));
        assert_eq!(held, runs, "the history lost what it held");
    }

    #[test]
    fn only_the_runs_that_differ_are_written() {
        let history = History::memory();
        store(&history, &[run("r1", 1.5), run("r2", 2.5), run("r3", 3.5)]).unwrap();
        let before = history.written();
        // One stands, one costs more, one is gone and one is new.
        let now = [run("r1", 1.5), run("r2", 9.0), run("r4", 4.5)];
        store(&history, &now).unwrap();
        assert_eq!(
            history.written() - before,
            3,
            "one removed, one replaced and one added is three rows written"
        );
        let mut held = kept(&history.db).unwrap();
        held.sort_by(|one, other| one.run.cmp(&other.run));
        assert_eq!(held, now, "the history holds other runs than the harness");
    }

    // The harness's later row for one run and agent stands, as it did when
    // every row was written in turn.
    #[test]
    fn of_two_rows_for_one_run_the_later_stands() {
        let history = History::memory();
        store(&history, &[run("r1", 1.5)]).unwrap();
        store(&history, &[run("r1", 7.0), run("r1", 1.5)]).unwrap();
        assert_eq!(
            kept(&history.db).unwrap(),
            [run("r1", 1.5)],
            "the earlier of two rows for one run was kept"
        );
        store(&history, &[run("r1", 1.5), run("r1", 7.0)]).unwrap();
        assert_eq!(
            kept(&history.db).unwrap(),
            [run("r1", 7.0)],
            "the later of two rows for one run was not kept"
        );
    }

    #[test]
    fn a_harness_from_before_sessions_were_recorded_still_reads() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("runs.db");
        let db = Connection::open(&path).unwrap();
        db.execute_batch(
            "CREATE TABLE runs (run_id TEXT, subagent_id TEXT, kind TEXT, model TEXT,
             persona TEXT, tokens_input INTEGER, tokens_output INTEGER,
             tokens_cache_read INTEGER, tokens_cache_write INTEGER, cost_total REAL,
             started_at INTEGER);
             INSERT INTO runs VALUES ('r1', 'a1', 'fleet', 'opus', 'critic', 10, 20, 30, 40,
             1.5, 1791950171000);",
        )
        .unwrap();
        drop(db);
        let runs = read(&path).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].parent, None);
        assert_eq!(runs[0].sessions, [] as [std::string::String; 0]);
        assert_eq!(runs[0].started, 1_791_950_171.0);
    }

    #[test]
    fn no_database_is_no_runs() {
        assert_eq!(
            read(Path::new("/nonexistent/runs.db")).unwrap(),
            [] as [crate::runs::Run; 0]
        );
    }
}
