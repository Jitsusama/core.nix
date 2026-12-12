//! A cell's screen as an outline: the parts it falls into, as a list
//! to go to one from, which Vim's `gO` gives of a page's headings.
//!
//! A session draws what it was told and what its tools did on grounds
//! of their own, and what it answers on the screen's plain ground
//! (pi's theme, modules/pi/home.nix). So the rows of a screen part by
//! their ground alone, whatever drew them: a run of rows on the plain
//! ground is one part, said by its first line, and a run of rows on
//! grounds of their own is one part however many boxes it holds, said
//! as Vim says a closed fold. Rows that hold nothing part nothing: an
//! answer keeps its paragraphs, and boxes a blank row apart fold
//! together. A row is on a ground of its own where its first square
//! is, since a box is painted from the window's edge and a word lit
//! within an answer isn't.
//!
//! A run holds each of its boxes as a fold within it, as Vim nests
//! one fold in another: a box is the rows one under the next on the
//! one ground, so two boxes part at a blank row between them or
//! where the ground changes. A box by itself is its run's one box,
//! named as a box all the same, since a session may yet draw the
//! next under it.
//!
//! What a session's own prompt draws under its last answer is on the
//! plain ground too, and is read as the end of that answer, or after a
//! box as a part of its own: nothing on the screen tells it apart.

use std::collections::HashMap;

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions, Row};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::Term;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::vte::ansi::{Color, NamedColor};

use crate::folds::Hidden;
use crate::view::{self, Bare};

pub mod heads;

/// One part of what a cell's screen holds, with all that scrolled off
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// What tells it from every other part: its first line, and how
    /// many parts above it begin with the same. Lines scroll off the
    /// top of a screen that keeps no more, so a row's number names no
    /// part for long, and its words do.
    pub key: String,
    /// How many rows down from the first the screen keeps it begins.
    pub down: usize,
    /// How many rows it runs over, with those that hold nothing.
    pub rows: usize,
    /// Whether its rows are on grounds of their own, and so folded.
    pub folded: bool,
    /// What its row in the list says: its first line, after what Vim
    /// says of a closed fold where it's folded.
    pub says: String,
    /// Each row of it that holds words, by how many rows down from
    /// its first, without the blanks at the row's ends.
    pub lines: Vec<(usize, String)>,
    /// The boxes of a run, each a fold within it and a part as the
    /// run is, with `down` from the first row the screen keeps and
    /// its first line alone: none for an answer, and the one box
    /// of a run that's a box by itself.
    pub boxes: Vec<Part>,
}

impl Part {
    /// Which of its lines is the first to hold the first word typed,
    /// whatever the case, and its first line where none does or
    /// nothing is typed: what the preview shows it from, and where
    /// Return goes.
    pub fn from(&self, typed: &str) -> usize {
        let Some(word) = typed.split_whitespace().next().map(str::to_lowercase) else {
            return 0;
        };
        let holds = |(_, line): &(usize, String)| line.to_lowercase().contains(&word);
        self.lines.iter().position(holds).unwrap_or(0)
    }

    /// The row that line is on, as many down from the first the
    /// screen keeps.
    pub fn row(&self, typed: &str) -> usize {
        let within = self.lines.get(self.from(typed));
        self.down + within.map_or(0, |(down, _)| *down)
    }

    /// A part that begins at a row, with that row yet to be taken
    /// in and the part to be named.
    fn begun(down: usize, folded: bool) -> Self {
        Self {
            key: String::new(),
            down,
            rows: 1,
            folded,
            says: String::new(),
            lines: Vec::new(),
            boxes: Vec::new(),
        }
    }

    /// Takes a row in: it runs as far as that row, and holds what
    /// the row says where every line is read or it has none yet.
    fn takes(&mut self, down: usize, text: Option<&String>, whole: bool) {
        self.rows = down - self.down + 1;
        if let Some(text) = text.filter(|_| whole || self.lines.is_empty()) {
            self.lines.push((down - self.down, text.clone()));
        }
    }

