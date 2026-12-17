//! What a daemon's pass reads from a long history, statement by statement,
//! by SQLite's own counters: the measure a pass's cost is read from before
//! and after a change to what it keeps between passes.
//!
//! ```sh
//! CARGO_PROFILE_RELEASE_DEBUG=line-tables-only \
//!     cargo run --release --example pass_reads
//! ```
//!
//! It fills a history to the shape the laptop's had on 2026-12-17, when
//! it held 267,808 hour rows, 375,626 hours of waste, 280,969 turns of
//! its last nine days, 57,227 sessions, 57,986 runs' agents, 27,925 rows
//! of a bill over 3,680 hours, 7,990 readings of a cap, 4,776 findings
//! and 3,022 quests. What it fills holds a quarter more hour rows and
//! hours of waste than that, and a tenth fewer turns, so a pass here
//! reads more than one there: `PASS_TURNS` turns (3,900,000) over 124 days, two
//! in five of them by eight long sessions at a time and the rest by the
//! agents of runs, each a session of some forty turns over two hours;
//! the turns older than eight days let go as the watch lets them; and a
//! feed's bill by tool and model, the warehouse's up to 36 hours ago and
//! a meter's since, with a week's cap read each five minutes for thirty
//! days. No log is read and no rent is taken in. `PASS_HISTORY` names a
//! folder to keep that history in, so a second run copies it rather than
//! filling one again, which takes some minutes.
//!
//! Then it makes `PASS_PASSES` passes (5) as the daemon's loop does, five
//! minutes apart, `PASS_MOVED` turns (5) added before each but the first,
//! and after every pass says what each of its steps read: the statements
//! run, the virtual machine's steps, the rows stepped over in whole scans
//! and the pages asked of the cache, then each statement that asked for
//! the most pages. A step is named from the call stack as a statement
//! ends, so without the line tables the command above builds in, most
//! read as `?`. A wake of the loop between two passes isn't measured: one
//! that carries no feed's line asks the history nothing, which the cases
//! of `daemon_pace.rs` hold.
//!
//! Last it reads the harness `PASS_HARNESS` times (3) as the loop does
//! every five minutes, from a database made to hold the history's own
//! runs as the harness records them, and says the same of each read. The
//! first brings the history to them; nothing is recorded before the
//! others, which is how the laptop's harness stood for six days. Only the
//! history's side is counted: what a read takes from the harness's own
//! database shows in its seconds alone.
//!
//! The counts are SQLite's and don't differ by machine: a page asked of
//! the cache is a page of the history read, from memory or from the disk.
//! Nothing is asserted, and the crate's checks compile this and none runs
//! it.

use std::backtrace::Backtrace;
use std::collections::BTreeMap;
use std::ffi::{CStr, c_int, c_uint, c_void};
use std::path::Path;
use std::sync::Mutex;
use std::time::Instant;

use rusqlite::ffi;
use spend_watch::config::Config;
use spend_watch::daemon::{Steps, Told, pass};
use spend_watch::history::History;
use spend_watch::interface::Hub;
use spend_watch::logs::{Cause, Cost, Event, Kind, Tokens, Turn};
use spend_watch::notices::Quiet;
use spend_watch::picture::Kept;
use spend_watch::runs::Run;
use spend_watch::status::Writer;

/// When the first pass is made: 2026-12-16T14:30:00Z.
const NOW: f64 = 1_797_431_400.0;
const DAY: f64 = 86_400.0;
/// The days the turns are spread over.
const DAYS: f64 = 124.0;
/// The turns between one set of long sessions and the next, the turns
/// between one run's agent beginning and the next, and how many agents
/// are at work at once.
const SET: usize = 13_000;
const APART: usize = 68;
const AT_ONCE: usize = 36;
/// The first long session's number, past every agent's.
const LONG: usize = 1 << 32;
/// How many quests the sessions are on.
const QUESTS: usize = 3_022;
/// The seconds between two passes, the daemon's `BETWEEN`.
const BETWEEN: f64 = 300.0;

/// What one statement, run from one place, cost over a pass.
#[derive(Default, Clone, Copy)]
struct Cost4 {
    runs: u64,
    steps: u64,
    scanned: u64,
    pages: u64,
    /// The pages among them the cache didn't hold, read from the file.
    missed: u64,
    /// The nanoseconds SQLite says its statements ran for.
    nanos: u64,
}

