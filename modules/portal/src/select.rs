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
//!
//! One that ended is made again by `g v`, as his editor's last Visual
//! area is. His editor keeps that by line and column, which a buffer
//! holds still, and a cell's talk doesn't: its lines go up the screen
//! as it adds more, by a count the screen stops keeping once it holds
//! all the lines it keeps. So the rows a selection reached across are
//! kept as they read, and it's found again by them (`Past`).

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

/// A selection that ended, as `g v` makes it again.
#[derive(Clone, Debug)]
pub struct Past {
    span: Span,
    /// The square it began on, and the one the window's own cursor
    /// stood on as it ended.
    began: Point,
    ended: Point,
    /// What each row it reached across read, from its first.
    rows: Vec<String>,
    /// How many lines had scrolled off the screen's top by then.
    off: usize,
}

/// What a row of the screen reads.
fn reads<T>(screen: &Term<T>, row: i32) -> String {
    let (first, last) = (Column(0), screen.last_column());
    screen.bounds_to_string(Point::new(Line(row), first), Point::new(Line(row), last))
}

/// The screen's selection as one to make again, taken as it ends:
/// none where the screen holds none.
pub fn past<T>(screen: &Term<T>) -> Option<Past> {
    let lines = screen.selection.as_ref()?.ty == SelectionType::Lines;
    let (began, ended) = between(screen)?;
    let (first, last) = (began.line.min(ended.line), began.line.max(ended.line));
    Some(Past {
        span: if lines { Span::Lines } else { Span::Letters },
        began,
        ended,
        rows: (first.0..=last.0).map(|row| reads(screen, row)).collect(),
        off: screen.history_size(),
    })
}