    /// Names it by its first line and how many of its kind above it
    /// begin with the same, and says its row as a closed fold: a
    /// run a fold deep, and a box of the run so named two deep.
    fn named(&mut self, begun: &mut HashMap<String, usize>, run: Option<&str>) {
        let first = self.lines.first().map_or("", |(_, line)| line.as_str());
        let above = begun.entry(first.to_owned()).or_default();
        let deep = if run.is_some() { 2 } else { 1 };
        // A box is counted among its own run's and named after the
        // run, so that one keeps its name whatever other runs draw
        // or lose, and is told from the run that begins as it does.
        let run = run.map(|run| format!("{run}\n")).unwrap_or_default();
        self.key = format!("{run}{first}\n{above}");
        *above += 1;
        let folds = self.folded.then(|| fold(self.rows, deep));
        self.says = format!("{}{first}", folds.unwrap_or_default());
    }
}

/// What Vim says of a closed fold of so many lines, before the fold's
/// first line, with a dash more for each fold it's within. Vim sets
/// the count in three squares; here it's as wide
/// as it is, since this tree pads nothing to a width by hand
/// (docs/commands.md), and a count of two figures reads the same.
fn fold(rows: usize, deep: usize) -> String {
    let lines = if rows == 1 { "line" } else { "lines" };
    format!("+-{} {rows} {lines}: ", "-".repeat(deep))
}

/// The parts a screen falls into, from the first row it keeps to its
/// last, each named for the list.
pub fn of<T>(screen: &Term<T>) -> Vec<Part> {
    scan(screen, true)
}

/// The same parts with only the first line of each, which is all
/// that names one and says where it runs: a window that draws its
/// closed folds asks at every drawing, and the words of ten thousand
/// rows are more than that should read.
pub fn spans<T>(screen: &Term<T>) -> Vec<Part> {
    scan(screen, false)
}

/// What a row of squares says, without the blanks at its ends.
fn said(squares: &Row<Cell>, columns: usize) -> String {
    let spacer = Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER;
    let mut text = String::new();
    for column in 0..columns {
        let square = &squares[Column(column)];
        if !square.flags.intersects(spacer) {
            text.push(square.c);
            text.extend(square.zerowidth().into_iter().flatten());
        }
    }
    text.trim().to_owned()
}

/// Whether a row of squares says anything, read no further than its
/// first letter.
fn worded(squares: &Row<Cell>, columns: usize) -> bool {
    let holds = |square: &Cell| !square.c.is_whitespace() || square.zerowidth().is_some();
    (0..columns).any(|column| holds(&squares[Column(column)]))
}

/// The parts a screen falls into, each with every line it holds
/// where `whole`, and with its first alone where not.
fn scan<T>(screen: &Term<T>, whole: bool) -> Vec<Part> {
    let grid = screen.grid();
    let plain = Color::Named(NamedColor::Background);
    let mut parts: Vec<Part> = Vec::new();
    // The ground of the row over this one, where that's a box's.
    let mut over = None;
    let kept = screen.topmost_line().0..=screen.bottommost_line().0;
    for (down, line) in kept.enumerate() {
        let squares = &grid[Line(line)];
        let ground = squares[Column(0)].bg;
        let folded = ground != plain;
        // A box goes on with the row under it on the same ground.
        let joins = folded && over == Some(ground);
        over = folded.then_some(ground);
        // A row of the kind the last part is goes on with it, over
        // any rows between that held nothing.
        let last = parts.last_mut().filter(|part| part.folded == folded);
        let unsaid = |part: &&mut Part| {
            let boxed = part.boxes.last().filter(|_| joins);
            part.lines.is_empty() || folded && boxed.is_none_or(|boxed| boxed.lines.is_empty())
        };
        let read = whole || last.as_ref().is_none_or(unsaid);
        let text = read.then(|| said(squares, grid.columns()));
        let holds = match &text {
            Some(text) => !text.is_empty(),
            None => folded || worded(squares, grid.columns()),
        };
        if !holds && !folded {
            continue;
        }
        let text = text.filter(|text| !text.is_empty());
        let part = if let Some(part) = last {
            part
        } else {
            let next = parts.len();
            parts.push(Part::begun(down, folded));
            &mut parts[next]
        };
        part.takes(down, text.as_ref(), whole);
        if folded && !joins {
            part.boxes.push(Part::begun(down, true));
        }
        // A box keeps its first line alone, which names it: its
        // run holds every line of it where those are read.
        if let Some(boxed) = part.boxes.last_mut().filter(|_| folded) {
            boxed.takes(down, text.as_ref(), false);
        }
    }
    let mut runs = HashMap::new();
    for part in &mut parts {
        part.named(&mut runs, None);
        let mut within = HashMap::new();
        for boxed in &mut part.boxes {
            boxed.named(&mut within, Some(&part.key));
        }
    }
    parts
}

