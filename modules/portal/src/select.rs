//! A selection on a cell's screen, as Vim's visual mode holds one in a
//! buffer: it begins on the square the window's own cursor stands on
//! and ends wherever that cursor goes, by squares or by whole lines.
//!
//! The screen keeps the selection itself, so it goes with its letters
//! as the cell's talk scrolls them up, and is gone once the cell draws
//! over them or clears them: what was selected is then no longer there
//! to copy. A line is what the screen wrapped across its rows, as it
//! is for Vim's words (words.rs), so a paragraph the window wrapped
//! over three rows is one line selected, and copies as one.

use alacritty_terminal::index::{Boundary, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionRange, SelectionType};
use alacritty_terminal::term::Term;
use alacritty_terminal::term::cell::LineLength;

use crate::modes::Span;
use crate::words;

/// How much a selection holds, as his editor's line says it: in
/// lines, or in characters within one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picked {
    Lines(usize),
    Characters(usize),
}

impl Picked {
    /// The count in his editor's words: "3 lines", "1 character".
    pub fn said(self) -> String {
        let (count, of) = match self {
            Self::Lines(count) => (count, "line"),
            Self::Characters(count) => (count, "character"),
        };
        let many = if count == 1 { "" } else { "s" };
        format!("{count} {of}{many}")
    }
}

/// Begins a selection of a kind on the square the window's own cursor
/// stands on, or makes the one standing that kind, kept from where it
/// began, as `v` pressed over a selection by lines does in his editor.
pub fn begin<T>(screen: &mut Term<T>, span: Span) {
    let kind = match span {
        Span::Letters => SelectionType::Simple,
        Span::Lines => SelectionType::Lines,
    };
    let stands = screen.vi_mode_cursor.point;
    let mut selection = screen
        .selection
        .take()
        .unwrap_or_else(|| Selection::new(kind, stands, Side::Left));
    selection.ty = kind;
    screen.selection = Some(selection);
    follow(screen);
}

/// Takes the selection's end to where the window's own cursor now
/// stands, both ends' squares held whole, whichever came first.
pub fn follow<T>(screen: &mut Term<T>) {
    let stands = screen.vi_mode_cursor.point;
    if let Some(selection) = screen.selection.as_mut() {
        selection.update(stands, Side::Left);
        selection.include_all();
    }
}

/// Whether the screen holds a selection: the cell takes one away by
/// drawing over what was selected, and a window resized takes it too.
pub fn held<T>(screen: &Term<T>) -> bool {
    screen
        .selection
        .as_ref()
        .is_some_and(|selection| selection.to_range(screen).is_some())
}

/// Where his editor leaves the cursor once it has copied a selection:
/// on its first square, or for one by lines on its first line, in the
/// column the cursor stands in.
pub fn start<T>(screen: &Term<T>) -> Option<Point> {
    let selection = screen.selection.as_ref()?;
    let first = selection.to_range(screen)?.start;
    if selection.ty == SelectionType::Lines {
        return Some(Point::new(first.line, screen.vi_mode_cursor.point.column));
    }
    Some(first)
}

