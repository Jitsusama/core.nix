//! Vim's words on a cell's screen: where `w`, `b`, `e` and `ge` take
//! a cursor, and `W`, `B`, `E` and `gE`; and its paragraphs, which the empty
//! line its words stop at ends: where `}` and `{` take one.
//!
//! The screen's own word keys part words at a list of letters, each a
//! word by itself, so `==` is two and `->` is two; Vim's part them by
//! kind, a run of letters, figures and underscores being one word and a
//! run of any other marks another, and that is what his hand expects
//! (Joel, 2026-12-06: "our UIs' keys must feel exactly like Neovim").
//! A line is what the screen wrapped across its rows, so a word that
//! wraps is one word, and a row that holds nothing is the empty line
//! Vim's `w` and `b` stop at.

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::Term;
use alacritty_terminal::term::cell::Flags;

/// Which of Vim's two words a key moves by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// `w`'s: a run of letters, figures and underscores, or a run of
    /// any other marks.
    Small,
    /// `W`'s: everything between two blanks.
    Big,
}

/// What Vim takes a square for as it parts words.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Blank,
    Letters,
    Marks,
}

impl Word {
    pub(crate) fn kind(self, letter: char) -> Kind {
        if letter.is_whitespace() || letter == '\0' {
            Kind::Blank
        } else if self == Self::Big || letter.is_alphanumeric() || letter == '_' {
            Kind::Letters
        } else {
            Kind::Marks
        }
    }
}

/// Whether the screen wrapped a row's line onto the row below.
pub(crate) fn wraps<T>(screen: &Term<T>, line: Line) -> bool {
    screen.grid()[line][screen.last_column()]
        .flags
        .contains(Flags::WRAPLINE)
}

/// The first and the last row of the line a row is one of, however
/// many the screen wrapped that line across.
pub(crate) fn rows<T>(screen: &Term<T>, row: Line) -> (Line, Line) {
    let (mut first, mut last) = (row, row);
    while first > screen.topmost_line() && wraps(screen, first - 1) {
        first -= 1;
    }
    while last < screen.bottommost_line() && wraps(screen, last) {
        last += 1;
    }
    (first, last)
}

/// Whether a square is one a wide letter only spills onto, which no
/// cursor rests on.
pub(crate) fn spilt<T>(screen: &Term<T>, point: Point) -> bool {
    let spills = Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER;
    screen.grid()[point].flags.intersects(spills)
}

/// The square after one, and whether a line ended between the two;
/// none after the last the screen holds.
pub(crate) fn after<T>(screen: &Term<T>, from: Point) -> Option<(Point, bool)> {
    let mut point = from;
    let mut ended = false;
    loop {
        if point.column < screen.last_column() {
            point.column += 1;
        } else if point.line < screen.bottommost_line() {
            ended = ended || !wraps(screen, point.line);
            point = Point::new(point.line + 1, Column(0));
        } else {
            return None;
        }
        if !spilt(screen, point) {
            return Some((point, ended));
        }
    }
}

/// The square before one, and whether a line ended between the two;
/// none before the first the screen holds.
pub(crate) fn before<T>(screen: &Term<T>, from: Point) -> Option<(Point, bool)> {
    let mut point = from;
    let mut ended = false;
    loop {
        if point.column > Column(0) {
            point.column -= 1;
        } else if point.line > screen.topmost_line() {
            ended = ended || !wraps(screen, point.line - 1);
            point = Point::new(point.line - 1, screen.last_column());
        } else {
            return None;
        }
        if !spilt(screen, point) {
            return Some((point, ended));
        }
    }
}

/// Whether a square is the first of a line that holds nothing, where
/// Vim's `w` and `b` stop as at a word.
fn empty_line<T>(screen: &Term<T>, point: Point) -> bool {
    let starts = point.column == Column(0)
        && (point.line == screen.topmost_line() || !wraps(screen, point.line - 1));
    let row = &screen.grid()[point.line];
    starts
        && (0..screen.columns())
            .map(Column)
            .all(|column| Word::Big.kind(row[column].c) == Kind::Blank)
}