impl Cost4 {
    fn add(&mut self, other: Cost4) {
        self.runs += other.runs;
        self.steps += other.steps;
        self.scanned += other.scanned;
        self.pages += other.pages;
        self.missed += other.missed;
        self.nanos += other.nanos;
    }
}

/// Each statement's cost since the last `taken`, by the step of the pass
/// it ran in, where in the crate ran it and its text.
static READ: Mutex<BTreeMap<(String, String, String), Cost4>> = Mutex::new(BTreeMap::new());

/// The steps of a pass, by a function on the stack while each runs and
/// the file it is in.
const STEPS: [(&str, &str, &str); 12] = [
    ("told", "aged.rs", "logs"),
    ("read_keeping", "picture.rs", "picture"),
    ("all_keeping", "detect/mod.rs", "detect"),
    ("settle", "findings.rs", "findings"),
    ("standing", "standing.rs", "standing"),
    ("keep", "over.rs", "allowances"),
    ("read", "tokens.rs", "tokens"),
    ("pass", "rent_kept.rs", "status"),
    ("collection", "collection.rs", "status"),
    ("tell", "daemon.rs", "notices"),
    ("weekly", "daemon.rs", "report"),
    ("harness", "daemon.rs", "harness"),
];

/// A counter of a statement's, read and set back to nothing.
fn statement_count(statement: *mut ffi::sqlite3_stmt, which: c_int) -> u64 {
    // SAFETY: `statement` is the live statement SQLite handed the trace.
    let count = unsafe { ffi::sqlite3_stmt_status(statement, which, 1) };
    u64::try_from(count).unwrap_or(0)
}

/// A counter of the connection's cache, read and set back to nothing.
fn cache_count(db: *mut ffi::sqlite3, which: c_int) -> u64 {
    let (mut now, mut most) = (0, 0);
    // SAFETY: `db` is the open connection, and both outs are live ints.
    unsafe { ffi::sqlite3_db_status(db, which, &raw mut now, &raw mut most, 1) };
    u64::try_from(now).unwrap_or(0)
}

/// Where in the crate the statement ending now was run from, innermost
/// first, and the step of the pass that is under way.
fn place() -> (String, String) {
    let stack = Backtrace::force_capture().to_string();
    // A frame is two lines: its number and function, then where it is.
    let lines: Vec<&str> = stack.lines().map(str::trim).collect();
    let frames: Vec<(&str, &str)> = lines
        .windows(2)
        .filter_map(|pair| {
            let (_, function) = pair[0].split_once(": ")?;
            // The crate's own files, named from its folder when run
            // there and whole when run from elsewhere.
            let own = pair[1].split_once("/spend-watch/src/");
            let file = pair[1]
                .strip_prefix("at ./src/")
                .or(own.map(|(_, file)| file))?;
            Some((function, file.split(':').next().unwrap_or(file)))
        })
        .filter(|(_, file)| *file != "history.rs")
        .collect();
    let step = STEPS
        .iter()
        .find(|(function, file, _)| frames.contains(&(*function, *file)))
        .map_or("?", |(_, _, step)| step);
    let innermost = frames.first().map_or("?".to_owned(), |(function, file)| {
        format!("{function} in {file}")
    });
    (step.to_owned(), innermost)
}

/// Called by SQLite as each statement ends: adds what it cost to `READ`.
unsafe extern "C" fn ended(
    _: c_uint,
    _: *mut c_void,
    statement: *mut c_void,
    nanos: *mut c_void,
) -> c_int {
    let statement = statement.cast::<ffi::sqlite3_stmt>();
    // SAFETY: a profile event's statement is live for the callback's
    // length, and so are its text, its connection and the 64 bits of
    // nanoseconds its last argument points at.
    let (text, db, nanos) = unsafe {
        let text = ffi::sqlite3_sql(statement);
        let text = if text.is_null() {
            String::new()
        } else {
            CStr::from_ptr(text).to_string_lossy().into_owned()
        };
        let nanos = nanos.cast::<i64>().read_unaligned();
        (text, ffi::sqlite3_db_handle(statement), nanos)
    };
    let missed = cache_count(db, ffi::SQLITE_DBSTATUS_CACHE_MISS);
    let cost = Cost4 {
        runs: 1,
        steps: statement_count(statement, ffi::SQLITE_STMTSTATUS_VM_STEP),
        scanned: statement_count(statement, ffi::SQLITE_STMTSTATUS_FULLSCAN_STEP),
        pages: cache_count(db, ffi::SQLITE_DBSTATUS_CACHE_HIT) + missed,
        missed,
        nanos: u64::try_from(nanos).unwrap_or(0),
    };
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let (step, innermost) = place();
    if let Ok(mut read) = READ.lock() {
        read.entry((step, innermost, text)).or_default().add(cost);
    }
    0
}

