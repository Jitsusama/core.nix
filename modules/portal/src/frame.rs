//! A frame: every square of the window as it should read, and the fewest
//! strokes that turn the frame drawn last into it. The portal lays the
//! cell's screen, its own line and anything floating over them into one
//! frame, so nothing reaches the terminal but through here, and what
//! didn't change isn't drawn again.

use std::io::{self, Write};

use crossterm::cursor::{Hide, MoveTo, SetCursorStyle, Show};
use crossterm::queue;
use crossterm::style::{
    Attribute, Color, Print, SetAttribute, SetBackgroundColor, SetForegroundColor,
    SetUnderlineColor,
};
use crossterm::terminal::{BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate};
use unicode_width::UnicodeWidthChar;

/// How a square's text is drawn beyond its colours, each a bit of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looks(u8);

impl Looks {
    pub const BOLD: Self = Self(1);
    pub const DIM: Self = Self(1 << 1);
    pub const ITALIC: Self = Self(1 << 2);
    pub const INVERSE: Self = Self(1 << 3);
    pub const HIDDEN: Self = Self(1 << 4);
    pub const STRUCK: Self = Self(1 << 5);

    pub const fn has(self, look: Self) -> bool {
        self.0 & look.0 != 0
    }

    #[must_use]
    pub const fn with(self, look: Self) -> Self {
        Self(self.0 | look.0)
    }
}

/// The line under a square's text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Under {
    #[default]
    None,
    Single,
    Double,
    Curly,
    Dotted,
    Dashed,
}

/// How one square is drawn. A colour of `Color::Reset` is the terminal's
/// own, so a cell that names none reads as it would in a terminal of its
/// own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub ink: Color,
    pub ground: Color,
    pub looks: Looks,
    pub under: Under,
    pub under_ink: Option<Color>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            ink: Color::Reset,
            ground: Color::Reset,
            looks: Looks::default(),
            under: Under::None,
            under_ink: None,
        }
    }
}

impl Style {
    /// Text in a colour, on the terminal's own ground.
    pub fn inked(ink: Color) -> Self {
        Self {
            ink,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn on(mut self, ground: Color) -> Self {
        self.ground = ground;
        self
    }

    #[must_use]
    pub fn looking(mut self, look: Looks) -> Self {
        self.looks = self.looks.with(look);
        self
    }
}

/// What one square holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Held {
    #[default]
    Blank,
    Char(char),
    /// A character and the marks joined to it, drawn in one square.
    Cluster(Box<str>),
    /// The second square of a character two squares wide, which the
    /// character before it draws.
    Rest,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Square {
    pub held: Held,
    pub style: Style,
}

/// The shape the terminal's cursor takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Block,
    Bar,
    Line,
}

/// Where the terminal's cursor stands, and as what.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caret {
    pub column: u16,
    pub row: u16,
    pub shape: Shape,
    pub blinks: bool,
}

/// Where a float lies over the cell: its first square and row, and its
/// size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Float {
    pub left: u16,
    pub top: u16,
    pub across: u16,
    pub down: u16,
}

