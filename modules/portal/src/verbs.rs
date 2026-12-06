//! The leader's verbs: a float over the cell that names each key the
//! leader takes, once the leader has waited as long as his editor's
//! list of keys does (docs/design.md, Vi's Keys: which-key lists what
//! can follow after 200 ms). It is laid as that list is, and as the
//! finder is: in the window's middle, on the floats' shade with a step
//! of it round its words, never a line round it and nothing dimmed
//! behind it, each key in the accent with its verb beside it and what
//! the verb does after that. A window too narrow for what each does
//! names the keys and verbs alone, and one too small for those says
//! them on the portal's line.

use std::time::Duration;

use terminal_kit::layout::width;

use crate::finder::{AROUND, Inks, STEP};
use crate::frame::Frame;
use crate::theme::Theme;

/// How long the leader waits before its verbs are named.
pub const WAITS: Duration = Duration::from_millis(200);

/// Each key the leader takes, its verb, and what the verb does.
pub const VERBS: [(char, &str, &str); 4] = [
    ('b', "back", "the cell shown before"),
    ('f', "find", "any cell, by name"),
    ('n', "next", "the next cell that needs you"),
    ('w', "close", "leaves the cell running"),
];

/// The squares of shade between a key and its verb, and between a verb
/// and what it does.
const GAP: u16 = 2;

/// The verbs as the portal's line says them: each key and its verb.
pub fn on_a_line() -> Vec<String> {
    VERBS
        .iter()
        .map(|(key, verb, _)| format!("{key} {verb}"))
        .collect()
}

/// Where the float lies, and what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Laid {
    /// The float's first square and row, and its size.
    left: u16,
    top: u16,
    across: u16,
    down: u16,
    /// The squares the widest verb takes.
    verb: u16,
    /// Whether there's room to say what each verb does.
    does: bool,
}

/// The squares the widest of some words takes.
fn widest(words: impl Iterator<Item = &'static str>) -> u16 {
    let widest = words.map(width).max().unwrap_or(0);
    u16::try_from(widest).unwrap_or(u16::MAX)
}

/// Lays the float in a window of `columns` whose cell has `rows`: as
/// wide as its words and as tall as its verbs, in the middle, with the
/// cell showing on every side. A narrow window gives up what each verb
/// does, and none is laid where the keys and verbs alone wouldn't fit.
fn laid(columns: u16, rows: u16) -> Option<Laid> {
    let room = (
        columns.checked_sub(2 * (AROUND.0 + STEP.0))?,
        rows.checked_sub(2 * (AROUND.1 + STEP.1))?,
    );
    let listed = u16::try_from(VERBS.len()).unwrap_or(u16::MAX);
    let verb = widest(VERBS.iter().map(|(_, verb, _)| *verb));
    let named = 1 + GAP + verb;
    let whole = named + GAP + widest(VERBS.iter().map(|(_, _, does)| *does));
    if room.0 < named || room.1 < listed {
        return None;
    }
    let does = room.0 >= whole;
    let across = if does { whole } else { named } + 2 * STEP.0;
    let down = listed + 2 * STEP.1;
    Some(Laid {
        left: (columns - across) / 2,
        top: (rows - down) / 2,
        across,
        down,
        verb,
        does,
    })
}

