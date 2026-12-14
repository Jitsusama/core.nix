//! What a cell asks of him, on the row under the line as he comes to
//! it, in windows too narrow to say all of it beside the key.

use super::*;

/// A long ask, of 126 squares.
const LONG: &str = "Shall I land the change that renames the three old words across the node, \
                    the launcher and the map, or hold it for your read?";

/// Both times the cell's ask was longer than his window had room
/// for beside the key's name (56 squares and over 120, in a window
/// of 74), so the row said the ask and named no key. It is the
/// ask that is cut, at a whole word, and the key is named whatever
/// the ask's length.
#[test]
fn an_ask_too_long_for_the_row_is_cut_and_the_key_that_types_still_named() {
    let cut = "Shall I land the change that renames the three old\u{2026}";
    let asks = format!("{cut} \u{b7} i types to the cell");
    assert_eq!(
        asked_at_length(74),
        asks,
        "a long ask as he comes to its cell"
    );
}

/// A window with room for under sixteen squares of the ask beside
/// the key's name says the ask alone, as it did: what the cell
/// wants of him came first.
#[test]
fn a_window_too_narrow_for_an_ask_and_the_key_says_the_ask_alone() {
    let least = "Shall I land\u{2026} \u{b7} i types to the cell";
    assert_eq!(
        asked_at_length(38),
        least,
        "with sixteen squares for the ask"
    );
    let alone = "Shall I land the change that renames\u{2026}";
    assert_eq!(
        asked_at_length(37),
        alone,
        "with fifteen squares for the ask"
    );
}

/// What the row under the line says as he comes to a cell whose ask
/// is far longer than a window of `columns` has room for.
fn asked_at_length(columns: u16) -> String {
    under(&come_to_one_that_asks(columns, LONG))
}

/// A window of `columns` that has just come to a cell that `asks`.
fn come_to_one_that_asks(columns: u16, asks: &str) -> Opened {
    let mut opened = opened_in(ONCE, (columns, 15));
    opened.until("ready");
    opened.gives();
    let mut lanes = says("NEARBY", "lanes Are Woven", "needs-you");
    lanes["asks"] = json!(asks);
    node_says(&mut opened, &[lanes]);
    opened.waits(&[]);
    let at = Instant::now() + Duration::from_secs(60);
    opened.struck_at(KeyCode::Char('n'), KeyModifiers::ALT, at);
    opened.hears_joined("NEARBY", "echo at NEARBY; sleep 30");
    opened.until("at NEARBY");
    opened
}