/// Whether a part answers what's typed: each word of it is in some
/// line of the part, whatever the case.
pub fn answers(part: &Part, typed: &str) -> bool {
    let mut typed = typed.split_whitespace().map(str::to_lowercase).peekable();
    if typed.peek().is_none() {
        return true;
    }
    let lines: Vec<String> = part
        .lines
        .iter()
        .map(|(_, line)| line.to_lowercase())
        .collect();
    typed.all(|word| lines.iter().any(|line| line.contains(&word)))
}

/// How many rows down from the first the screen keeps the window's
/// own cursor stands.
pub fn stands<T>(screen: &Term<T>) -> usize {
    let down = screen.vi_mode_cursor.point.line.0 - screen.topmost_line().0;
    usize::try_from(down).unwrap_or(0)
}

/// The part a row is in, or the nearest above it: the last that
/// begins at that row or above, and none over the first part.
pub fn holding(parts: &[Part], row: usize) -> Option<&Part> {
    parts.iter().take_while(|part| part.down <= row).last()
}

/// The row Vim's `]]` goes to from where the window's own cursor
/// stands, or its `[[`, as many down from the first the screen keeps:
/// the first line of the next part that begins under the cursor, or
/// of the last that begins over it, which is the part it's in until
/// it's on that line. A part begins for these keys at its first line
/// that holds words, so from a box's blank top row `]]` goes a row
/// down and `[[` to the part before, as Vim's go from the line over
/// a heading. `times` is how many parts on. Past the last
/// part it's the last row the screen keeps and past the first the
/// first, where Vim goes to its page's ends.
pub fn along<T>(screen: &Term<T>, back: bool, times: u32) -> usize {
    stepped(screen, &of(screen), back, times)
}

/// The row those keys go to among `parts`, whatever rule parted the
/// screen into them.
fn stepped<T>(screen: &Term<T>, parts: &[Part], back: bool, times: u32) -> usize {
    let stands = stands(screen);
    let starts = parts.iter().map(|part| part.row(""));
    let on = usize::try_from(times.saturating_sub(1)).unwrap_or(usize::MAX);
    if back {
        let over: Vec<usize> = starts.take_while(|start| *start < stands).collect();
        return over.into_iter().rev().nth(on).unwrap_or(0);
    }
    let last = screen.bottommost_line().0 - screen.topmost_line().0;
    let under = starts.skip_while(|start| *start <= stands).nth(on);
    under.unwrap_or_else(|| usize::try_from(last).unwrap_or(0))
}