/// Has SQLite call `ended` as each statement of `history` ends.
fn counted(history: &History) {
    // SAFETY: the connection outlives the trace, which holds no context.
    unsafe {
        ffi::sqlite3_trace_v2(
            history.db.handle(),
            ffi::SQLITE_TRACE_PROFILE,
            Some(ended),
            std::ptr::null_mut(),
        );
    }
}

/// What was read since the last taking, and nothing left counted.
fn taken(history: &History) -> BTreeMap<(String, String, String), Cost4> {
    // SAFETY: the connection is open.
    let db = unsafe { history.db.handle() };
    cache_count(db, ffi::SQLITE_DBSTATUS_CACHE_HIT);
    cache_count(db, ffi::SQLITE_DBSTATUS_CACHE_MISS);
    READ.lock()
        .map(|mut read| std::mem::take(&mut *read))
        .unwrap_or_default()
}

/// What the process holds resident, in megabytes, where the kernel says
/// it (Linux's `/proc`): read beside another run's with `PASS_UNCOUNTED`
/// set, since the counts held are most of it otherwise.
fn resident() -> Option<u64> {
    // A machine with no `/proc` says no such figure, and the passes are
    // counted as well without one.
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;
    let kilobytes: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kilobytes / 1024)
}

/// Says what `read` holds under `title`: each step's sum, the whole, and
/// the statements that asked for the most pages.
fn said(title: &str, read: &BTreeMap<(String, String, String), Cost4>, took: f64) {
    let mut steps: BTreeMap<&str, Cost4> = BTreeMap::new();
    let mut whole = Cost4::default();
    for ((step, _, _), cost) in read {
        steps.entry(step).or_default().add(*cost);
        whole.add(*cost);
    }
    let held = resident().map_or(String::new(), |held| format!(", {held} MB resident"));
    println!("\n== {title}: {took:.2} s by the clock{held} ==");
    println!(
        "{:<11} {:>7} {:>12} {:>10} {:>9} {:>9} {:>7}",
        "step", "runs", "vm steps", "scanned", "pages", "from file", "sql ms"
    );
    let line = |name: &str, cost: &Cost4| {
        println!(
            "{name:<11} {:>7} {:>12} {:>10} {:>9} {:>9} {:>7}",
            cost.runs,
            cost.steps,
            cost.scanned,
            cost.pages,
            cost.missed,
            cost.nanos / 1_000_000
        );
    };
    let mut by_pages: Vec<_> = steps.iter().collect();
    by_pages.sort_by_key(|(_, cost)| std::cmp::Reverse(cost.pages));
    for (step, cost) in by_pages {
        line(step, cost);
    }
    line("the whole", &whole);
    let mut statements: Vec<_> = read.iter().collect();
    statements.sort_by_key(|(_, cost)| std::cmp::Reverse(cost.pages));
    for ((step, innermost, text), cost) in statements.into_iter().take(count("PASS_SHOWN", 14)) {
        let short: String = text.chars().take(96).collect();
        println!(
            "  {:>8} pages {:>11} steps {:>5} runs {:>6} ms  {step}: {innermost}\n      {short}",
            cost.pages,
            cost.steps,
            cost.runs,
            cost.nanos / 1_000_000
        );
    }
}

/// The count the environment gives under `name`, or `usual` where it
/// gives none.
fn count(name: &str, usual: usize) -> usize {
    std::env::var(name).map_or(usual, |said| {
        said.parse()
            .unwrap_or_else(|_| panic!("{name} isn't a count: {said}"))
    })
}

/// A session's id, as long as pi's are.
fn id(session: usize) -> String {
    format!(
        "0199e2c4-{:04x}-7{:03x}-9c1d-{session:012x}",
        session % 65_536,
        session % 4_096
    )
}

/// A quest's id, by its number.
fn quest(number: usize) -> String {
    format!("QEST-20261128-{number:06}")
}