/// Where Vim's `^` takes a cursor: the first square of its line that
/// holds a letter, over every row the screen wrapped the line across,
/// or the line's first square where it holds none.
pub fn first_letter<T>(screen: &Term<T>, from: Point) -> Point {
    let mut line = rows(screen, from.line).0;
    let first = Point::new(line, Column(0));
    loop {
        let row = &screen.grid()[line];
        let held = (0..screen.columns())
            .map(Column)
            .find(|column| Word::Big.kind(row[*column].c) != Kind::Blank);
        match held {
            Some(column) => return Point::new(line, column),
            None if line < screen.bottommost_line() && wraps(screen, line) => line += 1,
            None => return first,
        }
    }
}

/// Where Vim's `w` takes a cursor: the start of the next word, or the
/// next empty line; or, with neither left on the screen, the last
/// square of the word it's on, said apart: Vim's Visual cursor goes
/// a square past that one, where its Normal one stays on it.
pub fn next<T>(screen: &Term<T>, from: Point, word: Word) -> Result<Point, Point> {
    let kind = |point: Point| word.kind(screen.grid()[point].c);
    let started = kind(from);
    let mut point = from;
    let mut held = from;
    // Past what's left of the word it's on.
    loop {
        let Some((next, ended)) = after(screen, point) else {
            return Err(held);
        };
        point = next;
        if started == Kind::Blank || ended || kind(point) != started {
            break;
        }
        held = point;
    }
    // Over the blanks to the next word, a line that ends being one.
    while kind(point) == Kind::Blank {
        if empty_line(screen, point) {
            return Ok(point);
        }
        let Some((next, _)) = after(screen, point) else {
            return Err(held);
        };
        point = next;
    }
    Ok(point)
}

/// Where Vim's `b` takes a cursor: the start of the word it's in, or
/// of the one before where it's at a word's start already, or the
/// empty line before.
pub fn back<T>(screen: &Term<T>, from: Point, word: Word) -> Point {
    let kind = |point: Point| word.kind(screen.grid()[point].c);
    let Some((mut point, _)) = before(screen, from) else {
        return from;
    };
    while kind(point) == Kind::Blank {
        if empty_line(screen, point) {
            return point;
        }
        match before(screen, point) {
            Some((next, _)) => point = next,
            None => return point,
        }
    }
    let of = kind(point);
    while let Some((next, ended)) = before(screen, point) {
        if ended || kind(next) != of {
            break;
        }
        point = next;
    }
    point
}

/// Where Vim's `e` takes a cursor: the last square of the word it's
/// in, or of the next where it's at a word's end already; none where
/// no word comes after, where Vim's Normal cursor stays and its
/// Visual one goes a square past the last letter.
pub fn ends<T>(screen: &Term<T>, from: Point, word: Word) -> Option<Point> {
    let kind = |point: Point| word.kind(screen.grid()[point].c);
    let (mut point, _) = after(screen, from)?;
    while kind(point) == Kind::Blank {
        point = after(screen, point)?.0;
    }
    let of = kind(point);
    while let Some((next, ended)) = after(screen, point) {
        if ended || kind(next) != of {
            break;
        }
        point = next;
    }
    Some(point)
}

/// Where Vim's `ge` takes a cursor: the last square of the word
/// before the one it's in, or the empty line before; with neither
/// before it, the first square the screen holds.
pub fn end_back<T>(screen: &Term<T>, from: Point, word: Word) -> Point {
    let kind = |point: Point| word.kind(screen.grid()[point].c);
    let started = kind(from);
    let mut point = from;
    // Back out of the word it's in.
    loop {
        let Some((next, ended)) = before(screen, point) else {
            return point;
        };
        point = next;
        if started == Kind::Blank || ended || kind(point) != started {
            break;
        }
    }
    // Over the blanks to the word before, a line that ends being one.
    while kind(point) == Kind::Blank && !empty_line(screen, point) {
        match before(screen, point) {
            Some((next, _)) => point = next,
            None => break,
        }
    }
    point
}

