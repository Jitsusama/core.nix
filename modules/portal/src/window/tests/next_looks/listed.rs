//! Where the list puts a cell that wants him only to have seen a look
//! that asks nothing. The key that goes to the next cell that needs him
//! passes such a cell, and the list's first row is the cell that key
//! goes to (docs/design.md, one order): so the list places it among the
//! cells that don't need him, and marks it as a look and not as a wait.

use super::passed::{points_at, waited};
use super::*;

/// A session as the node lists one that asks him a question since
/// `time` of the day the looks here are raised on.
fn asks(id: &str, time: &str) -> Value {
    json!({"key": format!("session:{id}"), "wants": {"kind": "question",
        "since": format!("2026-12-08T{time}Z"), "said": "Which?"}})
}

#[test]
fn the_list_puts_a_cell_that_only_shows_a_look_after_those_that_need_him_and_marks_it_so() {
    let mut opened = opened_in(ONCE, (80, 15));
    let marks = [("waitsOnJoel", "W"), ("look", "L"), ("running", "R")];
    opened.window.theme = Theme::of(&[], &marks);
    opened.until("ready");
    node_says(
        &mut opened,
        &[says("NEARBY", "Lanes Are Woven", "needs-you")],
    );
    // The mirror has waited longest, and only for him to have seen
    // a file on its own machine; the lanes ask him a question.
    let seen = json!([{"value": "seen"}]);
    let there = points_at("s2", "file", "/work/notes/changed.md", &seen);
    waited(&mut opened, &[there, asks("NEARBY", "12:00:00")]);
    opened.finds();
    let rows = floated(&opened);
    let at = |name: &str| {
        let at = rows.iter().position(|row| row.contains(name));
        at.unwrap_or_else(|| panic!("no row lists {name}: {rows:?}"))
    };
    let (lanes, mirror) = (at("Lanes Are Woven"), at("The Mirror Builds"));
    assert!(
        lanes < mirror,
        "the cell that only shows a look is listed before one that asks: {rows:?}"
    );
    assert!(
        rows[lanes].contains("W ") && !rows[mirror].contains("W "),
        "the one that asks isn't the one marked as waiting on him: {rows:?}"
    );
    assert!(
        rows[mirror].contains("L "),
        "{:?} isn't marked as a look",
        rows[mirror]
    );
}
