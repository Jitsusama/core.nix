//! A selection on a cell's screen, as Vim's visual mode holds one in a
//! buffer: it begins on the square the window's own cursor stands on
//! and ends wherever that cursor goes, by squares or by whole lines.
//!
//! The screen keeps the selection itself, so it goes with its letters
//! as the cell's talk scrolls them up, and is gone once the cell draws
//! over them or clears them: what was selected is then no longer there
//! to copy. A line is what the screen wrapped across its rows, as it
//! is for Vim's words (words.rs), so a paragraph the window wrapped
//! over three rows is one line selected, and copies as one. A closed
//! fold an end of it is in is held whole, as Vim holds one (`whole`).

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Boundary, Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionRange, SelectionType};
use alacritty_terminal::term::Term;
use alacritty_terminal::term::cell::LineLength;

use crate::modes::{Object, Span, Taken};
use crate::objects;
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
    let kind = kind(span);
    let stands = screen.vi_mode_cursor.point;
    let mut selection = screen
        .selection
        .take()
        .unwrap_or_else(|| Selection::new(kind, stands, Side::Left));
    selection.ty = kind;
    screen.selection = Some(selection);
    follow(screen);
}

/// What the screen calls a selection of a kind.
fn kind(span: Span) -> SelectionType {
    match span {
        Span::Letters => SelectionType::Simple,
        Span::Lines => SelectionType::Lines,
    }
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

/// Takes the window's own cursor to the selection's other end, where
/// it began, and has it begin where the cursor stood, as `o` does in
/// his editor's visual mode: what's selected is the same, and the end
/// the keys then move is the one they hadn't. By lines the cursor
/// goes to the square it began on, as Vim's does, not its line's
/// first. Nothing where the screen holds no selection.
pub fn other<T>(screen: &mut Term<T>) {
    let kind = screen.selection.as_ref().map(|held| held.ty);
    let (Some(kind), Some((began, stands))) = (kind, between(screen)) else {
        return;
    };
    screen.selection = Some(Selection::new(kind, stands, Side::Left));
    screen.vi_mode_cursor.point = began;
    follow(screen);
}

/// The two squares the screen's selection was made between: where it
/// began, and where the window's own cursor stands. None where the
/// screen holds no selection.
fn between<T>(screen: &Term<T>) -> Option<(Point, Point)> {
    let stands = screen.vi_mode_cursor.point;
    // Read by squares, a selection by lines says the two squares it
    // was made between, where by lines it says its lines' ends.
    let mut between = screen.selection.as_ref()?.clone();
    between.ty = SelectionType::Simple;
    let SelectionRange { start, end, .. } = between.to_range(screen)?;
    let began = if stands == start { end } else { start };
    Some((began, stands))
}

/// Takes one of Vim's objects into the selection, `times` over, as
/// `iw` and `aw` take a word in his editor's visual mode
/// (objects.rs): the selection is then by letters whatever it was,
/// or by lines where it took a paragraph, its two ends where Vim's
/// would be, and the window's own cursor on the one the keys then
/// move. The kind it then is, where it took one: nothing changes
/// where the screen holds no selection, or nothing of the object
/// where Vim would look for it, as brackets with none round the
/// cursor or after it.
pub fn object<T>(screen: &mut Term<T>, object: Object, times: u32) -> Option<Span> {
    let lines = screen.selection.as_ref()?.ty == SelectionType::Lines;
    let was = if lines { Span::Lines } else { Span::Letters };
    let ends = between(screen)?;
    let ((begins, goes), span) = objects::taken(screen, ends, was, object, times)?;
    screen.selection = Some(Selection::new(kind(span), begins, Side::Left));
    screen.vi_mode_cursor.point = goes;
    follow(screen);
    Some(span)
}

/// Has the screen hold what `y` takes from the window's own cursor,
/// `times` over, as it holds a selection: whole lines, or one of
/// Vim's objects as an operator takes it (objects/operated.rs).
/// Nothing is held where it takes nothing. What it took says where
/// the cursor then goes, as his editor's does once it has copied,
/// and what his clipboard takes of what's held.
pub fn operated<T>(screen: &mut Term<T>, taken: Taken, times: u32) -> objects::Took {
    let took = objects::operated(screen, screen.vi_mode_cursor.point, taken, times);
    screen.selection = took.held.map(|((first, last), span)| {
        let mut held = Selection::new(kind(span), first, Side::Left);
        held.update(last, Side::Left);
        held.include_all();
        held
    });
    took
}

/// Whether the screen holds a selection: the cell takes one away by
/// drawing over what was selected, and a window resized takes it too.
pub fn held<T>(screen: &Term<T>) -> bool {
    screen
        .selection
        .as_ref()
        .is_some_and(|selection| selection.to_range(screen).is_some())
}

/// The screen's selection with a closed fold either end of it is in
/// taken whole, as Vim's Visual area and what its operators take
/// hold a closed fold: from the fold's first line where it starts in
/// one, to the end of its last where it ends in one. `fold` says the
/// first and last line of the closed fold a line is in.
pub fn whole<T>(
    screen: &Term<T>,
    fold: impl Fn(Line) -> Option<(Line, Line)>,
) -> Option<Selection> {
    let held = screen.selection.as_ref()?;
    let SelectionRange { start, end, .. } = held.to_range(screen)?;
    let (over, under) = (fold(start.line), fold(end.line));
    if over.is_none() && under.is_none() {
        return Some(held.clone());
    }
    let from = over.map_or(start, |(first, _)| Point::new(first, Column(0)));
    let to = under.map_or(end, |(_, last)| Point::new(last, screen.last_column()));
    let mut whole = Selection::new(held.ty, from, Side::Left);
    whole.update(to, Side::Right);
    Some(whole)
}

/// The first square the selection holds, a line's first where it's by
/// lines.
pub fn first<T>(screen: &Term<T>) -> Option<Point> {
    Some(screen.selection.as_ref()?.to_range(screen)?.start)
}

/// Where his editor leaves the cursor once it has copied a selection:
/// on its first square. One by lines leaves it where it stands while
/// its line is before the one the selection began on, as Vim's does,
/// a line the screen wrapped being one.
pub fn start<T>(screen: &Term<T>) -> Option<Point> {
    let selection = screen.selection.as_ref()?;
    let first = selection.to_range(screen)?.start;
    let (began, stands) = between(screen)?;
    let before = (stands.line.0..began.line.0).any(|row| !words::wraps(screen, Line(row)));
    let stays = selection.ty == SelectionType::Lines && before;
    Some(if stays { stands } else { first })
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

    use super::*;
    use crate::written::screen;

    /// Stands the window's own cursor on a square.
    fn stand(screen: &mut Term<VoidListener>, line: i32, column: usize) {
        screen.vi_mode_cursor.point = Point::new(Line(line), Column(column));
        follow(screen);
    }

    #[test]
    fn a_closed_fold_either_end_of_a_selection_is_in_is_held_whole() {
        let mut screen = screen("one two\r\nthree four\r\nfive six\r\nseven");
        stand(&mut screen, 1, 2);
        begin(&mut screen, Span::Letters);
        let ends = |screen: &Term<VoidListener>, held: Option<Selection>| {
            let SelectionRange { start, end, .. } = held?.to_range(screen)?;
            Some(((start.line.0, start.column.0), (end.line.0, end.column.0)))
        };
        // With no fold closed over an end, it's as he made it.
        let open = whole(&screen, |_| None);
        assert_eq!(ends(&screen, open), Some(((1, 2), (1, 2))), "with no fold");
        // In a fold of the second and third lines, both are held.
        let fold = |line: Line| (1..=2).contains(&line.0).then_some((Line(1), Line(2)));
        let last = screen.last_column().0;
        let both = whole(&screen, fold);
        assert_eq!(ends(&screen, both), Some(((1, 0), (2, last))), "within one");
        // From a line over it, its start is where he began.
        stand(&mut screen, 0, 4);
        let under = whole(&screen, fold);
        assert_eq!(
            ends(&screen, under),
            Some(((0, 4), (2, last))),
            "ending in one"
        );
        // And to a line under it, from the fold's first.
        stand(&mut screen, 3, 1);
        let over = whole(&screen, fold);
        assert_eq!(
            ends(&screen, over),
            Some(((1, 0), (3, 1))),
            "starting in one"
        );
        screen.selection = None;
        assert!(whole(&screen, fold).is_none(), "with nothing selected");
    }

    #[test]
    fn the_other_end_takes_the_cursor_to_where_a_selection_began_and_holds_the_same() {
        let at = |screen: &Term<VoidListener>| {
            let point = screen.vi_mode_cursor.point;
            (point.line.0, point.column.0)
        };
        let held = |screen: &Term<VoidListener>| screen.selection_to_string();
        let mut screen = screen("one two\r\nthree four\r\nfive");
        // With nothing selected it does nothing.
        stand(&mut screen, 0, 4);
        other(&mut screen);
        assert_eq!(at(&screen), (0, 4), "with nothing selected");
        assert!(screen.selection.is_none(), "it began a selection");
        // On the one square a selection began on, the cursor stays.
        begin(&mut screen, Span::Letters);
        other(&mut screen);
        assert_eq!(at(&screen), (0, 4), "over one square");
        assert_eq!(held(&screen).as_deref(), Some("t"), "over one square");
        // From its end the cursor goes to where it began, what's held
        // is the same, and that's the end the cursor then moves.
        stand(&mut screen, 1, 4);
        other(&mut screen);
        assert_eq!(at(&screen), (0, 4), "from its end");
        assert_eq!(held(&screen).as_deref(), Some("two\nthree"), "from its end");
        stand(&mut screen, 0, 0);
        assert_eq!(held(&screen).as_deref(), Some("one two\nthree"), "moved");
        // And from its start to its end, which then moves instead.
        other(&mut screen);
        assert_eq!(at(&screen), (1, 4), "from its start");
        stand(&mut screen, 1, 9);
        let all = Some("one two\nthree four");
        assert_eq!(held(&screen).as_deref(), all, "moved from its start");
        // By lines the cursor goes to the square it began on.
        screen.selection = None;
        stand(&mut screen, 2, 3);
        begin(&mut screen, Span::Lines);
        stand(&mut screen, 0, 1);
        other(&mut screen);
        assert_eq!(at(&screen), (2, 3), "by lines");
        assert_eq!(picked(&screen), Some(Picked::Lines(3)), "by lines");
        stand(&mut screen, 1, 0);
        let two = Some("one two\nthree four\n");
        assert_eq!(held(&screen).as_deref(), two, "by lines, moved");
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
        // By lines the cursor stays where it stands while its line is
        // before the one the selection began on.
        begin(&mut screen, Span::Lines);
        for (line, column) in [(0, 7), (1, 3)] {
            stand(&mut screen, line, column);
            let stays = Some(Point::new(Line(line), Column(column)));
            assert_eq!(start(&screen), stays);
        }
        // On that line or after it, it goes to the first line's start.
        stand(&mut screen, 2, 10);
        assert_eq!(start(&screen), Some(Point::new(Line(2), Column(0))));
        screen.selection = None;
        stand(&mut screen, 0, 2);
        begin(&mut screen, Span::Lines);
        for (line, column) in [(0, 2), (0, 1), (1, 3), (2, 4)] {
            stand(&mut screen, line, column);
            let first = Some(Point::new(Line(0), Column(0)));
            assert_eq!(start(&screen), first, "{line} {column}");
        }
        // Begun on the second row of the line the screen wrapped, a
        // cursor on its first row is on that line still.
        screen.selection = None;
        stand(&mut screen, 1, 3);
        begin(&mut screen, Span::Lines);
        stand(&mut screen, 0, 1);
        assert_eq!(start(&screen), Some(Point::new(Line(0), Column(0))));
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
