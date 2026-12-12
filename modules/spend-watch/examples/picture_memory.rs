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
//! (57,000), reads the picture `PICTURE_PASSES` times (8) as a daemon's
//! passes do, keeping what a daemon keeps between them, and says after
//! each what the process holds resident by `ps`. Nothing is asserted and
//! no gate runs it: a figure differs by machine and allocator, and is
//! worth reading only beside the one before a change.

use std::process::Command;
use std::time::Instant;

use spend_watch::config::Config;
use spend_watch::history::History;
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

/// The count the environment gives under `name`, else `usual`.
fn count(name: &str, usual: u32) -> u32 {
    std::env::var(name)
        .ok()
        .and_then(|said| said.parse().ok())
        .unwrap_or(usual)
}

/// A session's id, as long as pi's are.
fn id(session: u32) -> String {
    format!(
        "0199e2c4-{:04x}-7{:03x}-9c1d-{session:012x}",
        session % 65_536,
        session % 4_096
    )
}

/// `sessions` sessions, four in five on one of sixty other machines, in
/// forty repos.
fn sessions(history: &History, sessions: u32, now: f64) {
    for session in 0..sessions {
        let machine = (session % 5 != 0).then(|| format!("machine-{:05}", session % 60));
        history
            .db
            .execute(
                "INSERT INTO sessions (id, cwd, repo, started, kind, name, machine)
                 VALUES (?1, ?2, ?3, ?4, NULL, NULL, ?5)",
                rusqlite::params![
                    id(session),
                    format!("/home/someone/src/a-host/someone/repo-{}", session % 40),
                    format!("a-host/someone/repo-{}", session % 40),
                    now - 3_600.0 * f64::from(session % SPAN),
                    machine,
                ],
            )
            .expect("a session");
    }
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
    let now = spend_watch::time::now();
    println!("an empty history: {} MB resident", resident());
    history.db.execute_batch("BEGIN").expect("a transaction");
    sessions(&history, known, now);
    hours(&history, rows, known, now);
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
        let began = Instant::now();
        let picture = Picture::read_keeping(&history, &config, now, &mut kept).expect("a picture");
        println!(
            "pass {pass}: {} pieces in {:.2} s, {} MB resident with the picture held",
            picture.pieces.len(),
            began.elapsed().as_secs_f64(),
            resident()
        );
        drop(picture);
        println!("pass {pass}: {} MB resident with it let go", resident());
    }
}