/// Makes a selection that ended the screen's again, where the rows it
/// reached across still read as they did: looked for as many lines up
/// as have scrolled off since, and then at the nearest place up from
/// where it was, since past all the lines a screen keeps that count
/// stands still. The window's own cursor goes to the end it was at,
/// as his editor's does. The kind it is; or none where those rows
/// are found nowhere, the screen left as it was.
pub fn again<T>(screen: &mut Term<T>, past: &Past) -> Option<Span> {
    let first = past.began.line.min(past.ended.line).0;
    let most = first - screen.topmost_line().0;
    let grown = screen.history_size().saturating_sub(past.off);
    let there = |up: &i32| {
        let same = |(row, was): (i32, &String)| reads(screen, row) == *was;
        *up <= most && (first - up..).zip(&past.rows).all(same)
    };
    let grown = i32::try_from(grown).unwrap_or(i32::MAX);
    let up = std::iter::once(grown).chain(0..=most).find(there)?;
    let raised = |point: Point| Point::new(Line(point.line.0 - up), point.column);
    let began = Selection::new(kind(past.span), raised(past.began), Side::Left);
    screen.selection = Some(began);
    screen.vi_mode_cursor.point = raised(past.ended);
    follow(screen);
    Some(past.span)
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

/// What the screen's selection holds, as his clipboard takes it. One
/// by letters that ends on a line's break, where the cursor stands
/// past the line's last letter or on a line that holds nothing, takes
/// that line's end with it, as Vim's does: but for the screen's last
/// line, which has no line after it to end before. A row whose
/// letters reach the window's edge has no square for a break, and so
/// no end to take this way.
pub fn copied<T>(screen: &Term<T>) -> Option<String> {
    let mut text = screen.selection_to_string()?;
    let selection = screen.selection.as_ref()?;
    let SelectionRange { start, end, .. } = selection.to_range(screen)?;
    let length = screen.grid()[end.line].line_length();
    if selection.ty != SelectionType::Simple || end.column < length {
        return Some(text);
    }
    // The screen drops the end of the line before a last line that
    // holds nothing, which is his to copy whatever follows.
    if start.line < end.line && length == Column(0) {
        text.push('\n');
    }
    if end.line < screen.bottommost_line() {
        text.push('\n');
    }
    Some(text)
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

    use alacritty_terminal::term::Config;
    use alacritty_terminal::term::test::TermSize;

    use super::*;
    use crate::written::{goes_on, screen};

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

    /// Where the window's own cursor stands, and what's selected.
    fn stands(screen: &Term<VoidListener>) -> ((i32, usize), Option<String>) {
        let point = screen.vi_mode_cursor.point;
        ((point.line.0, point.column.0), screen.selection_to_string())
    }

    /// Selects from one square to another and ends it, as Escape
    /// does: what `g v` is then to make again.
    fn ended(
        screen: &mut Term<VoidListener>,
        span: Span,
        began: (i32, usize),
        ends: (i32, usize),
    ) -> Past {
        screen.selection = None;
        stand(screen, began.0, began.1);
        begin(screen, span);
        stand(screen, ends.0, ends.1);
        let kept = past(screen).expect("a selection to keep");
        screen.selection = None;
        kept
    }

    #[test]
    fn one_that_ended_is_made_again_from_where_it_began_to_where_the_cursor_stood() {
        let mut screen = screen("one two\r\nthree four\r\nfive");
        assert!(past(&screen).is_none(), "with nothing selected");
        let kept = ended(&mut screen, Span::Letters, (0, 4), (1, 2));
        stand(&mut screen, 2, 0);
        assert_eq!(again(&mut screen, &kept), Some(Span::Letters));
        assert_eq!(stands(&screen), ((1, 2), Some("two\nthr".to_owned())));
        // The end the cursor then moves is the one it was at.
        stand(&mut screen, 1, 4);
        assert_eq!(stands(&screen).1.as_deref(), Some("two\nthree"));
        // One made up the screen has the cursor at its start again.
        let kept = ended(&mut screen, Span::Letters, (1, 2), (0, 4));
        stand(&mut screen, 2, 0);
        assert_eq!(again(&mut screen, &kept), Some(Span::Letters));
        assert_eq!(stands(&screen), ((0, 4), Some("two\nthr".to_owned())));
        stand(&mut screen, 0, 0);
        assert_eq!(stands(&screen).1.as_deref(), Some("one two\nthr"));
        // By lines it's by lines again, between the same two squares.
        let kept = ended(&mut screen, Span::Lines, (2, 3), (1, 1));
        stand(&mut screen, 0, 0);
        assert_eq!(again(&mut screen, &kept), Some(Span::Lines));
        let two = Some("three four\nfive\n".to_owned());
        assert_eq!(stands(&screen), ((1, 1), two));
        other(&mut screen);
        assert_eq!(stands(&screen).0, (2, 3), "where by lines it began");
    }

    #[test]
    fn one_that_ended_is_found_by_what_its_rows_read_where_the_cell_has_taken_them() {
        let six = "one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix";
        // Lines the screen counts as they scroll off: it's that many up.
        let mut counted = screen(six);
        let kept = ended(&mut counted, Span::Letters, (1, 1), (2, 2));
        goes_on(&mut counted, "\r\nseven\r\neight\r\nnine");
        assert_eq!(again(&mut counted, &kept), Some(Span::Letters));
        assert_eq!(stands(&counted), ((-1, 2), Some("wo\nthr".to_owned())));
        // Rows that read the same nearer by aren't taken for it.
        let mut alike = screen("a\r\nb\r\na\r\nb\r\na\r\nb");
        let kept = ended(&mut alike, Span::Letters, (3, 0), (3, 0));
        goes_on(&mut alike, "\r\na\r\nb\r\na\r\nb");
        assert_eq!(again(&mut alike, &kept), Some(Span::Letters));
        assert_eq!(stands(&alike), ((-1, 0), Some("b".to_owned())));
        // Past all the lines a screen keeps it counts none, and the
        // nearest place up that reads the same is taken.
        let few = Config {
            scrolling_history: 4,
            ..Config::default()
        };
        let mut full = Term::new(few, &TermSize::new(20, 6), VoidListener);
        goes_on(
            &mut full,
            &format!("zero\r\nnone\r\nnil\r\nnought\r\n{six}"),
        );
        let kept = ended(&mut full, Span::Lines, (4, 1), (3, 2));
        goes_on(&mut full, "\r\nseven\r\neight");
        assert_eq!(again(&mut full, &kept), Some(Span::Lines));
        assert_eq!(stands(&full), ((1, 2), Some("four\nfive\n".to_owned())));
    }

    #[test]
    fn one_that_ended_on_rows_the_screen_holds_no_more_is_made_nowhere() {
        let six = "one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix";
        // What he's selecting and where he stands are left be.
        let left = |screen: &mut Term<VoidListener>, kept: &Past, why: &str| {
            stand(screen, 4, 1);
            begin(screen, Span::Letters);
            stand(screen, 4, 2);
            let before = stands(screen);
            assert_eq!(again(screen, kept), None, "{why}");
            assert_eq!(stands(screen), before, "{why}");
        };
        // Drawn over, its rows read otherwise.
        let mut drawn = screen(six);
        let kept = ended(&mut drawn, Span::Letters, (1, 0), (2, 2));
        goes_on(&mut drawn, "\x1b[3;1Hthird");
        left(&mut drawn, &kept, "a row of it was drawn over");
        // Scrolled off the top of all the screen keeps.
        let few = Config {
            scrolling_history: 4,
            ..Config::default()
        };
        let mut full = Term::new(few, &TermSize::new(20, 6), VoidListener);
        goes_on(&mut full, six);
        let kept = ended(&mut full, Span::Letters, (0, 0), (1, 2));
        goes_on(&mut full, "\r\n7\r\n8\r\n9\r\n10\r\n11");
        left(
            &mut full,
            &kept,
            "its first row scrolled off all that's kept",
        );
        // On lines scrolled off that the cell then cleared.
        let mut cleared = screen(&format!("{six}\r\nseven\r\neight"));
        let kept = ended(&mut cleared, Span::Letters, (-2, 0), (-1, 2));
        goes_on(&mut cleared, "\x1b[3J");
        left(&mut cleared, &kept, "the lines scrolled off were cleared");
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
