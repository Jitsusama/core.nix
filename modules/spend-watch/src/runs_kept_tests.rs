//! The harness's runs are read again only where they moved, and every
//! way they can move is seen: a commit to its database, the database made
//! again or made at all, and the history written by another.

use super::*;
use crate::history::History;

/// A harness's database at `path`, journalled as `mode`, with the
/// connection that writes it, which stays open as a session's does.
fn harness(path: &Path, mode: &str) -> Connection {
    let db = Connection::open(path).unwrap();
    db.pragma_update(None, "journal_mode", mode).unwrap();
    db.execute_batch(
        "CREATE TABLE runs (run_id TEXT, subagent_id TEXT, kind TEXT, model TEXT, persona TEXT,
         session_id TEXT, started_at INTEGER, ended_at INTEGER, cost_total REAL,
         tokens_input INTEGER, tokens_output INTEGER, tokens_cache_read INTEGER,
         tokens_cache_write INTEGER, subagent_session_ids TEXT);",
    )
    .unwrap();
    db
}

/// Records the run `id` at `cost`, new or over what was recorded of it.
fn record(db: &Connection, id: &str, cost: f64) {
    db.execute("DELETE FROM runs WHERE run_id = ?1", [id])
        .unwrap();
    db.execute(
        "INSERT INTO runs VALUES (?1, 'a1', 'fleet', 'opus', 'critic', 'me', 1791950171000,
         NULL, ?2, 10, 20, 30, 40, '[\"s1\"]')",
        params![id, cost],
    )
    .unwrap();
}

/// A harness's database in `dir`, journalled as `mode`, with two runs
/// recorded: where it is, and the connection that wrote it.
fn two_runs(dir: &tempfile::TempDir, mode: &str) -> (std::path::PathBuf, Connection) {
    let path = dir.path().join("runs.db");
    let db = harness(&path, mode);
    record(&db, "r1", 1.5);
    record(&db, "r2", 2.5);
    (path, db)
}

/// The runs the history holds, each by its id and cost, in order.
fn held(history: &History) -> Vec<(String, f64)> {
    let runs = kept(&history.db).unwrap();
    let mut held: Vec<_> = runs.into_iter().map(|run| (run.run, run.cost)).collect();
    held.sort_by(|one, other| one.0.cmp(&other.0));
    held
}

fn of(runs: &[(&str, f64)]) -> Vec<(String, f64)> {
    (runs.iter().map(|(id, cost)| ((*id).to_owned(), *cost))).collect()
}

// However the harness journals its database, one nothing was committed
// to is read once: the calls after take no run from it and none from the
// history.
#[test]
fn a_harness_that_did_not_move_is_read_once() {
    for mode in ["delete", "wal"] {
        let dir = tempfile::tempdir().unwrap();
        let (path, _db) = two_runs(&dir, mode);
        let history = History::memory();
        let mut runs = Kept::default();
        for _ in 0..4 {
            runs.bring(&history, &path).unwrap();
        }
        assert_eq!(runs.read, 1, "{mode}: runs that stood were read again");
        assert_eq!(held(&history), of(&[("r1", 1.5), ("r2", 2.5)]), "{mode}");
    }
}

// A run recorded, changed or dropped between two calls is taken at the
// next, and that call's read is the only one it costs.
#[test]
fn a_run_written_between_two_calls_is_taken_at_the_next() {
    for mode in ["delete", "wal"] {
        let dir = tempfile::tempdir().unwrap();
        let (path, db) = two_runs(&dir, mode);
        let history = History::memory();
        let mut runs = Kept::default();
        runs.bring(&history, &path).unwrap();
        record(&db, "r3", 3.5);
        runs.bring(&history, &path).unwrap();
        let all = of(&[("r1", 1.5), ("r2", 2.5), ("r3", 3.5)]);
        assert_eq!(
            held(&history),
            all,
            "{mode}: a run recorded since wasn't taken"
        );
        record(&db, "r1", 9.0);
        runs.bring(&history, &path).unwrap();
        let dearer = of(&[("r1", 9.0), ("r2", 2.5), ("r3", 3.5)]);
        assert_eq!(
            held(&history),
            dearer,
            "{mode}: a run that cost more since wasn't taken"
        );
        db.execute("DELETE FROM runs WHERE run_id = 'r2'", [])
            .unwrap();
        runs.bring(&history, &path).unwrap();
        let fewer = of(&[("r1", 9.0), ("r3", 3.5)]);
        assert_eq!(
            held(&history),
            fewer,
            "{mode}: a run dropped since wasn't let go"
        );
        runs.bring(&history, &path).unwrap();
        assert_eq!(
            runs.read, 4,
            "{mode}: three moves after the first read are three reads"
        );
    }
}

