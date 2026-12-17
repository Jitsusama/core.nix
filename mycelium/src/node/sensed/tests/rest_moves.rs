//! What the tray appends between its whole writes: a home node's file
//! of a day of changes, 742 KB, went out whole each minute for the one
//! unit that moved in it. Past a whole write, only what moved is
//! appended beside it, and a node that starts again reads both.

use std::time::Duration;

use super::again::resting_tray;
use super::*;

/// Past the minute a tray leaves between two rests.
const MINUTE: Duration = Duration::from_secs(61);

/// The bytes at `name` in the receptors' folder of `dir`, empty where
/// nothing is there.
fn bytes(dir: &tempfile::TempDir, name: &str) -> Vec<u8> {
    fs::read(dir.path().join("receptors").join(name)).unwrap_or_default()
}

/// A tray holding changes 12 and 13 of tern, sensed by one cell, once
/// it first rested.
fn rested_with_two() -> (tempfile::TempDir, Tray) {
    let (dir, tray) = resting_tray();
    tray.stand(&one(&[TERN]), 1_000);
    let lines = [
        line(12, json!({"draft": "yes"})),
        line(13, json!({"draft": "yes", "title": "x".repeat(4_000)})),
    ];
    found(&tray, &lines, 2);
    assert_eq!(tray.rested(), None, "the first saying rests at once");
    (dir, tray)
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
    let (dir, tray) = rested_with_two();
    let whole = bytes(&dir, "sensed.json");
    tokio::time::advance(MINUTE).await;
    found(&tray, &[line(12, json!({"draft": "no"}))], 63);
    assert_eq!(tray.rested(), None, "the move rests");
    assert_eq!(
        bytes(&dir, "sensed.json"),
        whole,
        "the whole file is left as it was"
    );
    let appended = String::from_utf8(bytes(&dir, "sensed.moves")).expect("text");
    assert!(
        appended.contains("tern/12") && !appended.contains("tern/13"),
        "the appended file holds the unit that moved and not the one that didn't: {appended}"
    );
    assert!(
        appended.len() * 4 < whole.len(),
        "and is a part of the whole: {} of {} bytes",
        appended.len(),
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
    let (dir, tray) = rested_with_two();
    let first = bytes(&dir, "sensed.json");
    let mut at = 2;
    let mut written_whole = false;
    for round in 0..8 {
        tokio::time::advance(MINUTE).await;
        at += 61;
        let draft = format!("{round}{}", "y".repeat(2_000));
        found(&tray, &[line(12, json!({"draft": draft}))], at);
        assert_eq!(tray.rested(), None, "each move rests");
        if bytes(&dir, "sensed.json") != first {
            written_whole = true;
            break;
        }
    }
    assert!(
        written_whole,
        "the whole file is written again within 8 moves"
    );
    assert_eq!(
        bytes(&dir, "sensed.moves"),
        Vec::<u8>::new(),
        "and the appended file goes with what it held"
    );
}

#[tokio::test(start_paused = true)]
async fn moves_appended_beside_an_older_whole_file_are_passed_over() {
    let (dir, tray) = rested_with_two();
    tokio::time::advance(MINUTE).await;
    found(&tray, &[line(12, json!({"draft": "no"}))], 63);
    assert_eq!(tray.rested(), None, "the move is appended");
    let stale = bytes(&dir, "sensed.moves");
    found(&tray, &[line(12, json!({"draft": "maybe"}))], 64);
    tray.rest().expect("it rests whole");
    // A node that fell over between writing the whole file and taking
    // the appended one away leaves both.
    fs::write(dir.path().join("receptors/sensed.moves"), stale).expect("planted");
    assert_eq!(
        (
            moved_after_start(&dir, "maybe"),
            moved_after_start(&dir, "no")
        ),
        (0, 1),
        "the whole file's word stands over a move appended before it"
    );
}

#[tokio::test(start_paused = true)]
async fn a_torn_last_move_is_passed_over_and_those_before_it_are_read() {
    let (dir, tray) = rested_with_two();
    tokio::time::advance(MINUTE).await;
    found(&tray, &[line(12, json!({"draft": "no"}))], 63);
    assert_eq!(tray.rested(), None, "the move is appended");
    let mut torn = bytes(&dir, "sensed.moves");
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
