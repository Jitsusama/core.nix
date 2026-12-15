//! What stands of a record's file a worker's writer emptied and
//! wrote after, while the two ends talked between the two.

use super::*;

const NOTES: &str = "attachments/notes.md";
const BEFORE: &str = "the last run's output\n";
const AFTER: &str = "this run's output\n";

/// skiff and tern, lent the quest to write, each holding [`BEFORE`]
/// as [`NOTES`], with each one's end of their link.
fn both_holding_the_last_run() -> (Machine, Machine, Exchange, Exchange) {
    let (skiff, tern, mut near, mut far) = lent("tern", "# A Quest\n", &journey_of(&[]));
    skiff.write(NOTES, BEFORE);
    talk(&mut near, &mut far);
    assert_eq!(
        tern.read(NOTES).as_deref(),
        Some(BEFORE),
        "wanted tern holding skiff's copy before anything is emptied"
    );
    (skiff, tern, near, far)
}

// A writer that empties the file, lets it go, and opens it anew for
// its write: what it writes then stands on the worker and comes home.
#[test]
fn what_is_written_into_a_file_emptied_and_opened_anew_stands() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    tern.write(NOTES, "");
    talked_out(&mut near, &mut far);
    tern.write(NOTES, AFTER);
    talked_out(&mut near, &mut far);
    assert_eq!(
        (tern.read(NOTES).as_deref(), skiff.read(NOTES).as_deref()),
        (Some(AFTER), Some(AFTER)),
        "wanted what was written after the emptying on tern and on skiff"
    );
}

// A file a worker makes holding nothing, where home holds none of
// that name, cuts nothing: it is taken as any new file is.
#[test]
fn a_file_a_worker_makes_empty_where_home_holds_none_is_taken() {
    const MADE: &str = "attachments/made.md";
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    tern.write(MADE, "");
    talked_out(&mut near, &mut far);
    assert_eq!(
        skiff.read(MADE).as_deref(),
        Some(""),
        "wanted the empty file tern made taken by skiff, which held none of that name"
    );
}