impl Float {
    /// A float `across` squares wide and `down` rows tall in the middle
    /// of a window of `columns` whose cell has `rows`, which whoever asks
    /// has seen it fits.
    pub const fn centred(columns: u16, rows: u16, across: u16, down: u16) -> Self {
        Self {
            left: (columns - across) / 2,
            top: (rows - down) / 2,
            across,
            down,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub columns: u16,
    pub rows: u16,
    squares: Vec<Square>,
    pub caret: Option<Caret>,
}

impl Frame {
    /// A frame of blank squares.
    pub fn new(columns: u16, rows: u16) -> Self {
        Self {
            columns,
            rows,
            squares: vec![Square::default(); usize::from(columns) * usize::from(rows)],
            caret: None,
        }
    }

    fn at(&self, column: u16, row: u16) -> Option<usize> {
        (column < self.columns && row < self.rows)
            .then(|| usize::from(row) * usize::from(self.columns) + usize::from(column))
    }

    /// The square there, or a blank one past the frame's edge.
    pub fn get(&self, column: u16, row: u16) -> &Square {
        static BLANK: Square = Square {
            held: Held::Blank,
            style: Style {
                ink: Color::Reset,
                ground: Color::Reset,
                looks: Looks(0),
                under: Under::None,
                under_ink: None,
            },
        };
        self.at(column, row).map_or(&BLANK, |at| &self.squares[at])
    }

    /// Sets the square there; one past the frame's edge is dropped.
    pub fn set(&mut self, column: u16, row: u16, square: Square) {
        if let Some(at) = self.at(column, row) {
            self.squares[at] = square;
        }
    }

    /// Gives every square of a float the same ground and no text.
    pub fn shade(&mut self, float: Float, style: Style) {
        for row in float.top..float.top + float.down {
            self.fill(float.left, row, float.across, style);
        }
    }

    /// Gives every square of a run the same ground and no text.
    pub fn fill(&mut self, column: u16, row: u16, width: u16, style: Style) {
        for column in column..column.saturating_add(width) {
            self.set(
                column,
                row,
                Square {
                    held: Held::Blank,
                    style,
                },
            );
        }
    }

    /// How many squares `words` take as [`Frame::write`] lays them:
    /// each letter by its own width, one that draws nothing sharing
    /// the square before it. Letters a terminal may draw as one, as
    /// people joined into a family are, are counted one by one here,
    /// as they are written; counted as the one a terminal may draw,
    /// a row that fit by the count was written past its room.
    pub fn wide(words: &str) -> usize {
        let squares = |character: char| character.width().map_or(0, |wide| wide.min(2));
        words.chars().map(squares).sum()
    }

    /// Writes words from a square on, in one style, within `room` squares,
    /// and says how many it took. A character that would pass the room is
    /// left out with everything after it, so the caller cuts at a word
    /// first where that matters; one that draws nothing joins the one
    /// before it.
    pub fn write(&mut self, column: u16, row: u16, words: &str, style: Style, room: u16) -> u16 {
        let mut used: u16 = 0;
        let mut last: Option<u16> = None;
        for character in words.chars() {
            let wide = match character.width() {
                Some(0) => {
                    if let Some(at) = last {
                        self.join(at, row, character);
                    }
                    continue;
                }
                Some(2) => 2,
                Some(_) => 1,
                None => continue,
            };
            if used + wide > room {
                break;
            }
            let at = column + used;
            self.set(
                at,
                row,
                Square {
                    held: Held::Char(character),
                    style,
                },
            );
            if wide == 2 {
                self.set(
                    at + 1,
                    row,
                    Square {
                        held: Held::Rest,
                        style,
                    },
                );
            }
            last = Some(at);
            used += wide;
        }
        used
    }

    /// Joins a mark to the character a square holds.
    pub fn join(&mut self, column: u16, row: u16, mark: char) {
        let Some(at) = self.at(column, row) else {
            return;
        };
        let square = &mut self.squares[at];
        let mut joined = match &square.held {
            Held::Char(character) => character.to_string(),
            Held::Cluster(cluster) => cluster.to_string(),
            Held::Blank | Held::Rest => return,
        };
        joined.push(mark);
        square.held = Held::Cluster(joined.into_boxed_str());
    }

    /// A row as its text alone, as a test reads the window.
    pub fn row_text(&self, row: u16) -> String {
        let mut text = String::new();
        for column in 0..self.columns {
            match &self.get(column, row).held {
                Held::Blank => text.push(' '),
                Held::Char(character) => text.push(*character),
                Held::Cluster(cluster) => text.push_str(cluster),
                Held::Rest => {}
            }
        }
        text.trim_end().to_owned()
    }

    /// Draws the frame over the one drawn last, touching only the squares
    /// that differ; with none, or one of another size, it draws every
    /// square. The whole frame lands at once where the terminal holds an
    /// update until it's told the end of one.
    pub fn draw_over(&self, last: Option<&Self>, out: &mut impl Write) -> io::Result<()> {
        let last = last.filter(|last| last.columns == self.columns && last.rows == self.rows);
        queue!(out, BeginSynchronizedUpdate, Hide)?;
        if last.is_none() {
            queue!(out, SetAttribute(Attribute::Reset), Clear(ClearType::All))?;
        }
        for row in 0..self.rows {
            self.draw_row(row, last, out)?;
        }
        queue!(out, SetAttribute(Attribute::Reset))?;
        if let Some(caret) = self.caret {
            queue!(
                out,
                MoveTo(caret.column, caret.row),
                cursor_style(caret),
                Show
            )?;
        }
        queue!(out, EndSynchronizedUpdate)?;
        out.flush()
    }

    /// The squares of a row from its first that differs to its last.
    fn changed(&self, row: u16, last: Option<&Self>) -> Option<(u16, u16)> {
        let differs =
            |column: &u16| last.is_none_or(|last| last.get(*column, row) != self.get(*column, row));
        let first = (0..self.columns).find(differs)?;
        let end = (0..self.columns).rev().find(differs)? + 1;
        Some((first, end))
    }

    fn draw_row(&self, row: u16, last: Option<&Self>, out: &mut impl Write) -> io::Result<()> {
        let Some((mut first, end)) = self.changed(row, last) else {
            return Ok(());
        };
        // A wide character is drawn from its first square, never its rest.
        while first > 0 && self.get(first, row).held == Held::Rest {
            first -= 1;
        }
        let mut pen: Option<Style> = None;
        // Whether the terminal's cursor is known to stand on the square
        // drawn next. After a character past ASCII it may not: a terminal
        // may give it another width than was counted here, so the next
        // square is gone to by name rather than trusted.
        let mut placed = false;
        for column in first..end {
            let square = self.get(column, row);
            if square.held == Held::Rest {
                continue;
            }
            if !placed {
                queue!(out, MoveTo(column, row))?;
            }
            if pen != Some(square.style) {
                apply(square.style, out)?;
                pen = Some(square.style);
            }
            placed = match &square.held {
                Held::Blank => {
                    queue!(out, Print(' '))?;
                    true
                }
                Held::Char(character) => {
                    queue!(out, Print(character))?;
                    character.is_ascii()
                }
                Held::Cluster(cluster) => {
                    queue!(out, Print(cluster))?;
                    false
                }
                Held::Rest => placed,
            };
        }
        Ok(())
    }
}

fn cursor_style(caret: Caret) -> SetCursorStyle {
    match (caret.shape, caret.blinks) {
        (Shape::Block, true) => SetCursorStyle::BlinkingBlock,
        (Shape::Block, false) => SetCursorStyle::SteadyBlock,
        (Shape::Bar, true) => SetCursorStyle::BlinkingBar,
        (Shape::Bar, false) => SetCursorStyle::SteadyBar,
        (Shape::Line, true) => SetCursorStyle::BlinkingUnderScore,
        (Shape::Line, false) => SetCursorStyle::SteadyUnderScore,
    }
}

/// Sets the terminal's pen to one style, from nothing, so no look of the
/// style before it carries over.
fn apply(style: Style, out: &mut impl Write) -> io::Result<()> {
    queue!(out, SetAttribute(Attribute::Reset))?;
    if style.ink != Color::Reset {
        queue!(out, SetForegroundColor(style.ink))?;
    }
    if style.ground != Color::Reset {
        queue!(out, SetBackgroundColor(style.ground))?;
    }
    for (look, attribute) in [
        (Looks::BOLD, Attribute::Bold),
        (Looks::DIM, Attribute::Dim),
        (Looks::ITALIC, Attribute::Italic),
        (Looks::INVERSE, Attribute::Reverse),
        (Looks::HIDDEN, Attribute::Hidden),
        (Looks::STRUCK, Attribute::CrossedOut),
    ] {
        if style.looks.has(look) {
            queue!(out, SetAttribute(attribute))?;
        }
    }
    let under = match style.under {
        Under::None => None,
        Under::Single => Some(Attribute::Underlined),
        Under::Double => Some(Attribute::DoubleUnderlined),
        Under::Curly => Some(Attribute::Undercurled),
        Under::Dotted => Some(Attribute::Underdotted),
        Under::Dashed => Some(Attribute::Underdashed),
    };
    if let Some(under) = under {
        queue!(out, SetAttribute(under))?;
        if let Some(ink) = style.under_ink {
            queue!(out, SetUnderlineColor(ink))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_back::read_back;

    fn framed(lines: &[&str]) -> Frame {
        let mut frame = Frame::new(12, 3);
        for (row, line) in (0..).zip(lines) {
            frame.write(0, row, line, Style::default(), 12);
        }
        frame
    }

    #[test]
    fn a_first_frame_draws_every_square() {
        let frame = framed(&["one", "two", "three"]);
        let mut drawn = Vec::new();
        frame.draw_over(None, &mut drawn).expect("it draws");
        assert_eq!(
            read_back(&[&drawn], 12, 3),
            ["one", "two", "three"],
            "the terminal doesn't read as the frame does"
        );
    }

    #[test]
    fn a_second_frame_draws_only_what_differs() {
        let first = framed(&["one", "two", "three"]);
        let second = framed(&["one", "tWo", "three"]);
        let mut whole = Vec::new();
        first.draw_over(None, &mut whole).expect("it draws");
        let mut change = Vec::new();
        second
            .draw_over(Some(&first), &mut change)
            .expect("it draws");
        assert_eq!(
            read_back(&[&whole, &change], 12, 3),
            ["one", "tWo", "three"],
            "the change didn't land where it was"
        );
        let said = String::from_utf8_lossy(&change);
        assert!(
            said.contains('W') && !said.contains("one") && !said.contains("three"),
            "a square that didn't change was drawn again: {said:?}"
        );
    }

    #[test]
    fn a_frame_of_another_size_is_drawn_whole() {
        let first = framed(&["one", "two", "three"]);
        let mut second = Frame::new(12, 2);
        second.write(0, 0, "one", Style::default(), 12);
        let mut drawn = Vec::new();
        second
            .draw_over(Some(&first), &mut drawn)
            .expect("it draws");
        assert_eq!(
            read_back(&[&drawn], 12, 2),
            ["one", ""],
            "a resized frame left the last one's squares"
        );
    }

    #[test]
    fn a_wide_character_keeps_what_follows_in_its_column() {
        let frame = framed(&["日本 ok"]);
        assert_eq!(frame.get(1, 0).held, Held::Rest, "the second square");
        assert_eq!(frame.get(5, 0).held, Held::Char('o'), "what follows");
        let mut drawn = Vec::new();
        frame.draw_over(None, &mut drawn).expect("it draws");
        assert_eq!(read_back(&[&drawn], 12, 3)[0], "日本 ok");
    }

    #[test]
    fn words_past_their_room_are_left_out() {
        let mut frame = Frame::new(12, 1);
        let used = frame.write(0, 0, "日本語 and more", Style::default(), 5);
        assert_eq!(used, 4, "half a wide character was drawn");
        assert_eq!(frame.row_text(0), "日本");
    }

    #[test]
    fn a_mark_that_draws_nothing_joins_the_letter_before_it() {
        let mut frame = Frame::new(4, 1);
        let used = frame.write(0, 0, "e\u{301}x", Style::default(), 4);
        assert_eq!(used, 2, "the mark took a square of its own");
        assert_eq!(frame.get(0, 0).held, Held::Cluster("e\u{301}".into()));
    }

    /// What a frame says words take is what writing them takes:
    /// plain letters, wide ones, a mark that shares a square,
    /// people a terminal may join as one, and a letter none draws.
    #[test]
    fn words_are_as_wide_as_writing_them_takes() {
        let family = "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}";
        for words in ["plain", "日本語", "e\u{301}cole", family, "a\u{7}b", ""] {
            let mut frame = Frame::new(40, 1);
            let took = frame.write(0, 0, words, Style::default(), 40);
            assert_eq!(Frame::wide(words), usize::from(took), "{words:?}");
        }
        assert_eq!(Frame::wide(family), 6, "three people of two squares each");
    }

    #[test]
    fn a_style_is_set_from_nothing_each_time() {
        let mut frame = Frame::new(4, 1);
        frame.write(0, 0, "a", Style::default().looking(Looks::BOLD), 1);
        frame.write(1, 0, "b", Style::default(), 1);
        let mut drawn = Vec::new();
        frame.draw_over(None, &mut drawn).expect("it draws");
        let bold = crate::read_back::bolds(&[&drawn], 4, 1);
        assert!(bold[0], "the bold letter isn't bold");
        assert!(!bold[1], "the look carried over to the next square");
    }
}
