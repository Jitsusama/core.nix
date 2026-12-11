//! The menu over the command line: what could finish what's typed
//! there, a row each, as his editor lists its suggestions (Joel,
//! 2026-12-11: "i also want Ex mode completions and junk to mimic
//! neovim more"). It lies as his editor's does (nvim-cmp over the
//! command line, modules/neovim): a float over what's typed, its
//! words over the word they finish, on the floats' shade with a
//! step of it round the words as every float here has, the row
//! written on the line in the selection's colour. His editor's
//! covers its status line where it opens; this one lies over the
//! portal's line and leaves it whole, since that line says who
//! needs him and has no ground a float could cut cleanly. Each row is the
//! word a key of the menu's writes and, after it and muted, what the
//! line says of it: what a command does, what a cell is called. It
//! lists as many rows as the window has over the line, ten at most,
//! and follows the chosen one past those. What he typed is lit in
//! each row where it reads, strong and bold, as his editor lights
//! the letters a suggestion was found by (`CmpItemAbbrMatch`, Joel,
//! 2026-12-11: "i want things to look even more how my neovim setup
//! is done"): at the start of a row's word, or else in what's said
//! of it, since a cell is found by its name too. What it lists,
//! which is chosen and what was typed are the modes' to say
//! (`modes::Suggested`).

use std::ops::Range;

use terminal_kit::layout::width;

use crate::finder::{Inks, STEP};
use crate::frame::{Float, Frame, Looks, Style};
use crate::modes::{Row, Suggested};
use crate::theme::Theme;

/// The most rows listed at once: what his eye takes in over a line
/// he is typing on, and no more of the cell hidden than that.
const MOST: usize = 10;

/// The squares of shade between a word and what's said of it.
const GAP: u16 = 2;

/// Where the menu lies and how its rows are laid in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Laid {
    float: Float,
    /// The first row listed, of all the menu holds.
    first: usize,
    /// The squares the widest word takes.
    word: u16,
}

/// The squares the widest of some words takes.
fn widest<'a>(words: impl Iterator<Item = &'a str>) -> u16 {
    let widest = words.map(width).max().unwrap_or(0);
    u16::try_from(widest).unwrap_or(u16::MAX)
}

/// Lays the menu in a window of `columns` over the row `under`, the
/// portal's line, its words over the square `word`: as wide as its
/// widest row, every row counted so it holds still as the keys go
/// through it, and no wider than the window, in which it is moved
/// left where it would pass the right edge. None where the window
/// has no row over the line for a row of it and its step.
fn laid(columns: u16, under: u16, word: u16, menu: &Suggested) -> Option<Laid> {
    let room = usize::from(under.checked_sub(2 * STEP.1)?);
    let listed = menu.rows.len().min(MOST).min(room);
    let words = widest(menu.rows.iter().map(|row| row.word.as_str()));
    let abouts = widest(menu.rows.iter().map(|row| row.about.as_str()));
    let said = if abouts == 0 { 0 } else { GAP + abouts };
    let across = words
        .saturating_add(said)
        .saturating_add(2 * STEP.0)
        .min(columns);
    if listed == 0 || across <= 2 * STEP.0 {
        return None;
    }
    let down = u16::try_from(listed).unwrap_or(u16::MAX) + 2 * STEP.1;
    Some(Laid {
        float: Float {
            left: word.saturating_sub(STEP.0).min(columns - across),
            top: under - down,
            across,
            down,
        },
        // The chosen row is the last listed once it is past them.
        first: menu.chosen.map_or(0, |at| (at + 1).saturating_sub(listed)),
        word: words,
    })
}

/// How far into `text` what was `sought` ends, where `text` begins
/// with it whatever the case of either.
fn begins(text: &str, sought: &str) -> Option<usize> {
    let mut letters = text.char_indices();
    for wanted in sought.chars() {
        let (_, letter) = letters.next()?;
        if !letter.to_lowercase().eq(wanted.to_lowercase()) {
            return None;
        }
    }
    Some(letters.next().map_or(text.len(), |(at, _)| at))
}