/// A session as its log's first line tells of it.
fn session(number: usize, at: f64, kind: Option<&str>) -> Event {
    Event::Session {
        id: id(number),
        cwd: format!("/home/someone/src/a-host/someone/repo-{}", number % 40),
        at,
        kind: kind.map(str::to_owned),
        machine: (number % 5 == 4).then(|| format!("machine-{}", number % 3)),
    }
}

/// The session that takes turn `turn`: two times in five one of the
/// eight long sessions at work then, else one of the agents at work.
fn session_of(turn: usize) -> usize {
    let mixed = turn.wrapping_mul(2_654_435_761) >> 7;
    if mixed % 100 < 42 {
        LONG + turn / SET * 8 + mixed / 100 % 8
    } else {
        turn / APART + AT_ONCE - 1 - mixed / 100 % AT_ONCE
    }
}

/// The long session that began the run agent `agent` is of.
fn parent_of(agent: usize) -> usize {
    LONG + agent.saturating_sub(AT_ONCE - 1) * APART / SET * 8 + agent % 8
}

/// Turn `turn` of a session's, at `at`, as its log would add it: most
/// an agent's own, one in thirty rebuilding context it had.
fn turn_at(turn: usize, at: f64) -> Turn {
    let session = session_of(turn);
    let cause = match turn % 120 {
        0 => Some(Cause::Gap),
        13 => Some(Cause::Compaction),
        26 => Some(Cause::Fresh),
        33 => Some(Cause::Model),
        _ => None,
    };
    let dollars = 0.05 + 0.01 * f64::from(u8::try_from(turn % 37).unwrap_or(0));
    Turn {
        session: id(session),
        at,
        model: ["a-large-model", "a-middling-model", "another-s-model"][session % 3].into(),
        provider: "anthropic".into(),
        kind: match turn % 50 {
            7 => Kind::Compaction,
            11 | 31 => Kind::Side("advisor".into()),
            _ => Kind::Agent,
        },
        tokens: Tokens {
            input: 2_000.0,
            output: 600.0,
            cache_read: 80_000.0,
            cache_write: 3_000.0,
            cache_write_long: 0.0,
        },
        cost: Cost {
            cache_write: dollars / 4.0,
            output: dollars / 8.0,
            total: dollars,
            ..Cost::default()
        },
        quest: (!session.is_multiple_of(3)).then(|| quest(session % QUESTS)),
        budget: None,
        gap: cause.as_ref().map(|_| 900.0),
        rebuilt: 0.0,
        rebuilt_cost: if cause.is_some() { dollars / 2.0 } else { 0.0 },
        cause,
    }
}

