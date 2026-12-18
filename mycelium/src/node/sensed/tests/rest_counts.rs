//! What a move appends of the records a tray holds: a record rests at
//! the node's count, which moves at each move of any unit, and a line
//! of moves held every record whose count alone moved, a hundred of
//! them each minute on a home node. A line holds only the records
//! that moved past that count, and a node that starts again lays the
//! line's count on each other record it holds, so none is newly taken.

use std::time::Duration;

use super::again::resting_tray;
use super::*;

/// Past the minute a tray leaves between two rests.
const MINUTE: Duration = Duration::from_secs(61);

/// How many cells beside AAAAAA each sense a change of their own.
const OTHERS: u32 = 40;

/// The session of each record each line appended in `dir` holds, in
/// turn.
fn appended_records(dir: &tempfile::TempDir) -> Vec<String> {
    let appended = fs::read(dir.path().join("receptors/sensed.moves")).unwrap_or_default();
    let appended = String::from_utf8(appended).expect("text");
    let lines = appended.lines().filter(|line| !line.is_empty());
    let lines = lines.map(|line| serde_json::from_str::<Value>(line).expect("a line of JSON"));
    lines
        .flat_map(|line| {
            let records = line["records"].as_array().cloned().unwrap_or_default();
            let sessions = records.into_iter().map(|record| record["session"].clone());
            sessions.map(|session| session.as_str().unwrap_or_default().to_owned())
        })
        .collect()
}

/// Change 12 said to hold `fields` at second `at`, past a minute, and
/// the tray put to rest.
async fn moved_and_rested(tray: &Tray, fields: Value, at: i64) {
    tokio::time::advance(MINUTE).await;
    let moved = found(tray, &[line(12, fields)], at).moved;
    assert_eq!(moved, 1, "change 12 moves");
    assert_eq!(tray.rested(), None, "the move rests");
}

#[tokio::test(start_paused = true)]
async fn a_move_appends_the_records_it_told_and_none_whose_count_alone_moved() {
    let (dir, tray) = resting_tray();
    let mut each: BTreeMap<String, Cell> = (0..OTHERS)
        .map(|at| {
            let sense = format!("{TERN}/{}", 100 + at);
            (format!("c{at:05}"), cell(&format!("C{at:05}"), &[&sense]))
        })
        .collect();
    let twelve = format!("{TERN}/12");
    each.insert("aaaaaa".to_owned(), cell("AAAAAA", &[&twelve]));
    tray.stand(&each, 1_000);
    let lines: Vec<Value> = std::iter::once(12)
        .chain(100..100 + OTHERS)
        .map(|number| line(number, json!({"checks": "pending"})))
        .collect();
    found(&tray, &lines, 2);
    assert_eq!(tray.rested(), None, "the first saying rests whole");
    moved_and_rested(&tray, json!({"checks": "passing"}), 63).await;
    assert_eq!(
        appended_records(&dir),
        ["aaaaaa"],
        "the line holds the record told of the move, and none of the {OTHERS} others"
    );
}

#[tokio::test(start_paused = true)]
async fn a_record_left_out_of_a_line_is_taken_up_again_at_the_lines_count() {
    let (dir, tray) = resting_tray();
    let state = format!("{TERN}/12 on=state");
    let checks = format!("{TERN}/12 on=checks");
    let both = || {
        cells(&[
            ("aaaaaa", cell("AAAAAA", &[&state])),
            ("bbbbbb", cell("BBBBBB", &[&checks])),
        ])
    };
    tray.stand(&both(), 1_000);
    found(
        &tray,
        &[line(12, json!({"state": "open", "checks": "pending"}))],
        2,
    );
    assert_eq!(tray.rested(), None, "the first saying rests whole");
    moved_and_rested(&tray, json!({"checks": "passing"}), 63).await;
    assert_eq!(
        appended_records(&dir),
        ["bbbbbb"],
        "the line holds BBBBBB's record, told of the checks, and not AAAAAA's, which only \
         rests at a later count"
    );
    let (again, why) = Tray::at(Some(&dir.path().join("receptors")));
    assert_eq!(why, None, "what rested is a tray's");
    let said = again.stand(&both(), 70_000);
    let line = said.first().expect("said once none waits");
    let went = "started: 2, of them taken up as rested 2, newly taken 0, let go untaken 0, \
                not ones a node rests 0";
    assert!(
        line.ends_with(went),
        "AAAAAA's record rests at the line's count, past the checks' move, so it is taken \
         up as it stood rather than newly taken and told how things stand: {line}"
    );
}
