//! What the tray appends between its whole writes: a home node's file
//! of a day of changes, 742 KB, went out whole each minute for the one
//! unit that moved in it. Past a whole write, only what moved is
//! appended beside it, and a node that starts again reads both.

use std::time::Duration;

use super::again::resting_tray;
use super::*;

/// Past the minute a tray leaves between two rests.
const MINUTE: Duration = Duration::from_secs(61);

/// How many changes of tern a tray holds beside change 12, so its
/// whole file is many times a line of one move and its record.
const OTHERS: u32 = 400;

/// The most moves of change 12 that are appended before the whole
/// file is written again: each line holds the change and its record,
/// about a ninth of the whole file.
const MOST_APPENDED: u32 = 24;

/// The bytes at `name` in the receptors' folder of `dir`, empty where
/// nothing is there.
fn bytes(dir: &tempfile::TempDir, name: &str) -> Vec<u8> {
    fs::read(dir.path().join("receptors").join(name)).unwrap_or_default()
}

/// A tray holding change 12 of tern and [`OTHERS`] more, each a
/// draft, sensed by one cell, once it first rested.
fn rested_with_many() -> (tempfile::TempDir, Tray) {
    let (dir, tray) = resting_tray();
    tray.stand(&one(&[TERN]), 1_000);
    let lines: Vec<Value> = std::iter::once(12)
        .chain(100..100 + OTHERS)
        .map(|number| line(number, json!({"draft": "yes"})))
        .collect();
    found(&tray, &lines, 2);
    assert_eq!(tray.rested(), None, "the first saying rests at once");
    (dir, tray)
}

/// Change 12 said to hold `draft` at `at`, past a minute, and the
/// tray put to rest.
async fn moved_and_rested(tray: &Tray, draft: &str, at: i64) {
    tokio::time::advance(MINUTE).await;
    let moved = found(tray, &[line(12, json!({"draft": draft}))], at).moved;
    assert_eq!(moved, 1, "change 12 moves to {draft}");
    assert_eq!(tray.rested(), None, "the move rests");
}

/// The units each line appended in `dir` holds, in turn.
fn appended_units(dir: &tempfile::TempDir) -> Vec<String> {
    let appended = String::from_utf8(bytes(dir, "sensed.moves")).expect("text");
    let lines = appended.lines().filter(|line| !line.is_empty());
    let lines = lines.map(|line| serde_json::from_str::<Value>(line).expect("a line of JSON"));
    lines
        .flat_map(|line| {
            let units = line["units"].as_array().cloned().unwrap_or_default();
            let units = units.into_iter().map(|unit| unit["unit"].clone());
            units.map(|unit| unit.as_str().unwrap_or_default().to_owned())
        })
        .collect()
}

/// How many units a node that starts in `dir` tells as moved once
/// change 12 is said to hold `draft`, as it rested or otherwise.
fn moved_after_start(dir: &tempfile::TempDir, draft: &str) -> usize {
    let (again, why) = Tray::at(Some(&dir.path().join("receptors")));
    assert_eq!(why, None, "what rested is a tray's");
    again.stand(&one(&[TERN]), 10_000);
    found(&again, &[line(12, json!({"draft": draft}))], 10_001).moved
}

#[tokio::test(start_paused = true)]
async fn a_move_past_a_whole_write_is_appended_alone_and_read_at_a_start() {
    let (dir, tray) = rested_with_many();
    let whole = bytes(&dir, "sensed.json");
    moved_and_rested(&tray, "no", 63).await;
    assert_eq!(
        bytes(&dir, "sensed.json"),
        whole,
        "the whole file is left as it was"
    );
    assert_eq!(
        appended_units(&dir),
        [format!("{TERN}/12")],
        "the appended line holds the unit that moved and no other"
    );
    let appended = bytes(&dir, "sensed.moves").len();
    assert!(
        appended * 4 < whole.len(),
        "and is a part of the whole: {appended} of {} bytes",
        whole.len()
    );
    assert_eq!(
        (
            moved_after_start(&dir, "no"),
            moved_after_start(&dir, "yes")
        ),
        (0, 1),
        "a node that starts again holds the move, so only the other draft moves"
    );
}

#[tokio::test(start_paused = true)]
async fn a_tray_whose_appended_moves_pass_its_whole_file_writes_whole_again() {
    let (dir, tray) = rested_with_many();
    let first = bytes(&dir, "sensed.json");
    let mut appended = 0;
    for round in 0..MOST_APPENDED {
        let draft = if round % 2 == 0 { "no" } else { "yes" };
        moved_and_rested(&tray, draft, 63 + 61 * i64::from(round)).await;
        if bytes(&dir, "sensed.json") != first {
            break;
        }
        appended += 1;
    }
    assert!(
        (1..MOST_APPENDED).contains(&appended),
        "the whole file is written again once some moves are appended past it, \
         not {appended} of {MOST_APPENDED}"
    );
    assert_eq!(
        bytes(&dir, "sensed.moves"),
        Vec::<u8>::new(),
        "and the appended file goes with what it held"
    );
}

#[tokio::test(start_paused = true)]
async fn moves_appended_beside_an_older_whole_file_are_passed_over() {
    let (dir, tray) = rested_with_many();
    moved_and_rested(&tray, "no", 63).await;
    let stale = bytes(&dir, "sensed.moves");
    assert!(!stale.is_empty(), "the move is appended");
    found(&tray, &[line(12, json!({"draft": "yes"}))], 64);
    tray.rest().expect("it rests whole");
    // A node that fell over between writing the whole file and taking
    // the appended one away leaves both.
    fs::write(dir.path().join("receptors/sensed.moves"), stale).expect("planted");
    assert_eq!(
        (
            moved_after_start(&dir, "yes"),
            moved_after_start(&dir, "no")
        ),
        (0, 1),
        "the whole file's word stands over a move appended before it"
    );
}

#[tokio::test(start_paused = true)]
async fn a_torn_last_move_is_passed_over_and_those_before_it_are_read() {
    let (dir, tray) = rested_with_many();
    moved_and_rested(&tray, "no", 63).await;
    let mut torn = bytes(&dir, "sensed.moves");
    assert!(!torn.is_empty(), "the move is appended");
    torn.extend_from_slice(b"{\"on\":");
    fs::write(dir.path().join("receptors/sensed.moves"), torn).expect("planted");
    assert_eq!(
        (
            moved_after_start(&dir, "no"),
            moved_after_start(&dir, "yes")
        ),
        (0, 1),
        "the whole move before the torn one is held"
    );
}
