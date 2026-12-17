//! A read of a change older than the one kept: a reader answered by a
//! host's copies in turn may be answered by one behind the last, and
//! what it says then moved back, not on.

use super::*;

/// A line of `TERN/12` saying `comments` and when it was `updated`.
fn of(comments: u32, updated: &str) -> Value {
    line(12, json!({"comments": comments, "updated": updated}))
}

// A change read with 203 comments, updated 14:32:52Z, read 13 s
// later with 202, updated 14:26:38Z, then with 203 again, cost its
// cell three turns for one comment, as two reads of a source with
// copies may.
#[test]
fn a_read_older_than_the_one_kept_moves_nothing() {
    let tray = tray();
    let change = format!("{TERN}/12");
    tray.stand(&one(&[&change]), 1_000);
    found(&tray, &[of(203, "2026-12-16T14:32:52Z")], 2);
    let told = tray.seq();

    let older = found(&tray, &[of(202, "2026-12-16T14:26:38Z")], 15);
    assert_eq!(
        (older.moved, older.same),
        (0, 1),
        "a read updated before the one kept is said again, not moved"
    );
    assert_eq!(read(&tray, told), [json!(null); 0], "and nothing is told");

    let level = found(&tray, &[line(12, json!({"comments": 204}))], 30);
    assert_eq!(
        (
            level.moved,
            read(&tray, told)[0]["told"][0]["fields"]["comments"].clone()
        ),
        (1, json!("204")),
        "a read naming no time moves as ever, from what was kept"
    );
    let told = tray.seq();
    let same_second = found(&tray, &[of(205, "2026-12-16T14:32:52Z")], 45);
    assert_eq!(
        (
            same_second.moved,
            read(&tray, told)[0]["told"][0]["fields"]["comments"].clone()
        ),
        (1, json!("205")),
        "nor does one of the same second, which may hold what moved within it"
    );
}
