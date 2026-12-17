//! Where the list puts a cell that wants him only to have seen a look
//! that asks nothing. The key that goes to the next cell that needs him
//! passes such a cell, and the list's first row is the cell that key
//! goes to (docs/design.md, one order): so the list places it among the
//! cells that don't need him, and marks it as a look and not as a wait.
//! A window opened once the waits were read holds the looks read with
//! them, so it passes such a cell from its first key.

use super::passed::{NEXT, counted, points_at, waited};
use super::*;

/// A session as the node lists one that asks him a question since
/// `time` of the day the looks here are raised on.
fn asks(id: &str, time: &str) -> Value {
    json!({"key": format!("session:{id}"), "wants": {"kind": "question",
        "since": format!("2026-12-08T{time}Z"), "said": "Which?"}})
}

#[test]
fn a_window_opened_with_the_waits_read_passes_a_cell_read_with_them_as_only_showing_a_look() {
    let mut opens = opens_on(ONCE, Came::Named);
    let seen = json!([{"value": "seen"}]);
    let there = points_at("s2", "file", "/work/notes/changed.md", &seen);
    let shows = crate::looks::shows::only(&cells::wants(&opens.held), &[there]);
    assert_eq!(shows.len(), 1, "the mirror's look wasn't read: {shows:?}");
    opens.waits = Some((Waits::new(), shows));
    let mut opened = window_on(opens, (60, 15));
    opened.until("ready");
    // The node is asked nothing more: what was read before the
    // window opened is what it goes by.
    assert_eq!(
        counted(&opened),
        "",
        "a cell read as asking nothing was counted"
    );
    opened.struck_at(NEXT.0, NEXT.1, Instant::now() + Duration::from_secs(60));
    let none = "next asked for a cell that asks nothing of him";
    assert_eq!(opened.asked(), [""; 0], "{none}");
    said_in_normal(&opened, "no other cell needs you");
}

#[test]
fn a_bare_portal_opens_on_no_cell_that_only_shows_and_its_own_cell_stands_as_the_node_says() {
    let held = held("moving");
    let seen = json!([{"value": "seen"}]);
    let there = points_at("s2", "file", "/work/notes/changed.md", &seen);
    let shows = crate::looks::shows::only(&cells::wants(&held), &[there]);
    let opens = |shows: &[crate::looks::Look], last| {
        let read = (Waits::new(), shows.to_vec());
        let joins = |cell: &Cell| Ok(Ok(cell.address.clone()));
        let opening = crate::looks::shows::opening(&held, Some(&read), last, joins);
        let opening = opening.expect("a cell is held");
        (opening.joins, opening.chooses, opening.cell.standing)
    };
    // Asking, the mirror is the cell to open, with no list over it.
    let asks = ("MIRROR".to_owned(), false, Standing::NeedsYou);
    assert_eq!(opens(&[], None), asks, "a cell that asks");
    // Only showing, it's opened for nothing: the list floats over
    // the first cell listed, for him to choose from.
    let (_, chooses, _) = opens(&shows, None);
    assert!(chooses, "a look that asks nothing opened its cell");
    // Where it's the cell he was in last it opens as that, and the
    // window's own cell is as the node says it, not as a list does.
    assert_eq!(opens(&shows, Some("MIRROR")), asks, "the cell he left");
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
