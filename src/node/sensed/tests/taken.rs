//! That a line a room is told is one its source's reader may say, so
//! the room's node takes it as it takes its own reader's, on the
//! helpers of `rooms.rs`.

use super::rooms::{asked_by_its_link, told_to};
use super::*;

#[tokio::test]
async fn a_change_its_reader_ended_while_open_is_told_in_a_line_that_reader_takes() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let home = &shared.sensing.tray;
    told_to(&shared, "wren", &[TERN], 0);
    found(
        home,
        &[line(12, json!({"state": "open", "draft": "no"}))],
        2,
    );
    // Its reader says it is over with no state, as where it can no
    // longer be read, so it is held ended with the state it last had.
    let mut over = line(12, json!({}));
    over["ends"] = json!(true);
    assert_eq!(found(home, &[over], 3).moved, 1, "its ending is held");

    let lines = told_to(&shared, "wren", &[TERN], 0);

    // The room's node, a cell of which senses the change.
    let room = tray();
    let change = format!("{TERN}/12");
    room.stand(&one(&[&change]), 4_000);
    let taken = found(&room, &lines, 5);
    assert_eq!(
        (taken.moved, taken.refused),
        (1, 0),
        "a line is told as its source's reader says one, and that reader says no \
         change both open and ended, so the line told is one it takes: {lines:?}, {:?}",
        taken.why
    );
    assert_eq!(
        read(&room, 0)[0]["state"],
        "ended",
        "and the room's node holds the change as ended, as the node that told it does"
    );
}