/// Where in a row what was `sought` is lit: whether in what's said
/// of its word rather than in the word, and the letters it runs
/// over there. A word is found by how it begins, and what's said of
/// it by wherever it reads first; none where the row was found
/// another way. Nothing sought is found at a word's start and runs
/// over none of its letters.
fn lit(row: &Row, sought: &str) -> Option<(bool, Range<usize>)> {
    if let Some(end) = begins(&row.word, sought) {
        return Some((false, 0..end));
    }
    let starts = row.about.char_indices().map(|(at, _)| at);
    let mut found = starts.filter_map(|at| Some(at..at + begins(&row.about[at..], sought)?));
    found.next().map(|found| (true, found))
}

/// Writes over the letters `lit` of `text` in a style, where `text`
/// begins at a square of a row and may run to another, the three
/// given as `(from, row, end)`.
fn light(frame: &mut Frame, at: (u16, u16, u16), text: &str, lit: Range<usize>, style: Style) {
    let (from, row, end) = at;
    let before = u16::try_from(width(&text[..lit.start])).unwrap_or(u16::MAX);
    let first = from.saturating_add(before);
    if first < end {
        frame.write(first, row, &text[lit], style, end - first);
    }
}

/// Draws the menu over the row `under` of the frame, its words over
/// the square `word`; nothing where the window has no room for it.
pub fn draw(frame: &mut Frame, under: u16, word: u16, menu: &Suggested, theme: &Theme) {
    let Some(Laid {
        float,
        first,
        word: widest,
    }) = laid(frame.columns, under, word, menu)
    else {
        return;
    };
    let inks = Inks::of(theme);
    frame.shade(float, inks.shade);
    let named = float.left + STEP.0;
    let end = float.left + float.across - STEP.0;
    let listed = usize::from(float.down - 2 * STEP.1);
    let rows = menu.rows.iter().enumerate().skip(first).take(listed);
    for (row, (nth, listed)) in (float.top + STEP.1..).zip(rows) {
        let (word, about, found) = if menu.chosen == Some(nth) {
            // The selection's colour runs a square past the words at
            // each side, and what's said of the word is in text on
            // it, since muted words can't be read there.
            frame.fill(float.left + 1, row, float.across - 2, inks.chosen);
            let found = inks.chosen_name.looking(Looks::BOLD);
            (inks.chosen_name, inks.chosen, found)
        } else {
            (inks.text, inks.muted, inks.strong)
        };
        frame.write(named, row, &listed.word, word, end - named);
        let said = named + widest + GAP;
        if said < end {
            frame.write(said, row, &listed.about, about, end - said);
        }
        match lit(listed, &menu.sought) {
            Some((false, letters)) => light(frame, (named, row, end), &listed.word, letters, found),
            Some((true, letters)) => light(frame, (said, row, end), &listed.about, letters, found),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crossterm::style::Color;

    use super::*;
    use crate::modes::Row;

    const SUNKEN: Color = Color::AnsiValue(1);
    const SELECTION: Color = Color::AnsiValue(2);
    const MUTED: Color = Color::AnsiValue(3);
    const STRONG: Color = Color::AnsiValue(4);

    /// A menu of rows, each a word and what's said of it, with one
    /// chosen or none, found by nothing typed.
    fn of(rows: &[(&str, &str)], chosen: Option<usize>) -> Suggested {
        let row = |(word, about): &(&str, &str)| Row {
            word: (*word).to_owned(),
            about: (*about).to_owned(),
        };
        Suggested {
            rows: rows.iter().map(row).collect(),
            chosen,
            from: 0,
            sought: String::new(),
        }
    }

    /// That menu, found by what was typed.
    fn found_by(sought: &str, rows: &[(&str, &str)], chosen: Option<usize>) -> Suggested {
        Suggested {
            sought: sought.to_owned(),
            ..of(rows, chosen)
        }
    }

    /// A window of `columns` by `rows` with the menu drawn over its
    /// last row, the menu's words over the square `word`.
    fn drawn(columns: u16, rows: u16, word: u16, menu: &Suggested) -> Frame {
        let roles = [
            ("sunken", SUNKEN),
            ("selection", SELECTION),
            ("muted", MUTED),
            ("strong", STRONG),
        ];
        let mut frame = Frame::new(columns, rows);
        draw(&mut frame, rows - 1, word, menu, &Theme::of(&roles, &[]));
        frame
    }

    /// Every row of a frame as its text.
    fn texts(frame: &Frame) -> Vec<String> {
        (0..frame.rows).map(|row| frame.row_text(row)).collect()
    }

    const BUFFERS: [(&str, &str); 2] = [("buffer", "opens"), ("buffers", "lists")];

    #[test]
    fn the_menu_lies_right_over_what_s_typed_with_a_step_of_shade_round_its_words() {
        // Typed after a colon, the word begins at the row's second
        // square; the float begins a step before its words, at the
        // window's edge where that step isn't there to take.
        let frame = drawn(30, 8, 1, &of(&BUFFERS, None));
        assert_eq!(
            texts(&frame),
            [
                "",
                "",
                "",
                "",
                "  buffer   opens",
                "  buffers  lists",
                "",
                ""
            ]
        );
        let ground = |column: u16, row: u16| frame.get(column, row).style.ground;
        // Eighteen squares by four rows of shade, down to the row
        // over the one typed on, and the window's own past each edge.
        for (column, row, shaded) in [
            (0, 3, true),
            (17, 6, true),
            (18, 3, false),
            (0, 2, false),
            (17, 7, false),
        ] {
            assert_eq!(ground(column, row) == SUNKEN, shaded, "{column}, {row}");
        }
        // What's said of a word is muted, and the word is not.
        assert_eq!(frame.get(11, 4).style.ink, MUTED, "what a command does");
        assert_ne!(frame.get(2, 4).style.ink, MUTED, "a command's name");
        // Further along the line the words stand over their word.
        let frame = drawn(30, 8, 8, &of(&[("GATE01", "Gate")], None));
        assert_eq!(frame.row_text(5), "        GATE01  Gate");
        assert_eq!(frame.get(6, 5).style.ground, SUNKEN, "the step before");
        assert_ne!(frame.get(5, 5).style.ground, SUNKEN, "past the step");
    }

    #[test]
    fn the_row_written_on_the_line_is_in_the_selection_s_colour_a_square_past_its_words() {
        let frame = drawn(30, 8, 1, &of(&BUFFERS, Some(1)));
        let ground = |column: u16, row: u16| frame.get(column, row).style.ground;
        for (column, row, chosen) in [
            (1, 5, true),
            (16, 5, true),
            (0, 5, false),
            (17, 5, false),
            (1, 4, false),
            (1, 6, false),
        ] {
            let lit = ground(column, row) == SELECTION;
            assert_eq!(lit, chosen, "{column}, {row}");
        }
        // What's said of it is read on the selection: not muted.
        assert_ne!(frame.get(11, 5).style.ink, MUTED, "muted on the selection");
        assert_eq!(frame.get(11, 4).style.ink, MUTED, "the row not chosen");
    }

    #[test]
    fn what_he_typed_is_lit_in_each_row_where_it_reads_whatever_its_case() {
        let cells = [
            ("GATE01", "Gate on a Room"),
            ("MIRROR", "The Mirror's gate Builds a Gate"),
            ("NEARBY", "lanes Are Woven"),
        ];
        let frame = drawn(50, 9, 1, &found_by("gAt", &cells, Some(1)));
        assert_eq!(frame.row_text(4), "  GATE01  Gate on a Room");
        assert_eq!(
            frame.row_text(5),
            "  MIRROR  The Mirror's gate Builds a Gate"
        );
        let lit = |column: u16, row: u16| {
            let style = frame.get(column, row).style;
            style.ink == STRONG && style.looks.has(Looks::BOLD)
        };
        // A word that begins as typed is lit there, and nothing of
        // what's said of it, though it reads there too.
        let gate: Vec<bool> = (2..14).map(|column| lit(column, 4)).collect();
        let first = [true, true, true, false, false, false];
        assert_eq!(gate, [first, [false; 6]].concat(), "GATE01  Gate");
        // One found by its name is lit where the name first reads
        // so, on the chosen row's ground as on any.
        let mirror: Vec<u16> = (2..50).filter(|column| lit(*column, 5)).collect();
        assert_eq!(mirror, [23, 24, 25], "MIRROR  The Mirror's gate");
        assert_eq!(frame.get(23, 5).style.ground, SELECTION, "lit off the row");
        assert_eq!(frame.get(2, 4).style.ground, SUNKEN, "lit off the float");
        // A row found another way has nothing lit, and neither has
        // any where nothing was typed.
        assert!(!(0..50).any(|column| lit(column, 6)), "NEARBY was lit");
        let frame = drawn(50, 9, 1, &of(&cells, None));
        let lit = |column: u16, row: u16| frame.get(column, row).style.looks.has(Looks::BOLD);
        let any = (4..7).any(|row| (0..50).any(|column| lit(column, row)));
        assert!(!any, "lit with nothing typed");
        // What's lit is cut where the row is: nothing past the step.
        let frame = drawn(13, 9, 1, &found_by("room", &cells[..1], None));
        assert_eq!(frame.row_text(6), "  GATE01  G");
        assert_eq!(frame.get(11, 6).style.ground, SUNKEN, "the step");
        assert_eq!(frame.row_text(6).len(), 11, "written past the step");
    }

    #[test]
    fn no_more_rows_are_listed_than_the_window_has_over_the_line_and_the_chosen_one_is_kept() {
        let six = [
            ("one", ""),
            ("two", ""),
            ("three", ""),
            ("four", ""),
            ("five", ""),
            ("six", ""),
        ];
        // Six rows over the line: three of the menu's and its step.
        let listed = |chosen| texts(&drawn(20, 6, 1, &of(&six, chosen)))[..4].join("|");
        assert_eq!(listed(None), "|  one|  two|  three");
        assert_eq!(listed(Some(2)), "|  one|  two|  three");
        assert_eq!(listed(Some(3)), "|  two|  three|  four");
        assert_eq!(listed(Some(5)), "|  four|  five|  six");
        // Ten at the most, however tall the window: twelve rows of
        // shade from the row over the line up.
        let many: Vec<_> = (0..14).map(|_| ("word", "")).collect();
        let frame = drawn(20, 30, 1, &of(&many, None));
        let shaded = |row: u16| frame.get(0, row).style.ground == SUNKEN;
        assert_eq!((shaded(16), shaded(17), shaded(28)), (false, true, true));
        // No row over the line but the step's two: nothing is drawn.
        let frame = drawn(20, 3, 1, &of(&six, None));
        assert_eq!(texts(&frame), ["", "", ""]);
        assert!(!shaded_anywhere(&frame), "a menu with no row was shaded");
    }

    /// Whether any square of a frame has the floats' shade.
    fn shaded_anywhere(frame: &Frame) -> bool {
        (0..frame.rows)
            .any(|row| (0..frame.columns).any(|at| frame.get(at, row).style.ground == SUNKEN))
    }

    #[test]
    fn the_menu_keeps_within_the_window_and_holds_its_width_as_the_keys_go_through_it() {
        // A word far along the line: the float is moved left to end
        // at the window's edge.
        let frame = drawn(20, 8, 15, &of(&BUFFERS, None));
        assert_eq!(frame.row_text(4), "    buffer   opens");
        // A window narrower than its rows: what's said is cut, the
        // step kept at the right.
        let frame = drawn(14, 8, 1, &of(&BUFFERS, None));
        assert_eq!(frame.row_text(5), "  buffers  l");
        let frame = drawn(10, 8, 1, &of(&BUFFERS, None));
        assert_eq!(frame.row_text(5), "  buffer");
        // Rows not listed count toward the width, so it stays put.
        let rows = [("q", ""), ("w", ""), ("a-much-longer-word", "")];
        let frame = drawn(40, 5, 1, &of(&rows, None));
        assert_eq!(texts(&frame)[..3], ["", "  q", "  w"]);
        assert_eq!(frame.get(21, 2).style.ground, SUNKEN, "as wide as all");
        assert_ne!(frame.get(22, 2).style.ground, SUNKEN, "wider than all");
        // Nothing to list, or no window to list in, draws nothing.
        assert!(
            !shaded_anywhere(&drawn(40, 8, 1, &of(&[], None))),
            "no rows"
        );
        assert!(!shaded_anywhere(&drawn(4, 8, 1, &of(&BUFFERS, None))), "4");
    }
}
