//! What a picture of a long history holds in memory: the measure the
//! figures in `src/name.rs` and the guide's Pace are read from, kept so
//! the next change to what a picture holds can be read against them.
//!
//! ```sh
//! cargo run --release --example picture_memory
//! ```
//!
//! It fills a history in a scratch folder with `PICTURE_ROWS` hour rows
//! (263,634, home's on 2026-12-12) over `PICTURE_SESSIONS` sessions
//! (57,000) and reads the picture `PICTURE_PASSES` times (8), handing
//! each read what the one before kept (`Kept`: every hour's turns, the
//! weeks' waste and work, the shares rebuilt and the minutes a burn is
//! judged on), as a daemon's pass does. Before each read after the first
//! a minute passes
//! and one session spends a turn, so that read takes the newest hour
//! again and no other, as a pass does on a machine one session is working
//! on. After each it says what the process holds resident by `ps`, with
//! the picture held and with it let go: the guide's figures are the first
//! of the two.
//!
//! It is a picture's memory and no more of a daemon's: no log is read, no
//! detector runs and no status is written, and the history holds no turns
//! but the ones spent between reads, since its hour rows are written as
//! rows (`turn_hours` and `hour_moves`, by their columns as they stood on
//! 2026-12-12), not as the turns that make them. The crate's checks
//! compile it and none runs it, so a change to those two tables' columns
//! breaks it only when it is next run. Nothing is asserted: a figure
//! differs by machine and allocator, and is worth reading only beside the
//! one before a change, taken on the same machine.

use std::process::Command;
use std::time::Instant;

use spend_watch::config::Config;
use spend_watch::history::History;
use spend_watch::logs::{Cost, Event, Kind, Tokens, Turn};
use spend_watch::picture::{Kept, Picture};

/// The hours the rows are spread over: 120 days.
const SPAN: u32 = 120 * 24;

/// What this process holds resident, in megabytes.
fn resident() -> u64 {
    let out = Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .expect("ps runs");
    let kilobytes: u64 = String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .expect("ps says a number");
    kilobytes / 1024
}

/// The count the environment gives under `name`, or `usual` where it
/// gives none. One that isn't a count stops the run, so a figure is never
/// read as another size's.
fn count(name: &str, usual: u32) -> u32 {
    match std::env::var(name) {
        Ok(said) => said
            .parse()
            .unwrap_or_else(|_| panic!("{name} isn't a count: {said}")),
        Err(std::env::VarError::NotPresent) => usual,
        Err(std::env::VarError::NotUnicode(said)) => {
            panic!("{name} isn't a count: {}", said.to_string_lossy())
        }
    }
}

/// A session's id, as long as pi's are.
fn id(session: u32) -> String {
    format!(
        "0199e2c4-{:04x}-7{:03x}-9c1d-{session:012x}",
        session % 65_536,
        session % 4_096
    )
}

/// `sessions` sessions, four in five on one of 48 other machines, in
/// forty repos, each as its log's first line would add it.
fn sessions(history: &History, sessions: u32, now: f64) {
    for session in 0..sessions {
        history
            .add_event(&Event::Session {
                id: id(session),
                cwd: format!("/home/someone/src/a-host/someone/repo-{}", session % 40),
                at: now - 3_600.0 * f64::from(session % SPAN),
                kind: None,
                machine: (session % 5 != 0).then(|| format!("machine-{:05}", session % 60)),
            })
            .expect("a session");
    }
}

/// A turn of a quarter dollar the first session spends at `at`, as its
/// log would add it: the history marks its hour as moved.
fn spend(history: &History, at: f64) {
    history
        .add_event(&Event::Turn(Turn {
            session: id(0),
            at,
            model: "a-large-model".into(),
            provider: "anthropic".into(),
            kind: Kind::Agent,
            tokens: Tokens::default(),
            cost: Cost {
                total: 0.25,
                ..Cost::default()
            },
            quest: None,
            budget: None,
            gap: None,
            rebuilt: 0.0,
            rebuilt_cost: 0.0,
            cause: None,
        }))
        .expect("a turn");
}

/// `rows` hour rows, spread over the sessions and the span, on three
/// models and four kinds, two in three on a quest and half on a budget
/// their log names.
fn hours(history: &History, rows: u32, sessions: u32, now: f64) {
    let now_hour = spend_watch::time::hour_of(now);
    let models = ["a-large-model", "a-middling-model", "another-s-model"];
    let kinds = ["agent", "compaction", "side:advisor", "subagent:council"];
    for row in 0..rows {
        let session = row % sessions;
        let at = usize::try_from(row).expect("a row's number fits");
        history
            .db
            .execute(
                "INSERT INTO turn_hours
                 (hour, session, quest, model, kind, provider, budget, turns, cost)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'anthropic', ?6, 3, 0.25)",
                rusqlite::params![
                    now_hour - i64::from((row * 7) % SPAN),
                    id(session),
                    (row % 3 != 0).then(|| format!("QEST-20261128-{:06}", session % 900)),
                    models[at % models.len()],
                    kinds[at % kinds.len()],
                    (row % 2 == 0).then_some("proxy"),
                ],
            )
            .expect("an hour row");
    }
}

fn main() {
    let rows = count("PICTURE_ROWS", 263_634);
    let known = count("PICTURE_SESSIONS", 57_000).max(1);
    let passes = count("PICTURE_PASSES", 8);
    let dir = tempfile::tempdir().expect("a scratch folder");
    let history = History::open(&dir.path().join("history.db")).expect("a history");
    let began = spend_watch::time::now();
    println!("an empty history: {} MB resident", resident());
    history.db.execute_batch("BEGIN").expect("a transaction");
    sessions(&history, known, began);
    hours(&history, rows, known, began);
    history
        .db
        .execute_batch(
            "INSERT INTO hour_moves SELECT hour, ROW_NUMBER() OVER (ORDER BY hour)
             FROM (SELECT DISTINCT hour FROM turn_hours);
             COMMIT",
        )
        .expect("the hours said moved");
    println!(
        "filled, {rows} hour rows over {known} sessions: {} MB resident",
        resident()
    );
    let config: Config = serde_json::from_value(serde_json::json!({
        "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
        "state": "/none", "zone": "UTC",
        "budgets": [
            {"name": "proxy", "label": "Your proxy cap", "kind": "cap",
             "whose": "employer", "default": true},
        ],
    }))
    .expect("a config");
    let mut kept = Kept::default();
    for pass in 1..=passes {
        let now = began + 60.0 * f64::from(pass - 1);
        if pass > 1 {
            spend(&history, now);
        }
        let read = Instant::now();
        let picture = Picture::read_keeping(&history, &config, now, &mut kept).expect("a picture");
        println!(
            "pass {pass}: {} pieces in {:.2} s, {} MB resident with the picture held",
            picture.pieces.len(),
            read.elapsed().as_secs_f64(),
            resident()
        );
        drop(picture);
        println!("pass {pass}: {} MB resident with it let go", resident());
    }
}