/// Whether a letter is one of a word's: a letter, a figure or an
/// underscore.
pub fn lettered(letter: char) -> bool {
    Word::Small.kind(letter) == Kind::Letters
}

/// Whether the square before one, or the one `after` it, is on its
/// line and holds a word's letter: whether a word that starts or ends
/// on the square goes on past it.
pub fn goes_past<T>(screen: &Term<T>, point: Point, on: bool) -> bool {
    let beside = if on {
        after(screen, point)
    } else {
        before(screen, point)
    };
    beside.is_some_and(|(beside, ended)| !ended && lettered(screen.grid()[beside].c))
}

/// The word Vim's `*` and `#` seek from a cursor, and its first
/// square: the run of letters, figures and underscores the cursor is
/// on, or the first after it on its line; where the rest of the line
/// holds none, the run of marks it's on, or the first after it. None
/// where the rest of the line holds only blanks.
pub fn under<T>(screen: &Term<T>, from: Point) -> Option<(Point, String)> {
    let kind = |point: Point| Word::Small.kind(screen.grid()[point].c);
    // The first square of a kind, or of any but a kind, from the
    // cursor to its line's end.
    let first = |of: Kind, is: bool| {
        let mut point = from;
        while (kind(point) == of) != is {
            point = after(screen, point).filter(|(_, ended)| !ended)?.0;
        }
        Some(point)
    };
    let mut start = first(Kind::Letters, true).or_else(|| first(Kind::Blank, false))?;
    let of = kind(start);
    let same = |(beside, ended): &(Point, bool)| !ended && kind(*beside) == of;
    while let Some((beside, _)) = before(screen, start).filter(same) {
        start = beside;
    }
    let mut word = String::from(screen.grid()[start].c);
    let mut point = start;
    while let Some((beside, _)) = after(screen, point).filter(same) {
        word.push(screen.grid()[beside].c);
        point = beside;
    }
    Some((start, word))
}