// A database made again under the same name is another file: the
// connection kept to the first counts nothing committed to it for ever.
#[test]
fn a_database_made_again_is_read_anew() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("runs.db");
    let db = harness(&path, "delete");
    record(&db, "r1", 1.5);
    let history = History::memory();
    let mut runs = Kept::default();
    runs.bring(&history, &path).unwrap();
    drop(db);
    std::fs::remove_file(&path).unwrap();
    let db = harness(&path, "delete");
    record(&db, "r2", 2.5);
    runs.bring(&history, &path).unwrap();
    assert_eq!(
        held(&history),
        of(&[("r2", 2.5)]),
        "the old database's runs stand"
    );
    assert_eq!(runs.read, 2);
}

// Before the harness has a database it has no runs, so the history is
// brought to none, once; the database is read when it appears.
#[test]
fn a_database_that_appears_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("runs.db");
    let history = History::memory();
    store(&history, &[super::tests::run("gone", 1.0)]).unwrap();
    let mut runs = Kept::default();
    runs.bring(&history, &path).unwrap();
    assert_eq!(
        held(&history),
        [],
        "a harness with no database left a run standing"
    );
    runs.bring(&history, &path).unwrap();
    assert_eq!(runs.read, 1, "no database, twice over, was read twice");
    let db = harness(&path, "wal");
    record(&db, "r1", 1.5);
    runs.bring(&history, &path).unwrap();
    assert_eq!(
        held(&history),
        of(&[("r1", 1.5)]),
        "a database that appeared wasn't read"
    );
    assert_eq!(runs.read, 2);
}

// Only `store` writes the history's runs, so they leave what the harness
// holds only by another connection's hand, and whatever another
// connection commits to the history has the runs brought again.
#[test]
fn a_history_another_wrote_is_brought_again() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _db) = two_runs(&dir, "wal");
    let kept_at = dir.path().join("history.db");
    let history = History::open(&kept_at).unwrap();
    let mut runs = Kept::default();
    runs.bring(&history, &path).unwrap();
    let other = Connection::open(&kept_at).unwrap();
    other
        .execute("DELETE FROM runs WHERE run = 'r1'", [])
        .unwrap();
    drop(other);
    assert_eq!(
        held(&history),
        of(&[("r2", 2.5)]),
        "the other's write didn't land"
    );
    runs.bring(&history, &path).unwrap();
    let both = of(&[("r1", 1.5), ("r2", 2.5)]);
    assert_eq!(
        held(&history),
        both,
        "a run another took from the history stayed gone"
    );
    assert_eq!(runs.read, 2);
}

// A store that fails keeps nothing, so nothing is marked as brought: the
// next call reads the harness again though nothing was committed to it.
#[test]
fn a_store_that_failed_marks_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("runs.db");
    let db = harness(&path, "wal");
    record(&db, "r1", 1.5);
    let history = History::memory();
    let mut runs = Kept::default();
    history.db.pragma_update(None, "query_only", true).unwrap();
    let failed = runs.bring(&history, &path).unwrap_err();
    assert!(failed.starts_with("keeping runs: "), "{failed}");
    history.db.pragma_update(None, "query_only", false).unwrap();
    runs.bring(&history, &path).unwrap();
    assert_eq!(
        held(&history),
        of(&[("r1", 1.5)]),
        "a failed store was taken as kept"
    );
    assert_eq!(runs.read, 2);
}

// A read that fails says it was the reading, and is made again.
#[test]
fn a_read_that_failed_says_so_and_is_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("runs.db");
    let db = harness(&path, "delete");
    db.execute_batch("DROP TABLE runs; CREATE TABLE runs (run_id TEXT);")
        .unwrap();
    let history = History::memory();
    let mut runs = Kept::default();
    let failed = runs.bring(&history, &path).unwrap_err();
    assert!(failed.starts_with("reading runs: "), "{failed}");
    let failed = runs.bring(&history, &path).unwrap_err();
    assert!(failed.starts_with("reading runs: "), "{failed}");
    assert_eq!(runs.read, 2, "a read that failed was taken as made");
}