/// Takes the window's own cursor to a row, as many down from the
/// first the screen keeps, and to the first letter on it; a row past
/// the last is the last. The view goes after it only as far as his
/// editor's goes after a cursor that jumped, and not at all where the
/// row is shown with his margin about it: `zt` is the key that reads a part from its
/// start.
pub fn go<T: EventListener>(screen: &mut Term<T>, row: usize) {
    let down = i32::try_from(row).unwrap_or(i32::MAX);
    let line = Line(screen.topmost_line().0.saturating_add(down)).min(screen.bottommost_line());
    screen.vi_mode_cursor.point.line = line;
    view::bring(screen, &Hidden::default(), &Bare::default());
    let squares = &screen.grid()[line];
    let held = |column: &usize| !squares[Column(*column)].c.is_whitespace();
    let first = (0..screen.columns()).find(held).unwrap_or(0);
    screen.vi_mode_cursor.point = Point::new(line, Column(first));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::written::{goes_on, screen};

    /// A row on a ground of its own from the screen's edge to the
    /// edge, as a session paints a box, holding `words`.
    fn boxed(words: &str) -> String {
        format!("\x1b[48;5;236m{words:<20}\x1b[m")
    }

    /// What each part's row says, and where it begins and how far it
    /// runs.
    fn parted(parts: &[Part]) -> Vec<(&str, usize, usize)> {
        let mut parted = Vec::new();
        for part in parts {
            parted.push((part.says.as_str(), part.down, part.rows));
        }
        parted
    }

    /// A screen of twenty squares by six that holds two answers with
    /// three boxes between them, the first two a blank row apart, and
    /// a row of the first answer scrolled off.
    fn talked() -> String {
        let rows = [
            "I looked.".to_owned(),
            String::new(),
            "It is the key.".to_owned(),
            boxed(" $ ls"),
            boxed(" src"),
            String::new(),
            boxed(" $ wc -l"),
            boxed(""),
            "Done: it is Fixed.".to_owned(),
        ];
        rows.join("\r\n")
    }

    #[test]
    fn a_screen_parts_where_its_ground_changes_and_boxes_fold_into_one_row() {
        let screen = screen(&talked());
        assert_eq!(
            parted(&of(&screen)),
            [
                ("I looked.", 0, 3),
                ("+-- 5 lines: $ ls", 3, 5),
                ("Done: it is Fixed.", 8, 1),
            ],
            "an answer keeps its paragraphs, and boxes a blank row apart are one fold"
        );
    }

    #[test]
    fn a_run_holds_each_box_as_a_fold_within_it_named_after_the_run_and_its_place() {
        let talk = screen(&talked());
        for (parts, read) in [(of(&talk), "whole"), (spans(&talk), "by first lines")] {
            let run = &parts[1];
            let boxes = [
                ("+--- 2 lines: $ ls", 3, 2),
                ("+--- 2 lines: $ wc -l", 6, 2),
            ];
            assert_eq!(parted(&run.boxes), boxes, "a run's boxes, read {read}");
            let keys: Vec<&str> = run.boxes.iter().map(|boxed| boxed.key.as_str()).collect();
            assert_eq!(
                keys,
                ["$ ls\n0\n$ ls\n0", "$ ls\n0\n$ wc -l\n0"],
                "read {read}"
            );
            let held: Vec<usize> = run.boxes.iter().map(|boxed| boxed.lines.len()).collect();
            assert_eq!(
                held,
                [1, 1],
                "a box keeps its first line alone, read {read}"
            );
            assert_eq!(
                run.key, "$ ls\n0",
                "a run is told from its first box, read {read}"
            );
            let plain = parts[0].boxes.len() + parts[2].boxes.len();
            assert_eq!(plain, 0, "an answer holds boxes, read {read}");
        }
        // Two boxes part where the ground changes with no row between
        // them, the second said by the line under its bare first row,
        // and one box of two rows is the one box of its run.
        let other = |words: &str| format!("\x1b[48;5;22m{words:<20}\x1b[m");
        let said = [
            boxed(" $ ls"),
            other(""),
            other(" ok"),
            boxed(" $ ls"),
            "Done.".to_owned(),
            boxed(" $ ls"),
            boxed(" 12"),
        ];
        let parts = spans(&screen(&said.join("\r\n")));
        let boxes = [
            ("+--- 1 line: $ ls", 0, 1),
            ("+--- 2 lines: ok", 1, 2),
            ("+--- 1 line: $ ls", 3, 1),
        ];
        assert_eq!(parted(&parts[0].boxes), boxes, "boxes on two grounds");
        let alone = &parts[2];
        assert_eq!(
            parted(&parts[2..]),
            [("+-- 2 lines: $ ls", 5, 2)],
            "a box alone"
        );
        let only = [("+--- 2 lines: $ ls", 5, 2)];
        assert_eq!(
            parted(&alone.boxes),
            only,
            "a box by itself is its run's one"
        );
        // Boxes that begin alike are told apart by their place in
        // their run, and from those of another run by the run.
        let keys = |run: &Part| -> Vec<String> {
            let named = run.boxes.iter();
            named.map(|each| each.key.replace('\n', "|")).collect()
        };
        let first = ["$ ls|0|$ ls|0", "$ ls|0|ok|0", "$ ls|0|$ ls|1"];
        assert_eq!(keys(&parts[0]), first, "the boxes of the first run");
        assert_eq!(keys(alone), ["$ ls|1|$ ls|0"], "the box of the second");
    }

    #[test]
    fn the_parts_read_by_their_first_lines_alone_are_the_same_parts() {
        let screen = screen(&talked());
        let (whole, firsts) = (of(&screen), spans(&screen));
        assert_eq!(parted(&firsts), parted(&whole), "they run over other rows");
        let named = |parts: &[Part]| -> Vec<(String, bool)> {
            let name = |part: &Part| (part.key.clone(), part.folded);
            parts.iter().map(name).collect()
        };
        assert_eq!(named(&firsts), named(&whole), "they're named otherwise");
        let read: Vec<usize> = firsts.iter().map(|part| part.lines.len()).collect();
        assert_eq!(read, [1, 1, 1], "more than each part's first line was read");
        // A box that begins with a row of its ground alone is named
        // by the first row of it that holds words, read either way.
        let padded = [boxed(""), boxed(" $ ls"), "Bye.".to_owned(), String::new()];
        let screen = crate::written::screen(&padded.join("\r\n"));
        let (whole, firsts) = (of(&screen), spans(&screen));
        assert_eq!(
            named(&firsts),
            named(&whole),
            "a padded box is named otherwise"
        );
        assert_eq!(
            parted(&firsts),
            parted(&whole),
            "a padded box runs otherwise"
        );
        assert_eq!(firsts[0].says, "+-- 2 lines: $ ls");
    }

    #[test]
    fn a_row_lit_after_its_first_square_is_on_the_plain_ground() {
        // A word a session lights within an answer is on a ground of
        // its own, and the row it's in begins on the plain one.
        let lit = "A\x1b[48;5;236m lit word \x1b[m in it.";
        let screen = screen(&format!("{lit}\r\n{}\r\nAfter.", boxed(" $ ls")));
        assert_eq!(
            parted(&of(&screen)),
            [
                ("A lit word  in it.", 0, 1),
                ("+-- 1 line: $ ls", 1, 1),
                ("After.", 2, 1),
            ],
            "a row is a box's where its first square is"
        );
    }

    #[test]
    fn a_part_keeps_each_row_that_holds_words_by_how_far_down_it_is() {
        let parts = of(&screen(&talked()));
        let lines = |part: &Part| part.lines.clone();
        assert_eq!(
            lines(&parts[0]),
            [
                (0, "I looked.".to_owned()),
                (2, "It is the key.".to_owned())
            ]
        );
        assert_eq!(
            lines(&parts[1]),
            [
                (0, "$ ls".to_owned()),
                (1, "src".to_owned()),
                (3, "$ wc -l".to_owned())
            ],
            "a box's blanks at its edges aren't its words, and a row of ground alone is none"
        );
    }

    #[test]
    fn a_fold_of_one_row_is_said_as_one_line_and_a_box_with_no_words_by_its_rows_alone() {
        let screen = screen(&[boxed(" $ ls"), "ok".to_owned(), boxed("")].join("\r\n"));
        assert_eq!(
            parted(&of(&screen)),
            [
                ("+-- 1 line: $ ls", 0, 1),
                ("ok", 1, 1),
                ("+-- 1 line: ", 2, 1)
            ]
        );
    }

    #[test]
    fn a_word_lit_within_an_answer_folds_nothing() {
        let screen = screen("see \x1b[41mthis\x1b[m word\r\nand on");
        assert_eq!(parted(&of(&screen)), [("see this word", 0, 2)]);
    }

    #[test]
    fn a_screen_that_holds_nothing_has_no_part() {
        assert!(of(&screen("")).is_empty(), "a screen nothing is written on");
        let blanks = of(&screen("\r\n\r\n  \r\n"));
        assert!(blanks.is_empty(), "rows of blanks alone: {blanks:?}");
    }

    #[test]
    fn parts_that_begin_alike_are_told_apart_by_how_many_are_above() {
        let rows = [
            boxed(" $ ls"),
            "ok".to_owned(),
            boxed(" $ ls"),
            "ok".to_owned(),
        ];
        let parts = of(&screen(&rows.join("\r\n")));
        let keys: Vec<&str> = parts.iter().map(|part| part.key.as_str()).collect();
        assert_eq!(keys, ["$ ls\n0", "ok\n0", "$ ls\n1", "ok\n1"]);
    }

    #[test]
    fn a_part_keeps_its_key_as_the_fold_it_is_grows_and_rows_scroll_off_above_it() {
        let mut screen = screen(&["one".to_owned(), boxed(" $ ls")].join("\r\n"));
        let before = of(&screen)[1].clone();
        // Seven rows more, on a screen of six: the first rows scroll
        // off it, and are kept.
        goes_on(&mut screen, &format!("\r\n{}", boxed(" src")).repeat(7));
        let after = of(&screen)[1].clone();
        assert_eq!(after.key, before.key, "the fold's first line is its key");
        assert_eq!((before.rows, after.rows), (1, 8), "and it grew by each row");
        assert_eq!(after.says, "+-- 8 lines: $ ls");
    }

    #[test]
    fn a_part_answers_where_each_word_typed_is_in_some_line_of_it_whatever_the_case() {
        let parts = of(&screen(&talked()));
        let answering = |typed: &str| -> Vec<usize> {
            let answers = |(_, part): &(usize, &Part)| answers(part, typed);
            let at = parts.iter().enumerate().filter(answers);
            at.map(|(at, _)| at).collect()
        };
        assert_eq!(answering(""), [0, 1, 2], "nothing typed");
        assert_eq!(answering("  "), [0, 1, 2], "blanks typed");
        assert_eq!(answering("KEY looked"), [0], "words of two lines");
        assert_eq!(answering("wc"), [1], "a word within a fold");
        assert_eq!(answering("fixed"), [2], "a capital on the screen");
        assert_eq!(answering("is"), [0, 2], "a word two parts hold");
        assert_eq!(answering("key ls"), [] as [usize; 0], "words of two parts");
    }

    #[test]
    fn a_part_is_shown_from_the_first_line_that_holds_the_first_word_typed() {
        let parts = of(&screen(&talked()));
        assert_eq!((parts[1].from(""), parts[1].row("")), (0, 3));
        assert_eq!((parts[1].from("WC ls"), parts[1].row("WC ls")), (2, 6));
        assert_eq!(
            (parts[1].from("nowhere"), parts[1].row("nowhere")),
            (0, 3),
            "a word no line holds"
        );
        assert_eq!((parts[0].from("key"), parts[0].row("key")), (1, 2));
    }

    /// The row the window's own cursor is on, how far back the view
    /// is, and the cursor's column.
    fn left_at<T>(screen: &Term<T>) -> (usize, usize, usize) {
        let column = screen.vi_mode_cursor.point.column.0;
        (stands(screen), screen.grid().display_offset(), column)
    }

    #[test]
    fn going_to_a_row_brings_the_view_after_it_and_the_cursor_to_its_first_letter() {
        // Nine rows on a screen of six: three scrolled off, and the
        // view on the newest six.
        let mut screen = screen(&talked());
        go(&mut screen, 2);
        assert_eq!(left_at(&screen), (2, 3, 0), "a row over the view");
        go(&mut screen, 3);
        assert_eq!(left_at(&screen), (3, 3, 1), "a row shown already");
        go(&mut screen, 0);
        assert_eq!(left_at(&screen), (0, 3, 0), "the first row kept");
        go(&mut screen, 1);
        assert_eq!(left_at(&screen), (1, 3, 0), "a row that holds nothing");
        go(&mut screen, 8);
        assert_eq!(left_at(&screen), (8, 0, 0), "the last row");
        go(&mut screen, 400);
        assert_eq!(left_at(&screen), (8, 0, 0), "a row past the last");
    }

    #[test]
    fn the_part_a_row_is_in_is_the_last_that_begins_at_it_or_above() {
        let rows = [String::new(), "one".to_owned(), boxed(" two")];
        let parts = of(&screen(&rows.join("\r\n")));
        let held = |row: usize| holding(&parts, row).map(|part| part.says.as_str());
        assert_eq!(held(0), None, "a row over the first part");
        assert_eq!(held(1), Some("one"));
        assert_eq!(held(2), Some("+-- 1 line: two"));
        assert_eq!(
            held(5),
            Some("+-- 1 line: two"),
            "a row under the last part"
        );
    }

    #[test]
    fn a_part_on_is_the_next_that_begins_under_the_cursor_and_back_the_last_over_it() {
        // Its parts begin at rows 0, 3 and 8, the last row it keeps.
        let mut screen = screen(&talked());
        let mut from = |row: usize, back: bool, times: u32| {
            go(&mut screen, row);
            along(&screen, back, times)
        };
        assert_eq!(from(0, false, 1), 3, "on from the first part's start");
        assert_eq!(from(2, false, 1), 3, "on from within the first part");
        assert_eq!(from(3, false, 1), 8, "on from the fold's start");
        assert_eq!(from(0, false, 2), 8, "two parts on");
        assert_eq!(from(5, true, 1), 3, "back from within the fold");
        assert_eq!(from(3, true, 1), 0, "back from the fold's start");
        assert_eq!(from(8, true, 2), 0, "two parts back");
        assert_eq!(from(0, true, 1), 0, "back from the first row");
        assert_eq!(from(8, true, 9), 0, "more parts back than there are");
        assert_eq!(from(8, false, 1), 8, "on from the last part's start");
        assert_eq!(from(0, false, 9), 8, "more parts on than there are");
    }

    #[test]
    fn past_the_last_part_is_the_last_row_the_screen_keeps() {
        // One part on four rows of a screen of six: its last row is
        // the sixth, which holds nothing, and is where `G` goes.
        let mut screen = screen("one\r\n\r\ntwo\r\nthree");
        go(&mut screen, 0);
        assert_eq!(along(&screen, false, 1), 5, "on from the one part");
        assert_eq!(along(&screen, false, 7), 5, "however many parts on");
        go(&mut screen, 5);
        assert_eq!(along(&screen, false, 1), 5, "on from the last row");
        assert_eq!(along(&screen, true, 1), 0, "back to the part's start");
    }

    #[test]
    fn a_box_that_begins_with_a_row_of_no_words_is_gone_to_at_its_first_line() {
        let rows = [
            "Hi.".to_owned(),
            boxed(""),
            boxed(" $ ls"),
            "Bye.".to_owned(),
        ];
        let mut screen = screen(&rows.join("\r\n"));
        go(&mut screen, 0);
        assert_eq!(along(&screen, false, 1), 2, "the row that holds its words");
        go(&mut screen, 2);
        assert_eq!(along(&screen, false, 1), 3, "on from the box's first line");
        assert_eq!(along(&screen, true, 1), 0, "back over the box's blank row");
        go(&mut screen, 1);
        assert_eq!(along(&screen, false, 1), 2, "on from the box's blank row");
        assert_eq!(along(&screen, true, 1), 0, "back from the box's blank row");
    }
}