/// Fills `history` with `turns` turns over the days before `NOW`, their
/// sessions and runs, the quests they are on, findings long cleared and
/// the feed's bill and cap, then lets the old turns go.
fn filled(history: &History, turns: usize) {
    history.db.execute_batch("BEGIN").expect("a transaction");
    let step = DAYS * DAY / f64::from(u32::try_from(turns).expect("a count of turns"));
    let (mut agents, mut long) = (0, 0);
    let mut runs = Vec::new();
    for turn in 0..turns {
        let at = NOW - DAYS * DAY + step * f64::from(u32::try_from(turn).unwrap_or(0));
        while agents < turn / APART + AT_ONCE {
            let kind = ["council", "fleet"][agents % 2];
            history
                .add_event(&session(agents, at, Some(kind)))
                .expect("an agent's session");
            runs.push(Run {
                run: format!("run-{:06}", agents / 4),
                agent: format!("a{}", agents % 4),
                kind: kind.into(),
                model: "a-middling-model".into(),
                persona: ["critic", "builder", "reader"][agents % 3].into(),
                parent: Some(id(parent_of(agents))),
                started: at,
                ended: Some(at + 2.0 * 3600.0),
                cost: 9.5,
                input: 0.0,
                output: 0.0,
                cache_read: 0.0,
                cache_write: 0.0,
                sessions: vec![id(agents)],
            });
            agents += 1;
        }
        while long < turn / SET * 8 + 8 {
            history
                .add_event(&session(LONG + long, at, None))
                .expect("a long session");
            long += 1;
        }
        history
            .add_event(&Event::Turn(turn_at(turn, at)))
            .expect("a turn");
    }
    spend_watch::runs::store(history, &runs).expect("the runs");
    let last = spend_watch::time::hour_of(NOW);
    let through = last - 36;
    history
        .db
        .execute_batch(&format!(
            "INSERT INTO billed SELECT 'proxy', 'warehouse', hour, 'pi', model, 'a-vendor',
                 '', '', '', 0, 0, 0, 0, SUM(cost) * 0.9, 0, {NOW}, '' FROM turn_hours
                 WHERE hour < {through} GROUP BY hour, model;
             WITH RECURSIVE hours (hour) AS
                 (SELECT {last} - 3680 UNION ALL SELECT hour + 1 FROM hours
                  WHERE hour < {through} - 1)
             INSERT INTO billed SELECT 'proxy', 'warehouse', hour, tool, model, 'a-vendor',
                 '', '', '', 0, 0, 0, 0, 0.5 + hour % 7, 0, {NOW}, '' FROM hours,
                 (SELECT 'an-editor' AS tool UNION ALL SELECT 'a-chat' UNION ALL SELECT 'a-shell'),
                 (SELECT 'a-large-model' AS model UNION ALL SELECT 'a-middling-model')
                 WHERE hour % 6 != 0;
             INSERT INTO billed SELECT 'proxy', 'meter', hour, 'all', model, 'a-vendor',
                 '', '', '', 0, 0, 0, 0, SUM(cost) * 0.95, 0, {NOW}, '' FROM turn_hours
                 WHERE hour >= {through} GROUP BY hour, model;
             INSERT INTO settled VALUES ('proxy', 'warehouse', {through});
             WITH RECURSIVE readings (at) AS
                 (SELECT {NOW} - 30 * 86400 UNION ALL SELECT at + 300 FROM readings
                  WHERE at < {NOW} - 300)
             INSERT INTO caps SELECT 'proxy', 'week', at, 'Week', 4000, 168, 900, 0.9, NULL,
                 'ok', NULL, 1, NULL, '', 'dollars', NULL FROM readings;
             WITH RECURSIVE old (n) AS
                 (SELECT 0 UNION ALL SELECT n + 1 FROM old WHERE n < 4775)
             INSERT INTO findings (key, detector, severity, title, detail, dollars, surprise,
                     started, updated, cleared)
                 SELECT 'waste:' || n, 'waste', 'note', 'Context rebuilt', 'long since', 1, 1,
                     {NOW} - 90 * 86400 + n * 600, {NOW} - 89 * 86400 + n * 600,
                     {NOW} - 88 * 86400 + n * 600 FROM old;
             WITH RECURSIVE known (n) AS
                 (SELECT 0 UNION ALL SELECT n + 1 FROM known WHERE n < {QUESTS} - 1)
             INSERT INTO quests SELECT printf('QEST-20261128-%06d', n), 'A quest ' || n,
                 'quest', NULL, 'active', '2026-11-28', '2026-12-16', n % 3, '[]' FROM known;
             COMMIT"
        ))
        .expect("a feed's bill and cap, the findings and the quests");
    let gone = spend_watch::aged::let_go_at_most(history, NOW, i64::MAX).expect("old turns go");
    // The pages the turns let go leave free are given back, as a history
    // that let them go a day at a time never held them all at once.
    history
        .db
        .execute_batch("VACUUM")
        .expect("the free pages given back");
    let sessions = agents + long;
    println!("filled with {turns} turns over {sessions} sessions, {gone} of them let go");
}

/// How many rows `history` holds in `table`.
fn rows(history: &History, table: &str) -> i64 {
    history
        .db
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .expect("a count of rows")
}

/// A config whose state is under `dir`, with the one feed the bill is of.
fn config(dir: &Path) -> Config {
    serde_json::from_value(serde_json::json!({
        "sessions": dir.join("sessions"), "runs": dir.join("runs"),
        "registry": dir.join("registry"), "quests": dir.join("quests"),
        "state": dir, "runtime": dir.join("runtime"), "zone": "America/Toronto",
        "notices": {"enable": true, "perWeek": 3, "daily": true}, "weeklyReport": true,
        "budgets": [
            {"name": "proxy", "label": "Your proxy cap", "kind": "cap",
             "whose": "employer", "default": true},
        ],
        "feeds": [{"name": "proxy", "label": "the AI proxy", "command": ["f"]}],
    }))
    .expect("a config")
}

