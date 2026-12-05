//! `mycelium balance --hours` read by the command itself from the lines
//! `--follow` kept: only the command reads the state folder, the clock
//! and the day files' names, so only this shows that an hour's figure
//! comes out of what a machine keeps, with no node asked.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};

/// A reading kept `minutes` ago, saying what the machines that cost money
/// carry where `paid` says so.
fn kept(minutes: i64, paid: Option<Value>) -> (jiff::Timestamp, Value) {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let mut reading = json!({
        "measures": "balance/2", "at": at.to_string(), "machines": [], "flags": [],
    });
    if let Some(paid) = paid {
        reading["paid"] = paid;
    }
    (at, reading)
}

/// Keeps `readings` under `state` as `--follow` does, a line each in
/// today's file.
fn keep(state: &Path, readings: &[Value]) {
    let folder = state.join("balance");
    std::fs::create_dir_all(&folder).expect("the balance folder");
    let day = jiff::Zoned::now().date();
    let mut file = std::fs::File::create(folder.join(format!("{day}.jsonl"))).expect("a day file");
    for reading in readings {
        writeln!(file, "{reading}").expect("a line kept");
    }
}

fn asked(state: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "balance"])
        .args(words)
        .arg("--state")
        .arg(state)
        .env("XDG_RUNTIME_DIR", state)
        .env("XDG_STATE_HOME", state)
        .output()
        .expect("mycelium runs")
}

/// What `ready` of four machines that cost money carry, `measured` of
/// them saying how busy their cores are and each how many sessions it
/// holds.
fn carried(ready: u32, measured: u32, cores: u32, busy: f64, sessions: u32) -> Value {
    json!({
        "machines": 4, "ready": ready, "stopped": 0, "measured": measured,
        "cores": cores, "cores_busy": busy, "holding": ready, "sessions": sessions,
    })
}

#[test]
fn an_hour_s_kept_readings_say_what_paid_machines_carried_over_it() {
    let made = tempfile::tempdir().expect("a temporary folder");
    let (_, before) = kept(90, Some(carried(4, 4, 384, 380.0, 40)));
    // Of the two that took work then, one didn't say how busy it was.
    let (first, one) = kept(50, Some(carried(2, 1, 96, 24.0, 4)));
    let (busiest, two) = kept(30, Some(carried(3, 3, 288, 144.0, 6)));
    let (_, silent) = kept(20, None);
    let (last, three) = kept(10, Some(carried(1, 1, 96, 24.0, 2)));
    keep(made.path(), &[before, one, two, silent, three]);

    let said = asked(made.path(), &["--hours", "1", "-o", "json"]);
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let line: Value = serde_json::from_slice(&said.stdout).expect("one JSON line");
    assert_eq!(
        line,
        json!({
            "measures": "balance/2", "hours": 1, "readings": 3,
            "from": first.to_string(), "to": last.to_string(),
            "mean": {
                "machines": 4.0, "ready": 2.0, "stopped": 0.0, "measured": 1.67,
                "cores": 160.0, "cores_busy": 64.0, "holding": 2.0, "sessions": 4.0,
            },
            "used": 0.4,
            "busiest": {"at": busiest.to_string(), "cores": 288, "cores_busy": 144.0},
        }),
        "the three readings of the hour that say it: not the one before it, nor the silent one"
    );

    let said = asked(made.path(), &["--hours", "1"]);
    let shown = String::from_utf8_lossy(&said.stdout);
    let at = busiest.strftime("%H:%MZ");
    assert_eq!(
        shown.trim_end(),
        format!(
            "work · the last hour, 3 readings: 4 machines cost money, 2 ready; \
             64 of 160 cores busy (40%) on the 1.7 that say, \
             at most 144 of 288 at {at}; 4 sessions"
        ),
        "a person reads the same in a line, and on how many where not all said"
    );
}

// A machine that doesn't say how many sessions it holds adds only those
// the mesh knows, so the count is a least: a mean of it read as exact
// would size the realm on sessions nobody counted.
#[test]
fn an_hour_s_sessions_are_a_least_where_a_machine_did_not_say_its_own() {
    let made = tempfile::tempdir().expect("a temporary folder");
    let mut silent = carried(2, 2, 192, 48.0, 6);
    silent["holding"] = json!(1);
    let (_, one) = kept(40, Some(silent));
    let (_, two) = kept(20, Some(carried(2, 2, 192, 48.0, 8)));
    keep(made.path(), &[one, two]);

    let said = asked(made.path(), &["--hours", "1", "-o", "json"]);
    let line: Value = serde_json::from_slice(&said.stdout).expect("one JSON line");
    assert_eq!(
        (&line["mean"]["holding"], &line["mean"]["sessions"]),
        (&json!(1.5), &json!(7.0)),
        "how many said their sessions is beside the sessions: {line}"
    );
    let said = asked(made.path(), &["--hours", "1"]);
    let shown = String::from_utf8_lossy(&said.stdout);
    assert!(
        shown.trim_end().ends_with("; at least 7 sessions"),
        "a person reads it as a least: {shown}"
    );
}

#[test]
fn an_hour_with_no_reading_that_says_it_fails_saying_what_keeps_them() {
    let made = tempfile::tempdir().expect("a temporary folder");
    let (_, silent) = kept(20, None);
    keep(made.path(), &[silent]);
    let said = asked(made.path(), &["--hours", "1"]);
    assert_eq!(said.status.code(), Some(1), "a unit sending it fails aloud");
    let why = String::from_utf8_lossy(&said.stderr);
    assert!(
        why.contains(
            "no reading kept in the last hour says what the machines that cost money carry"
        ) && why.contains("mycelium balance --follow"),
        "{why}"
    );
    // A room's node keeps no realm's balance, so the figure is asked of
    // the machine that follows it: said, or an empty room reads as a
    // fault of the realm's.
    assert!(
        why.contains("on the machine that runs it, and no other keeps any"),
        "{why}"
    );
}
