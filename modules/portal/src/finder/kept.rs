//! What a cell's preview says under its name and how it stands:
//! what its session is for, where its session says, and the three
//! lines it keeps above its prompt, each where its session says
//! one.
//!
//! What a session is for is its mission's purpose, as the node
//! says it of the session (mycelium's protocol, The Socket): one
//! line, which the node passes whole or not at all, so the preview
//! reads the session's own `mission` and never its presence's. It
//! is said on the row that stood empty over the three lines, named
//! `for` as they are named, so he reads what a cell is for where he
//! meets it and not in its conversation. A session that says none
//! leaves the row empty, as it was. A purpose longer than the
//! preview is cut at its end, as each of the three lines is.

use serde_json::Value;
use terminal_kit::layout::{cut, one_line, width};

use super::Inks;
use crate::frame::Frame;
use crate::lines;

/// What the preview says in place of a cell's three lines until the
/// node has said its session, and again once the node gives it no
/// more: lines that were read are shown as they are now or not at
/// all, and room left blank would read as a cell that says none.
const UNSEEN: &str = "its lines aren't read yet";

/// What the row calls what a session is for.
const FOR: &str = "for";

/// What a session is for, on one line, where the node says it of
/// the session `seen`: a word from outside, drawn as a title's is.
fn purpose(seen: &Value) -> Option<String> {
    let said = seen["mission"]["purpose"].as_str()?;
    Some(one_line(said).trim().to_owned()).filter(|said| !said.is_empty())
}

/// Draws what the session `seen` says of itself in a preview whose
/// first row is `top`, `across` squares from `first`: what it is for
/// on the third row and its three lines under it, or that they
/// aren't read where the node hasn't said its session.
pub(super) fn said(
    frame: &mut Frame,
    (first, top): (u16, u16),
    across: u16,
    seen: Option<&Value>,
    inks: &Inks,
) {
    let Some(seen) = seen else {
        let unseen = cut(UNSEEN, usize::from(across));
        frame.write(first, top + 3, &unseen, inks.muted, across);
        return;
    };
    // Each line's words start at one column, a gap past the longest of
    // the three lines' names, which what it is for is shorter than.
    let names = lines::KEPT.iter().map(|(_, name)| width(name));
    let names = names.max().unwrap_or(0);
    let from = first + u16::try_from(names).unwrap_or(0) + 2;
    let room = (first + across).saturating_sub(from);
    let mut line = |row: u16, name: &str, words: &str| {
        frame.write(first, row, name, inks.muted, across);
        frame.write(from, row, &cut(words, usize::from(room)), inks.text, room);
    };
    if let Some(purpose) = purpose(seen) {
        line(top + 2, FOR, &purpose);
    }
    let mut row = top + 3;
    for (field, name) in lines::KEPT {
        let Some(words) = seen["presence"]["strip"][field]["text"].as_str() else {
            continue;
        };
        line(row, name, words);
        row += 1;
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{Inks, UNSEEN, said};
    use crate::frame::Frame;
    use crate::theme::Theme;

    /// The six rows of a preview 40 squares across, two squares in,
    /// as a session `seen` so has them drawn.
    fn drawn(seen: Option<&Value>) -> Vec<String> {
        let mut frame = Frame::new(44, 6);
        let inks = Inks::of(&Theme::of(&[], &[]));
        said(&mut frame, (2, 0), 40, seen, &inks);
        (0..6)
            .map(|row| frame.row_text(row).trim_end().to_owned())
            .collect()
    }

    /// A session that says two of its lines, and the `mission` the
    /// node says of it.
    fn session(mission: &Value) -> Value {
        json!({
            "mission": mission,
            "presence": {
                "mission": {"purpose": "what its presence wrote, unjudged"},
                "strip": {
                    "landed": {"text": "The keys check is merged"},
                    "waitingOn": {"text": "Joel, to say which"},
                },
            },
        })
    }

    #[test]
    fn a_session_s_purpose_is_said_over_its_lines_and_named_as_they_are() {
        let mission = json!({"purpose": "Mend the bar at narrow widths",
            "end": {"when": "the bar holds at 76 columns"}});
        let rows = drawn(Some(&session(&mission)));
        let says = [
            "",
            "",
            "  for       Mend the bar at narrow widths",
            "  landed    The keys check is merged",
            "  waits on  Joel, to say which",
            "",
        ];
        assert_eq!(rows, says, "a purpose wasn't said over the lines");
    }

    #[test]
    fn a_session_that_says_no_purpose_leaves_its_row_empty_and_its_lines_where_they_were() {
        let none = [
            json!(null),
            json!({}),
            json!({"purpose": 7}),
            json!({"purpose": " \n "}),
            // Nothing a terminal is sent: no word is left to say.
            json!({"purpose": "\u{7}\u{200e}"}),
            json!("Mend the bar"),
        ];
        for mission in none {
            let rows = drawn(Some(&session(&mission)));
            let says = [
                "",
                "",
                "",
                "  landed    The keys check is merged",
                "  waits on  Joel, to say which",
                "",
            ];
            assert_eq!(rows, says, "{mission} was said as a purpose");
        }
    }

    #[test]
    fn a_purpose_longer_than_the_preview_is_cut_and_one_of_two_lines_is_said_on_one() {
        let long = "Keep the hourly build green\nand say so, whatever lands on main today";
        let rows = drawn(Some(&json!({"mission": {"purpose": long}})));
        assert_eq!(
            rows[2], "  for       Keep the hourly build green\u{2026}",
            "a long purpose wasn't cut at the preview's end"
        );
        assert_eq!(rows[3], "", "a session with no lines was said one");
    }

    #[test]
    fn a_session_the_node_hasn_t_said_is_said_unread_and_no_purpose() {
        let rows = drawn(None);
        assert_eq!(rows[2], "", "a purpose was said of a session not read");
        assert_eq!(rows[3], format!("  {UNSEEN}"), "it wasn't said unread");
    }
}
