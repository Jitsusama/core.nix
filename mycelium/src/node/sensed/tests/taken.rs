//! That a line an agents' machine is told is one its source's reader may
//! say, so the machine's node takes it as it takes its own reader's, on the
//! helpers of `machines.rs`: a change held with a state its ending
//! disagrees with is told without that state.

use super::machines::{asked_by_its_link, told_to};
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
    let change = format!("{TERN}/12");
    let going = json!({"state": "open", "draft": "no"});
    assert_eq!(
        told_to(&shared, "wren", &[TERN], 0),
        [json!({"unit": change, "fields": going, "ends": false})],
        "an open change going on is told with its state, which its ending agrees with"
    );
    // Its reader says it is over with no state, as where it can no
    // longer be read, so it is held ended with the state it last had.
    let mut over = line(12, json!({}));
    over["ends"] = json!(true);
    assert_eq!(found(home, &[over], 3).moved, 1, "its ending is held");

    let lines = told_to(&shared, "wren", &[TERN], 0);

    assert_eq!(
        lines,
        [json!({"unit": change, "fields": {"draft": "no"}, "ends": true})],
        "it is told without the state its ending disagrees with, and every other \
         field whole"
    );
    // The machine's node, a cell of which senses the change.
    let machine = tray();
    machine.stand(&one(&[&change]), 4_000);
    let taken = found(&machine, &lines, 5);
    assert_eq!(
        (taken.moved, taken.refused),
        (1, 0),
        "a line is told as its source's reader says one, and that reader says no \
         change both open and ended, so the line told is one it takes: {lines:?}, {:?}",
        taken.why
    );
    assert_eq!(
        read(&machine, 0)[0]["state"],
        "ended",
        "and the room's node holds the change as ended, as the node that told it does"
    );
}

#[tokio::test]
async fn a_change_a_file_at_rest_held_merged_and_going_on_is_told_in_a_line_its_reader_takes() {
    let dir = tempfile::tempdir().expect("a folder");
    // No reader's line has a node hold a change so: only a file at
    // rest does, one planted or mended by hand.
    let folder = dir.path().join("receptors");
    fs::create_dir(&folder).expect("made");
    let mut rested = line(12, json!({"state": "merged", "draft": "no"}));
    rested["ends"] = json!(false);
    rested["said"] = json!(1);
    let rested = json!({"seq": 1, "units": [rested]});
    fs::write(folder.join("sensed.json"), rested.to_string()).expect("written");
    let shared = asked_by_its_link(dir.path());

    // What rested is told a worker once a receptor says it again,
    // and a line that says no state leaves it as the file held it.
    assert_eq!(told_to(&shared, "wren", &[TERN], 0), [json!(null); 0]);
    let again = found(&shared.sensing.tray, &[line(12, json!({"draft": "no"}))], 2);
    assert_eq!((again.same, again.moved), (1, 0), "as it rested");
    let lines = told_to(&shared, "wren", &[TERN], 0);

    let change = format!("{TERN}/12");
    assert_eq!(
        lines,
        [json!({"unit": change, "fields": {"draft": "no"}, "ends": false})],
        "its reader says no change merged and going on, so it is told without the \
         state its ending disagrees with"
    );
    let machine = tray();
    machine.stand(&one(&[&change]), 4_000);
    let taken = found(&machine, &lines, 5);
    assert_eq!(
        (taken.moved, taken.refused),
        (1, 0),
        "and the line told is one the room's node takes: {:?}",
        taken.why
    );
}