/// How much the screen's selection holds, while it holds one: the
/// lines it reaches across, or within one line of a selection by
/// letters its characters, a wide letter being one. A blank square
/// past the line's last letter is none: it isn't lit, and isn't copied.
pub fn picked<T>(screen: &Term<T>) -> Option<Picked> {
    let selection = screen.selection.as_ref()?;
    let SelectionRange { start, end, .. } = selection.to_range(screen)?;
    let ended = (start.line.0..end.line.0)
        .map(Line)
        .filter(|line| !words::wraps(screen, *line))
        .count();
    if selection.ty == SelectionType::Lines || ended > 0 {
        return Some(Picked::Lines(ended + 1));
    }
    let mut characters = 0;
    let mut point = start;
    loop {
        let ends = screen.grid()[point.line].line_length();
        if point.column < ends && !words::spilt(screen, point) {
            characters += 1;
        }
        if point >= end {
            return Some(Picked::Characters(characters));
        }
        point = point.add(screen, Boundary::None, 1);
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::index::Column;

    use super::*;
    use crate::written::screen;

    /// Stands the window's own cursor on a square.
    fn stand(screen: &mut Term<VoidListener>, line: i32, column: usize) {
        screen.vi_mode_cursor.point = Point::new(Line(line), Column(column));
        follow(screen);
    }

    #[test]
    fn a_selection_by_letters_holds_from_where_it_began_to_the_cursor_either_way() {
        let mut screen = screen("one two\r\nthree four\r\nfive");
        stand(&mut screen, 0, 4);
        begin(&mut screen, Span::Letters);
        assert_eq!(picked(&screen), Some(Picked::Characters(1)));
        assert_eq!(screen.selection_to_string().as_deref(), Some("t"));
        stand(&mut screen, 0, 6);
        assert_eq!(picked(&screen), Some(Picked::Characters(3)));
        assert_eq!(screen.selection_to_string().as_deref(), Some("two"));
        // Back past where it began, that square is held still.
        stand(&mut screen, 0, 0);
        assert_eq!(picked(&screen), Some(Picked::Characters(5)));
        assert_eq!(screen.selection_to_string().as_deref(), Some("one t"));
        // Onto another line it's counted in lines, as his editor's is.
        stand(&mut screen, 1, 4);
        assert_eq!(picked(&screen), Some(Picked::Lines(2)));
        assert_eq!(screen.selection_to_string().as_deref(), Some("two\nthree"));
    }

    #[test]
    fn a_selection_by_lines_holds_each_line_whole_and_changes_kind_where_it_stands() {
        let mut screen = screen("one two\r\nthree four\r\nfive");
        stand(&mut screen, 1, 2);
        begin(&mut screen, Span::Lines);
        assert_eq!(picked(&screen), Some(Picked::Lines(1)));
        assert_eq!(
            screen.selection_to_string().as_deref(),
            Some("three four\n")
        );
        stand(&mut screen, 0, 5);
        assert_eq!(picked(&screen), Some(Picked::Lines(2)));
        assert_eq!(
            screen.selection_to_string().as_deref(),
            Some("one two\nthree four\n")
        );
        // Made the other kind, it keeps both its ends.
        begin(&mut screen, Span::Letters);
        assert_eq!(screen.selection_to_string().as_deref(), Some("wo\nthr"));
        begin(&mut screen, Span::Lines);
        assert_eq!(picked(&screen), Some(Picked::Lines(2)));
    }

    #[test]
    fn a_line_the_screen_wrapped_is_one_line_selected_and_a_wide_letter_one_character() {
        // Twenty squares across: the first line wraps onto a second row.
        let mut screen = screen("a line that is wrapped here\r\n\u{4e16}\u{754c} ok");
        stand(&mut screen, 0, 2);
        begin(&mut screen, Span::Lines);
        assert_eq!(picked(&screen), Some(Picked::Lines(1)));
        assert_eq!(
            screen.selection_to_string().as_deref(),
            Some("a line that is wrapped here\n")
        );
        stand(&mut screen, 2, 0);
        assert_eq!(picked(&screen), Some(Picked::Lines(2)));
        // By letters across the wrap it's still within one line.
        screen.selection = None;
        stand(&mut screen, 0, 18);
        begin(&mut screen, Span::Letters);
        stand(&mut screen, 1, 1);
        assert_eq!(picked(&screen), Some(Picked::Characters(4)));
        assert_eq!(screen.selection_to_string().as_deref(), Some("pped"));
        // Two wide letters and the blank after them are three.
        screen.selection = None;
        stand(&mut screen, 2, 0);
        begin(&mut screen, Span::Letters);
        stand(&mut screen, 2, 4);
        assert_eq!(picked(&screen), Some(Picked::Characters(3)));
        // Squares past the line's last letter are no characters: on
        // to the eleventh square it holds the two more that "ok" is.
        stand(&mut screen, 2, 10);
        assert_eq!(picked(&screen), Some(Picked::Characters(5)));
        assert!(held(&screen), "it holds one");
        assert_eq!(start(&screen), Some(Point::new(Line(2), Column(0))));
        // By lines its start is its first line, in the cursor's column.
        begin(&mut screen, Span::Lines);
        stand(&mut screen, 0, 7);
        assert_eq!(start(&screen), Some(Point::new(Line(0), Column(7))));
        screen.selection = None;
        assert_eq!((held(&screen), start(&screen)), (false, None));
    }

    #[test]
    fn what_s_picked_is_said_in_his_editor_s_words() {
        let said = [
            (Picked::Lines(1), "1 line"),
            (Picked::Lines(3), "3 lines"),
            (Picked::Characters(1), "1 character"),
            (Picked::Characters(12), "12 characters"),
        ];
        for (picked, words) in said {
            assert_eq!(picked.said(), words);
        }
        assert_eq!(picked(&screen("nothing selected")), None);
    }
}