/// Draws the float over the cell's `rows` rows of the frame, and says
/// whether it did: it draws nothing where the window has no room.
pub fn draw(frame: &mut Frame, rows: u16, theme: &Theme) -> bool {
    let Some(laid) = laid(frame.columns, rows) else {
        return false;
    };
    let inks = Inks::of(theme);
    for row in laid.top..laid.top + laid.down {
        frame.fill(laid.left, row, laid.across, inks.shade);
    }
    let first = laid.left + STEP.0;
    let named = first + 1 + GAP;
    let said = named + laid.verb + GAP;
    for (row, (key, verb, does)) in (laid.top + STEP.1..).zip(VERBS) {
        frame.write(first, row, &key.to_string(), inks.accent, 1);
        frame.write(named, row, verb, inks.text, laid.verb);
        if laid.does {
            let room = laid.left + laid.across - STEP.0 - said;
            frame.write(said, row, does, inks.muted, room);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use crossterm::style::Color;

    use super::*;
    use crate::frame::Held;

    /// The frame's rows as the float over an empty cell draws them, and
    /// whether it was drawn.
    fn drawn(columns: u16, rows: u16) -> (Vec<String>, bool) {
        let mut frame = Frame::new(columns, rows + 1);
        let drew = draw(&mut frame, rows, &Theme::of(&[], &[]));
        ((0..=rows).map(|row| frame.row_text(row)).collect(), drew)
    }

    #[test]
    fn the_float_names_each_key_its_verb_and_what_it_does_in_the_window_s_middle() {
        let (rows, drew) = drawn(60, 13);
        assert!(drew, "a window of sixty squares had no room");
        let listed: Vec<&str> = rows[4..8].iter().map(|row| row.trim_end()).collect();
        let left = " ".repeat(11);
        assert_eq!(
            listed,
            [
                format!("{left}b  back   the cell shown before"),
                format!("{left}f  find   any cell, by name"),
                format!("{left}n  next   the next cell that needs you"),
                format!("{left}w  close  leaves the cell running"),
            ]
        );
        // Nothing else is written, over it or under: the cell shows.
        for (at, row) in rows.iter().enumerate() {
            assert!((4..8).contains(&at) || row.is_empty(), "row {at}: {row:?}");
        }
    }

    #[test]
    fn the_float_is_shade_with_a_step_of_it_round_its_words_and_the_cell_round_that() {
        let sunken = Color::AnsiValue(1);
        let accent = Color::AnsiValue(2);
        let theme = Theme::of(&[("sunken", sunken), ("accent", accent)], &[]);
        let mut frame = Frame::new(60, 14);
        assert!(draw(&mut frame, 13, &theme), "it had no room");
        let ground = |column: u16, row: u16| frame.get(column, row).style.ground;
        // Forty-two squares by six rows of shade, from square nine and
        // row three, and the cell's own ground past each edge.
        for (column, row, shaded) in [
            (9, 3, true),
            (50, 8, true),
            (8, 3, false),
            (51, 8, false),
            (9, 2, false),
            (50, 9, false),
        ] {
            assert_eq!(ground(column, row) == sunken, shaded, "{column}, {row}");
        }
        // The key is in the accent, where the keys go.
        let key = frame.get(11, 4);
        assert_eq!((&key.held, key.style.ink), (&Held::Char('b'), accent));
        assert_ne!(
            frame.get(14, 4).style.ink,
            accent,
            "a verb is in the accent"
        );
    }

    #[test]
    fn a_narrow_window_names_keys_and_verbs_alone_and_a_small_one_draws_nothing() {
        // Thirty squares haven't the forty-six the whole float takes.
        let (rows, drew) = drawn(30, 13);
        assert!(drew, "thirty squares had no room for keys and verbs");
        let left = " ".repeat(11);
        assert_eq!(rows[4], format!("{left}b  back"));
        assert_eq!(rows[7], format!("{left}w  close"));
        // The whole takes thirty-eight, a step of shade and the cell
        // showing at each side, and not a square less.
        let whole = |columns| drawn(columns, 13).0[7].ends_with("leaves the cell running");
        assert!(whole(46), "forty-six squares gave up what each verb does");
        assert!(!whole(45), "forty-five squares said what each verb does");
        // Keys and verbs take eight squares, a step of shade and the
        // cell showing at each side; verbs take four rows the same way.
        for (columns, rows, fits) in [(16, 8, true), (15, 8, false), (16, 7, false)] {
            assert_eq!(drawn(columns, rows).1, fits, "{columns} by {rows}");
        }
    }

    #[test]
    fn the_line_says_each_key_and_its_verb() {
        assert_eq!(on_a_line(), ["b back", "f find", "n next", "w close"]);
    }
}