/// Makes the harness's database at `runs`, holding the runs of the
/// history at `history` under the names the harness records them by.
fn recorded(history: &Path, runs: &Path) {
    let harness = rusqlite::Connection::open(runs).expect("a harness's database");
    harness
        .execute_batch(&format!(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE runs (run_id TEXT, subagent_id TEXT, kind TEXT, model TEXT,
                 persona TEXT, session_id TEXT, started_at INTEGER, ended_at INTEGER,
                 cost_total REAL, tokens_input INTEGER, tokens_output INTEGER,
                 tokens_cache_read INTEGER, tokens_cache_write INTEGER,
                 subagent_session_ids TEXT);
             ATTACH '{}' AS kept;
             INSERT INTO runs SELECT run, agent, kind, model, persona, parent,
                 CAST(started * 1000 AS INTEGER), CAST(ended * 1000 AS INTEGER), cost,
                 CAST(input AS INTEGER), CAST(output AS INTEGER),
                 CAST(cache_read AS INTEGER), CAST(cache_write AS INTEGER), sessions
                 FROM kept.runs;",
            history.display()
        ))
        .expect("the history's runs, as the harness records them");
}

fn main() {
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let dir = scratch.path();
    std::fs::create_dir_all(dir.join("runtime")).expect("a runtime folder");
    // The passes add turns, so they are made over a copy of what is
    // kept, which stays as it was filled for the next run to read.
    if let Some(kept) = std::env::var_os("PASS_HISTORY").map(std::path::PathBuf::from) {
        std::fs::create_dir_all(&kept).expect("the folder to keep a history in");
        let kept = kept.join("filled.db");
        if !kept.exists() {
            let history = History::open(&kept).expect("a history");
            filled(&history, count("PASS_TURNS", 3_900_000));
        }
        std::fs::copy(&kept, dir.join("history.db")).expect("a copy of the history kept");
    }
    let history = History::open(&dir.join("history.db")).expect("a history");
    if rows(&history, "turn_hours") == 0 {
        filled(&history, count("PASS_TURNS", 3_900_000));
    }
    let tables = [
        "turns",
        "turn_hours",
        "waste_hours",
        "aged_minutes",
        "sessions",
        "runs",
        "billed",
        "caps",
        "findings",
        "quests",
    ];
    for table in tables {
        println!("{table}: {} rows", rows(&history, table));
    }
    let pages = |what: &str| -> i64 {
        history
            .db
            .query_row(&format!("PRAGMA {what}"), [], |row| row.get(0))
            .expect("a pragma")
    };
    println!(
        "the history: {} pages of {} bytes, {} of them free",
        pages("page_count"),
        pages("page_size"),
        pages("freelist_count")
    );
    let config = config(dir);
    let (mut writer, mut desk, hub) = (Writer::new(), Quiet, Hub::new(0));
    let mut kept = Kept::default();
    let turns = rows(&history, "turns");
    let moved = count("PASS_MOVED", 5);
    // Naming a step from the stack costs more than most statements do,
    // so a run that is timed or profiled counts nothing.
    if std::env::var_os("PASS_UNCOUNTED").is_none() {
        counted(&history);
    }
    for made in 0..count("PASS_PASSES", 5) {
        let now = NOW + BETWEEN * f64::from(u32::try_from(made).unwrap_or(0));
        if made > 0 {
            for turn in 0..moved {
                let turn = usize::try_from(turns).unwrap_or(0) + made * moved + turn;
                let at = now - 200.0 + f64::from(u32::try_from(turn % 100).unwrap_or(0));
                history
                    .add_event(&Event::Turn(turn_at(turn, at)))
                    .expect("a turn");
            }
        }
        taken(&history);
        let began = Instant::now();
        if let Some(line) = spend_watch::aged::told(&history, now) {
            println!("{line}");
        }
        let told = Told {
            writer: &mut writer,
            desk: &mut desk,
            hub: &hub,
        };
        pass(&history, &config, told, &mut kept, now, &mut Steps::begun()).expect("a pass");
        let title = format!("pass {}, {moved} turns since the last", made + 1);
        said(&title, &taken(&history), began.elapsed().as_secs_f64());
    }
    let reads = count("PASS_HARNESS", 3);
    if reads > 0 {
        recorded(&dir.join("history.db"), &config.runs);
    }
    let mut runs = spend_watch::runs::Kept::default();
    for read in 0..reads {
        taken(&history);
        let began = Instant::now();
        spend_watch::daemon::harness(&history, &config, &mut runs);
        let title = format!("the harness, read {}", read + 1);
        said(&title, &taken(&history), began.elapsed().as_secs_f64());
    }
}