/// The line Vim's `}` takes a cursor to from one, or its `{` when
/// `back`: over the lines that hold nothing where it stands, and over
/// those that hold something to the next that holds nothing. With no
/// such line left it is the screen's last line, or its first, where
/// `ends` allows one, and none where it doesn't: asked more paragraphs
/// than there are, Vim's cursor stays where it is.
pub fn paragraph<T>(screen: &Term<T>, from: Line, back: bool, ends: bool) -> Option<Line> {
    let empty = |line: Line| empty_line(screen, Point::new(line, Column(0)));
    let end = if back {
        screen.topmost_line()
    } else {
        screen.bottommost_line()
    };
    let (mut line, mut held) = (from, !empty(from));
    while line != end {
        line = if back { line - 1 } else { line + 1 };
        if held && empty(line) {
            return Some(line);
        }
        held = held || !empty(line);
    }
    ends.then_some(end)
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;

    use super::*;
    use crate::written::screen;

    /// Where Vim's `w` takes Normal's cursor, which with no word left
    /// on the screen stays on the last square of the one it's on.
    fn on<T>(screen: &Term<T>, from: Point, word: Word) -> Point {
        let (Ok(point) | Err(point)) = next(screen, from, word);
        point
    }

    /// Where Vim's `e` takes Normal's cursor, which stays where no
    /// word comes after.
    fn end<T>(screen: &Term<T>, from: Point, word: Word) -> Point {
        ends(screen, from, word).unwrap_or(from)
    }

    /// The squares a key visits pressed over and over from the
    /// screen's first, each as its row and column, until it moves no
    /// further or has moved `most` times.
    fn visits(
        screen: &Term<VoidListener>,
        from: (i32, usize),
        most: usize,
        key: impl Fn(&Term<VoidListener>, Point) -> Point,
    ) -> Vec<(i32, usize)> {
        let mut point = Point::new(Line(from.0), Column(from.1));
        let mut visited = Vec::new();
        for _ in 0..most {
            let next = key(screen, point);
            if next == point {
                break;
            }
            point = next;
            visited.push((point.line.0, point.column.0));
        }
        visited
    }

    #[test]
    fn w_stops_at_each_word_and_each_run_of_marks_as_vim_s_does() {
        let screen = screen("a == b.c->d  e_1");
        let small = visits(&screen, (0, 0), 8, |screen, point| {
            on(screen, point, Word::Small)
        });
        // From a: ==, b, the dot, c, ->, d, e_1, and then the empty
        // line under them.
        let first = [2, 5, 6, 7, 8, 10, 13].map(|column| (0, column));
        assert_eq!(small[..7], first);
        assert_eq!(small[7], (1, 0));
        let big = visits(&screen, (0, 0), 4, |screen, point| {
            on(screen, point, Word::Big)
        });
        assert_eq!(big, [(0, 2), (0, 5), (0, 13), (1, 0)]);
    }

    #[test]
    fn the_word_under_a_cursor_is_the_one_vim_s_star_seeks() {
        let screen = screen("foo bar.baz  x_1\r\n  -> caf\u{e9} !!\r\n\r\n  ...  \r\nsee it.");
        let word = |line: i32, column: usize| {
            under(&screen, Point::new(Line(line), Column(column)))
                .map(|(start, word)| (start.column.0, word))
        };
        let found = |column: usize, word: &str| Some((column, word.to_owned()));
        // The word the cursor is on, from wherever in it.
        assert_eq!(word(0, 0), found(0, "foo"));
        assert_eq!(word(0, 2), found(0, "foo"));
        assert_eq!(word(0, 9), found(8, "baz"));
        assert_eq!(word(0, 15), found(13, "x_1"));
        // On a blank or a mark, the first word after it on the line.
        assert_eq!(word(0, 3), found(4, "bar"));
        assert_eq!(word(0, 7), found(8, "baz"));
        assert_eq!(word(0, 11), found(13, "x_1"));
        assert_eq!(word(1, 0), found(5, "caf\u{e9}"));
        assert_eq!(word(1, 2), found(5, "caf\u{e9}"));
        // With no word left on the line, the run of marks the cursor
        // is on or the first after it, and not the word before it.
        assert_eq!(word(1, 9), found(10, "!!"));
        assert_eq!(word(1, 11), found(10, "!!"));
        assert_eq!(word(3, 0), found(2, "..."));
        assert_eq!(word(4, 6), found(6, "."));
        // And nothing where only blanks are left: a line's end isn't
        // read past.
        assert_eq!(word(1, 12), None);
        assert_eq!(word(2, 0), None);
        assert_eq!(word(3, 5), None);
    }

    #[test]
    fn the_word_under_a_cursor_is_whole_where_the_screen_wrapped_it() {
        // Twenty squares to a row: the word wraps after `wrap`.
        let rows = "012345678901234 wrapped on\r\nabcdefghijklmnopqrst\r\nuvw";
        let screen = screen(rows);
        let found = under(&screen, Point::new(Line(1), Column(1)));
        let start = Point::new(Line(0), Column(16));
        assert_eq!(found, Some((start, "wrapped".to_owned())));
        // A blank at a row's end reads on down the line it wrapped to
        // and no further.
        let found = under(&screen, Point::new(Line(1), Column(3)));
        assert_eq!(
            found,
            Some((Point::new(Line(1), Column(4)), "on".to_owned()))
        );
        assert_eq!(under(&screen, Point::new(Line(1), Column(6))), None);
        // A word goes on past a square where a letter is beside it on
        // its line, the row above or below one it wrapped across.
        let past = |line: i32, column: usize, on: bool| {
            goes_past(&screen, Point::new(Line(line), Column(column)), on)
        };
        assert!(past(0, 19, true), "wrap ended at the row's end");
        assert!(past(1, 0, false), "ped began at the row's start");
        assert!(!past(0, 16, false), "wrapped began before its w");
        assert!(!past(1, 2, true), "wrapped went on past its d");
        // A line's end parts two words whatever the rows hold.
        assert!(!past(2, 19, true), "a word went on down a line");
        assert!(!past(3, 0, false), "a word began up a line");
    }

    #[test]
    fn b_goes_back_over_the_same_stops() {
        let screen = screen("a == b.c->d  e_1");
        let small = visits(&screen, (0, 15), 9, |screen, point| {
            back(screen, point, Word::Small)
        });
        let columns: Vec<usize> = small.iter().map(|(_, column)| *column).collect();
        assert_eq!(columns, [13, 10, 8, 7, 6, 5, 2, 0]);
        let big = visits(&screen, (0, 15), 9, |screen, point| {
            back(screen, point, Word::Big)
        });
        let columns: Vec<usize> = big.iter().map(|(_, column)| *column).collect();
        assert_eq!(columns, [13, 5, 2, 0]);
    }

    #[test]
    fn e_goes_to_each_word_s_last_square_and_stays_at_the_last() {
        let screen = screen("a == b.c->d  e_1");
        let small = visits(&screen, (0, 0), 9, |screen, point| {
            end(screen, point, Word::Small)
        });
        let columns: Vec<usize> = small.iter().map(|(_, column)| *column).collect();
        assert_eq!(columns, [3, 5, 6, 7, 9, 10, 15]);
        let big = visits(&screen, (0, 0), 9, |screen, point| {
            end(screen, point, Word::Big)
        });
        let columns: Vec<usize> = big.iter().map(|(_, column)| *column).collect();
        assert_eq!(columns, [3, 10, 15]);
    }

    /// Three screens: two of words over lines that hold nothing and
    /// an indent, the second ending on a line that holds nothing,
    /// and one whose first line, of thirty letters, the screen wraps
    /// onto two rows.
    const SCREENS: [&str; 3] = [
        "on two  ab.cd\r\n\r\n  x (y\r\nz) end\r\n\r\nq",
        "  a b\r\n\r\n\r\nc.d\r\ne\r\n",
        "abcdefghijklmnopqrstuvwxyz  yz\r\nnext one\r\n\r\nc\r\nd",
    ];

    /// Where Neovim 0.12.6's `ge` and `gE` took its cursor on them,
    /// an empty line between two screens' asks: from every square of
    /// the first two and every third of the last, each key alone and
    /// after a count of 2, 3 and 9. An ask is the cursor's line, from
    /// one, and its square, from none, the keys, and after the equals
    /// sign the line and square it went to.
    const BACKED: &str = include_str!("words.neovim.txt");

    #[test]
    fn ge_goes_back_to_the_end_of_the_word_before_where_neovim_s_goes() {
        let mut read = Vec::new();
        for (lines, asks) in SCREENS.iter().zip(BACKED.split("\n\n")) {
            let screen = screen(lines);
            let wrapped = *lines == SCREENS[2];
            // The last screen's first line is its first two rows.
            let placed = |said: &str| {
                let (line, column) = said.split_once(',').expect("a line and a square");
                let line: i32 = line.parse().expect("a line");
                let column: usize = column.parse().expect("a square");
                match (wrapped, line) {
                    (true, 1) => Point::new(Line(i32::from(column >= 20)), Column(column % 20)),
                    (true, _) => Point::new(Line(line), Column(column)),
                    _ => Point::new(Line(line - 1), Column(column)),
                }
            };
            let differs = |ask: &&str| {
                let (from, to) = ask.split_once('=').expect("an ask and its answer");
                let (at, keys) = from.split_once(';').expect("a square and keys");
                let times = keys.trim_end_matches(['g', 'e', 'E']).parse().unwrap_or(1);
                let word = if keys.ends_with('E') {
                    Word::Big
                } else {
                    Word::Small
                };
                let back = |point, _| end_back(&screen, point, word);
                (0..times).fold(placed(at), back) != placed(to)
            };
            let differ: Vec<&str> = asks.split_whitespace().filter(differs).collect();
            assert_eq!(differ, [""; 0], "Neovim's went elsewhere");
            read.push(asks.split_whitespace().count());
        }
        assert_eq!(read, [224, 96, 128]);
    }

    #[test]
    fn a_word_the_screen_wrapped_is_one_and_a_line_s_end_parts_two() {
        // Twenty squares to a row: the first line wraps in the middle
        // of a word, the second ends flush with the row's last square.
        let screen = screen("0123456789 abcdefghijklmn\r\n01234567890123456789\r\nnext");
        let stops = visits(&screen, (0, 0), 4, |screen, point| {
            on(screen, point, Word::Small)
        });
        assert_eq!(stops, [(0, 11), (2, 0), (3, 0), (4, 0)]);
        let ends = visits(&screen, (0, 0), 4, |screen, point| {
            end(screen, point, Word::Small)
        });
        assert_eq!(ends, [(0, 9), (1, 4), (2, 19), (3, 3)]);
        let backs = visits(&screen, (3, 3), 5, |screen, point| {
            back(screen, point, Word::Small)
        });
        assert_eq!(backs, [(3, 0), (2, 0), (0, 11), (0, 0)]);
    }

    #[test]
    fn a_line_s_first_letter_is_past_its_indent_over_the_rows_it_wraps_across() {
        // Twenty-five blanks wrap, so the first line's first row
        // holds nothing and its first letter is on its second.
        let blanks = " ".repeat(25);
        let screen = screen(&format!("{blanks}x yz\r\n  two\r\n\r\n{blanks}"));
        let first = |row, column| {
            let at = first_letter(&screen, Point::new(Line(row), Column(column)));
            (at.line.0, at.column.0)
        };
        assert_eq!([first(0, 0), first(0, 19), first(1, 8)], [(1, 5); 3]);
        assert_eq!([first(2, 0), first(2, 2), first(2, 4)], [(2, 2); 3]);
        // A line that holds nothing has no letter: its first square.
        assert_eq!([first(3, 0), first(3, 7)], [(3, 0); 2]);
        // Nor has one of blanks alone, on whichever row of it.
        assert_eq!([first(4, 9), first(5, 3)], [(4, 0); 2]);
    }

    #[test]
    fn w_and_b_stop_at_a_line_that_holds_nothing_and_e_passes_it() {
        let screen = screen("one\r\n\r\n   \r\ntwo");
        let on_from = |from| {
            visits(&screen, from, 2, |screen, point| {
                on(screen, point, Word::Small)
            })
        };
        // The second row is empty; the third holds only blanks, which
        // is empty on a screen, where nothing says a blank was typed.
        assert_eq!(on_from((0, 0)), [(1, 0), (2, 0)]);
        assert_eq!(on_from((2, 0)), [(3, 0), (4, 0)]);
        let backs = visits(&screen, (3, 0), 3, |screen, point| {
            back(screen, point, Word::Small)
        });
        assert_eq!(backs, [(2, 0), (1, 0), (0, 0)]);
        let ends = visits(&screen, (0, 0), 3, |screen, point| {
            end(screen, point, Word::Small)
        });
        assert_eq!(ends, [(0, 2), (3, 2)]);
    }

    #[test]
    fn a_wide_letter_is_one_square_of_its_word() {
        let screen = screen("ab 漢字x cd");
        let stops = visits(&screen, (0, 0), 3, |screen, point| {
            on(screen, point, Word::Small)
        });
        assert_eq!(stops, [(0, 3), (0, 9), (1, 0)]);
        let ends = visits(&screen, (0, 0), 3, |screen, point| {
            end(screen, point, Word::Small)
        });
        assert_eq!(ends, [(0, 1), (0, 7), (0, 10)]);
        let backs = visits(&screen, (0, 9), 2, |screen, point| {
            back(screen, point, Word::Small)
        });
        assert_eq!(backs, [(0, 3), (0, 0)]);
    }
}
