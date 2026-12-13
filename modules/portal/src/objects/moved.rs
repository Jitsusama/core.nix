//! What `y` takes by a motion from Normal on a cell's screen, as
//! Vim's operator takes what one of its motions crosses: `yw`, `y$`,
//! `yfx`.
//!
//! A motion under an operator is his editor's own, which isn't
//! always where the same key takes a cursor, each followed here one
//! for one. `w` goes no further than the end of the line its last
//! word is on. `e` and `w` that run into the screen's end take up
//! to it all the same, and `b` what it crossed before the screen's
//! start; `ge` takes from the end of the word before to the square
//! it began on, and all before that where fewer words are than it
//! was asked. `h`, `l`, `0`, `w`, `b`, `{`, `}` and the keys back to a
//! letter leave out the square they end on, and the others take it;
//! `%` takes both brackets, whichever it began on. `j` and `k` take
//! whole lines, as many as the screen holds that way, and none
//! where it holds none; `$` after a count ends that many lines
//! down, likewise. A motion that ends before a line's first square
//! takes up to the end of the line before, and whole lines where
//! nothing but blanks stands before its start (operated.rs). `}`
//! onto the screen's last line takes that line's last letter too.
//! A key to a letter the line doesn't hold takes nothing, nor does
//! `%` with no bracket, nor `{` or `}` asked more paragraphs than
//! there are. `^` takes to the line's first letter from either
//! side of it, whatever count it's given. `G` and `gg` take whole
//! lines to the screen's last and first, the cursor's alone from
//! that end, and after `gg` the cursor rests on the first as far
//! along as it stood; after a count both take them to the line it
//! names, and the cursor rests on the earlier of the two. Ctrl+End
//! takes by letters to the last letter of the last line, or of the
//! line a count names, and that letter too; back to a line before
//! the cursor's it takes from that line's last letter to the
//! cursor's square, both. `+` takes
//! whole lines as `j` does and `_` one fewer, the cursor's alone
//! when it's alone; `-` takes them as `k` does, and the cursor
//! rests on the first letter of the first of them. `|` takes
//! between the cursor and the square a count names, from either
//! side of it, and never the line's last letter from before it.
//! To a mark, `'` takes whole lines from the cursor's to the
//! mark's, and the cursor rests on the earlier of where it stood
//! and the first letter of the mark's line; a backtick takes from
//! the earlier of the two squares up to the later.

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Point};
use alacritty_terminal::term::Term;

use super::Place;
use super::operated::{Took, between};
use crate::modes::{Motion, Span};
use crate::words::{Word, first_letter, paragraph};
use crate::{brackets, letters};

impl<T> Place<'_, T> {
    /// The line a count names, as the cursor's own counted `G` goes
    /// to one (`view::to`): the oldest row the screen keeps is its
    /// first, and past its last it's the last.
    fn on_line(&self, count: u32) -> Self {
        let rows = i32::try_from(self.screen.total_lines()).unwrap_or(i32::MAX);
        let asked = i32::try_from(count).unwrap_or(i32::MAX).clamp(1, rows);
        let mut to = self.clone();
        to.reads(self.screen.topmost_line() + (asked - 1));
        to
    }

    /// The line so many below its own, or above when `back`, or the
    /// screen's last that way where it holds fewer. None where one
    /// is asked and the screen holds none that way.
    fn lines_on(&self, back: bool, lines: u32) -> Option<Self> {
        let mut to = self.clone();
        for gone in 0..lines {
            let edge = if back {
                to.rows.0 <= to.screen.topmost_line()
            } else {
                to.on_the_last_line()
            };
            if edge && gone == 0 {
                return None;
            }
            if edge {
                break;
            }
            to.reads(if back { to.rows.0 - 1 } else { to.rows.1 + 1 });
        }
        Some(to)
    }
}

/// What `y` takes by a motion from the square the cursor stands on,
/// `times` over. None where the motion can't go at all.
pub(super) fn moved<T>(
    screen: &Term<T>,
    cursor: Point,
    motion: Motion,
    times: u32,
) -> Option<Took> {
    let big = [Motion::BigWordOn, Motion::BigWordBack, Motion::BigWordEnd];
    let word = if big.contains(&motion) || motion == Motion::BigWordEndBack {
        Word::Big
    } else {
        Word::Small
    };
    let stood = Place::on(screen, cursor, word);
    let mut to = stood.clone();
    let squares = usize::try_from(times).unwrap_or(usize::MAX);
    Some(match motion {
        Motion::Left | Motion::LineStart => {
            let by = if motion == Motion::Left {
                squares
            } else {
                to.at
            };
            to.at = to.at.saturating_sub(by);
            between(&to, stood, true)
        }
        Motion::Right => {
            to.at = to.at.saturating_add(squares).min(to.held.len());
            between(&stood, to, true)
        }
        // Either way from the cursor: to the line's first letter,
        // however many are asked, or to the square a count names,
        // which past the line's last letter is that letter.
        Motion::LineFirst | Motion::Column => {
            if motion == Motion::Column {
                to.at = squares
                    .saturating_sub(1)
                    .min(to.held.len().saturating_sub(1));
            } else {
                to = Place::on(screen, first_letter(screen, cursor), word);
            }
            either(stood, to)
        }
        Motion::LineEnd => {
            let mut to = stood.lines_on(false, times.saturating_sub(1))?;
            to.at = to.held.len();
            between(&stood, to, false)
        }
        Motion::Down | Motion::Up => return lines(&stood, motion == Motion::Up, times),
        Motion::FirstBelow => return lines(&stood, false, times),
        Motion::FirstHere => return lines(&stood, false, times.saturating_sub(1)),
        Motion::FirstAbove => {
            let mut took = lines(&stood, true, times)?;
            took.goes = first_letter(screen, took.goes);
            took
        }
        Motion::WordOn | Motion::BigWordOn => {
            // Each goes as far as the screen lets it, and only the
            // last of them stops at its line's end.
            let _ = (0..times)
                .rev()
                .all(|left| to.goes_to_the_next_start(left == 0));
            between(&stood, to, true)
        }
        Motion::WordEnd | Motion::BigWordEnd => {
            let _ = (0..times).all(|_| to.goes_to_the_end(false));
            between(&stood, to.after(), false)
        }
        Motion::WordBack | Motion::BigWordBack => {
            let _ = (0..times).all(|_| to.goes_to_the_start(false));
            between(&to, stood, true)
        }
        // With nothing before the cursor it takes nothing; with
        // fewer words than asked, all there is before it.
        Motion::WordEndBack | Motion::BigWordEndBack => {
            if !to.goes_back_to_an_end() {
                return None;
            }
            let _ = (1..times).all(|_| to.goes_back_to_an_end());
            between(&to, stood.after(), false)
        }
        Motion::ParagraphOn | Motion::ParagraphBack => {
            return paragraphs(&stood, motion == Motion::ParagraphBack, times);
        }
        Motion::Letter(letter) => {
            let found = letters::found(screen, stood.square(), letter, times)?;
            let to = Place::on(screen, found, word);
            if letter.back {
                between(&to, stood, true)
            } else {
                between(&stood, to.after(), false)
            }
        }
        Motion::Match => {
            let from = stood.square();
            let found = Some(brackets::to(screen, from)).filter(|found| *found != from)?;
            let to = Place::on(screen, found, word);
            let (first, last) = if to.stands() < stood.stands() {
                (to, stood)
            } else {
                (stood, to)
            };
            between(&first, last.after(), false)
        }
    })
}

/// The cursor's line and those to the one `times` below it, or above
/// when `back`, whole. The cursor goes to the first of them, as far
/// along it as it stood, or to its last letter.
fn lines<T>(stood: &Place<'_, T>, back: bool, times: u32) -> Option<Took> {
    Some(whole(stood, stood.lines_on(back, times)?, back))
}

/// The cursor's line and every one to the screen's last, or to its
/// first when `back`, whole: `yG` and `ygg`. From that end itself
/// it's the cursor's line alone.
pub(super) fn ended<T>(screen: &Term<T>, cursor: Point, back: bool) -> Took {
    let stood = Place::on(screen, cursor, Word::Big);
    let to = stood.lines_on(back, u32::MAX);
    whole(&stood, to.unwrap_or_else(|| stood.clone()), back)
}

/// The cursor's line and every one to the line a count names,
/// whole: `y3G` and `y3gg`. It's the line the cursor's own `3G`
/// goes to (`view::to`): the oldest row the screen keeps is its
/// first, and past its last it's the last.
pub(super) fn to_line<T>(screen: &Term<T>, cursor: Point, count: u32) -> Took {
    let stood = Place::on(screen, cursor, Word::Big);
    let to = stood.on_line(count);
    let back = to.rows.0 < stood.rows.0;
    whole(&stood, to, back)
}

/// What stands between the cursor and the last letter of the
/// screen's last line, or of the line a count names as `to_line`
/// reads one, both taken: `y` before Ctrl+End. Back to a line
/// before the cursor's it's from that line's last letter to the
/// cursor's square, and the cursor goes to that letter; a line
/// that holds nothing gives its end alone.
pub(super) fn to_last<T>(screen: &Term<T>, cursor: Point, line: Option<u32>) -> Took {
    let stood = Place::on(screen, cursor, Word::Big);
    let last = || stood.lines_on(false, u32::MAX);
    let mut to = match line {
        Some(count) => stood.on_line(count),
        None => last().unwrap_or_else(|| stood.clone()),
    };
    if to.rows.0 < stood.rows.0 {
        to.at = to.held.len().saturating_sub(1);
        return between(&to, stood.after(), false);
    }
    to.at = to.held.len();
    between(&stood, to, false)
}

/// The lines from the cursor's to another, which is before it when
/// `back`, whole. The cursor goes to the first of them, as far
/// along it as it stood, or to its last letter.
fn whole<T>(stood: &Place<'_, T>, mut to: Place<'_, T>, back: bool) -> Took {
    to.at = stood.at.min(to.held.len().saturating_sub(1));
    if back {
        spanned(&to, stood)
    } else {
        spanned(stood, &to)
    }
}

/// The lines from a place's to a later one's, whole, the cursor
/// going to the first of the two places.
fn spanned<T>(first: &Place<'_, T>, last: &Place<'_, T>) -> Took {
    let goes = first.square();
    let last = Point::new(last.rows.0, Column(0));
    Took {
        held: Some(((goes, last), Span::Lines)),
        goes,
        ends_its_line: false,
    }
}

/// What stands between two places, from whichever is the earlier
/// up to the later, whose square is left out.
fn either<T>(stood: Place<'_, T>, to: Place<'_, T>) -> Took {
    if to.stands() < stood.stands() {
        between(&to, stood, true)
    } else {
        between(&stood, to, true)
    }
}

/// What's taken between the cursor and a square he marked or the
/// cursor jumped from. By `lines` it's the whole lines from one to
/// the other, and the cursor goes to the earlier of where it stood
/// and the first letter of that square's line: `y'a`. Else it's
/// what stands between the two squares, the later left out, as
/// his editor takes a motion that stops before where it goes.
pub(super) fn to_square<T>(screen: &Term<T>, cursor: Point, to: Point, lines: bool) -> Took {
    let stood = Place::on(screen, cursor, Word::Big);
    if !lines {
        return either(stood, Place::on(screen, to, Word::Big));
    }
    let to = Place::on(screen, first_letter(screen, to), Word::Big);
    if to.stands() < stood.stands() {
        spanned(&to, &stood)
    } else {
        spanned(&stood, &to)
    }
}

/// What's taken to the line that holds nothing `times` paragraphs on
/// from the cursor's, or back: an end of the screen's lines is one
/// to go to for the last of them alone.
fn paragraphs<T>(stood: &Place<'_, T>, back: bool, times: u32) -> Option<Took> {
    let mut row = stood.square().line;
    for left in (0..times).rev() {
        row = paragraph(stood.screen, row, back, left == 0)?;
    }
    let mut to = stood.clone();
    to.reads(row);
    to.at = 0;
    if back {
        return Some(between(&to, stood.clone(), true));
    }
    // On the screen's last line his editor's cursor goes to the last
    // letter, which is then taken.
    if to.on_the_last_line() {
        to.at = to.held.len();
    }
    Some(between(stood, to, true))
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::index::Line;
    use crossterm::event::{Event, KeyCode};

    use super::super::operated::tests::differing;
    use super::super::tests::square;
    use super::*;
    use crate::modes::{Does, Mode, Modes, Taken};
    use crate::pressed::{CONTROL, NONE, SHIFT, key, pressed};
    use crate::written::screen;

    /// Four screens twenty squares wide: two of words over lines
    /// that hold nothing and an indent, the second ending on a line
    /// that holds nothing; one of letters to go to and brackets, on
    /// a line and over two; and one whose first line, of thirty
    /// letters, the screen wraps onto two rows.
    const SCREENS: [&str; 4] = [
        "on two  ab.cd\r\n\r\n  x (y\r\nz) end\r\n\r\nq",
        "  a b\r\n\r\n\r\nc.d\r\ne\r\n",
        "a.x,a x.a (x) [d]\r\nx {y (z) x} x\r\n\r\n  f(g) x\r\n(h\r\ni) x.x",
        "abcdefghijklmnopqrstuvwxyz  yz\r\nnext one\r\n\r\nc\r\nd",
    ];

    /// What Neovim 0.12.6 answered of `y` and a motion on them, an
    /// empty line between two screens' asks, each ask said as
    /// operated.rs says one. On the first two, from every square:
    /// each of `h l j k w b e W B E { }` once, twice and three times
    /// over, `0`, `$` alone and with counts, counts past what the
    /// screen holds, and `Y` with its own map. On the third: each
    /// key to a letter, once, twice and to a letter the line holds
    /// once, `;` and `,` after each, whose key and letter are said
    /// after them, and `%`. On the fourth, from every third square,
    /// some of each.
    const ASKED: &str = include_str!("moved.neovim.txt");

    /// What an ask's keys have `y` take, and how many times over.
    type Asked = fn(&str) -> (Taken, u32);

    /// The keys that type each letter of some.
    fn typed(keys: &str) -> Vec<Event> {
        let letter = |letter: char| {
            let held = if letter.is_uppercase() { SHIFT } else { NONE };
            key(KeyCode::Char(letter), held)
        };
        keys.chars().map(letter).collect()
    }

    /// What the keys of an ask have `y` take once Normal is pressed
    /// them, and how many times over: for `;` and `,` the key gone
    /// before them and its letter are said after, and pressed first.
    fn asked(keys: &str) -> (Taken, u32) {
        let mut modes = Modes::default();
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(modes.mode, Mode::Normal, "the keys aren't taken");
        let again = keys.find([';', ',']).map_or(keys.len(), |at| at + 1);
        let (keys, before) = keys.split_at(again);
        pressed(&mut modes, &typed(before));
        match pressed(&mut modes, &typed(keys))[..] {
            [Does::Yanks(taken, times)] => (taken, times),
            ref other => panic!("{keys} after {before:?} did {other:?}"),
        }
    }

    /// Where on a screen an ask's line and square are, the fourth
    /// screen's first line being its first two rows.
    fn rowed(at: &str) -> Point {
        let Point { line, column } = square(at);
        if line.0 > 0 {
            return Point::new(line + 1, column);
        }
        Point::new(line + i32::from(column.0 >= 20), Column(column.0 % 20))
    }

    /// What an ask to a mark has `y` take once Normal is pressed its
    /// keys and a letter: the mark's own line and square are said
    /// after an `@`, and are on the screen where `placed` reads one.
    fn marked(keys: &str, placed: fn(&str) -> Point) -> (Taken, u32) {
        let (keys, at) = keys.split_once('@').expect("a mark's square");
        let mut modes = Modes::default();
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        let lines = match pressed(&mut modes, &typed(&format!("{keys}a")))[..] {
            [Does::YanksTo(to)] => to.by_line(),
            ref other => panic!("{keys} and a letter did {other:?}"),
        };
        let to = placed(at);
        (Taken::To { to, lines }, 1)
    }

    fn to_a_mark(keys: &str) -> (Taken, u32) {
        marked(keys, square)
    }

    fn to_a_mark_on_rows(keys: &str) -> (Taken, u32) {
        marked(keys, rowed)
    }

    /// What an ask before Ctrl+End has `y` take once Normal is
    /// pressed its keys and then that one, which an ask says `CE`.
    fn to_the_last(keys: &str) -> (Taken, u32) {
        let before = keys.strip_suffix("CE").expect("an ask before Ctrl+End");
        let mut modes = Modes::default();
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        pressed(&mut modes, &typed(before));
        match pressed(&mut modes, &[key(KeyCode::End, CONTROL)])[..] {
            [Does::Yanks(taken, times)] => (taken, times),
            ref other => panic!("{keys} did {other:?}"),
        }
    }

    /// How many asks each screen answered, all as Neovim did.
    fn answered(screens: &[&str], asked_of: &str) -> Vec<usize> {
        answered_by(screens, asked_of, asked)
    }

    /// As `answered` counts them, an ask of no mark read by `plain`.
    fn answered_by(screens: &[&str], asked_of: &str, plain: Asked) -> Vec<usize> {
        let asks: Vec<&str> = asked_of.split("\n\n").collect();
        assert_eq!(asks.len(), screens.len(), "a screen's asks are missing");
        let mut read = Vec::new();
        for (at, (lines, asks)) in screens.iter().zip(asks).enumerate() {
            let wraps = *lines == SCREENS[3];
            let placed = if wraps { rowed } else { square };
            let asked: Asked = match (asks.contains('@'), wraps) {
                (false, _) => plain,
                (true, false) => to_a_mark,
                (true, true) => to_a_mark_on_rows,
            };
            let (differ, read_of) = differing(&mut screen(lines), asks, (asked, placed));
            assert!(read_of > 0, "screen {at} was asked nothing");
            assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
            read.push(read_of);
        }
        read
    }

    #[test]
    fn y_takes_by_each_motion_what_neovim_s_takes_from_every_square() {
        assert_eq!(answered(&SCREENS, ASKED), [1344, 576, 1175, 384]);
    }

    /// What it answered of `y^`, `y2^`, `yG` and `ygg` from every
    /// square of those and of a fifth, whose first line is shorter
    /// than its third: every third square of the fourth.
    const ENDED: &str = include_str!("ended.neovim.txt");

    /// That fifth screen.
    const SHORT: &str = "ab\r\n\r\n   long one here\r\nx\r\n\r\ny";

    #[test]
    fn y_takes_to_a_line_s_first_letter_and_to_the_lines_ends_what_neovim_s_takes() {
        let screens = [SCREENS[0], SCREENS[1], SCREENS[2], SCREENS[3], SHORT];
        assert_eq!(answered(&screens, ENDED), [112, 48, 188, 64, 88]);
    }

    /// What it answered of `y` to the line a count's percent of the
    /// way down names, from every square of the screens no line
    /// wraps on: `y1%` to `y100%`, some of each, past a hundred,
    /// and `2y25%`, `3y%` and `2y60%`, whose counts it multiplies.
    const PERCENTS: &str = include_str!("percents.neovim.txt");

    #[test]
    fn y_takes_to_the_line_a_percent_names_what_neovim_s_takes_from_every_square() {
        let asked = answered(&[SCREENS[0], SCREENS[1], SCREENS[2], SHORT], PERCENTS);
        assert_eq!(asked, [476, 204, 799, 374]);
    }

    /// What it answered of `y` to a line a count names, from every
    /// square of the screens no line wraps on: `y1G` to `y9G`,
    /// `y1gg` to `y9gg`, some of each, with `2yG`, `3ygg` and
    /// `2y2G`, whose counts it multiplies.
    const COUNTED: &str = include_str!("counted.neovim.txt");

    #[test]
    fn y_takes_to_the_line_a_count_names_what_neovim_s_takes_from_every_square() {
        let screens = [SCREENS[0], SCREENS[1], SCREENS[2], SHORT];
        assert_eq!(answered(&screens, COUNTED), [364, 156, 611, 286]);
    }

    /// What it answered of `y` back to a word's end on the first
    /// two and the fourth: `yge` and `ygE` alone and after a count
    /// of 2, 3 and 9, and `2y2ge`, from every square of the first
    /// two and every third of the fourth.
    const BACKED: &str = include_str!("backed.neovim.txt");

    #[test]
    fn y_takes_back_to_a_word_s_end_what_neovim_s_takes_from_every_square() {
        let screens = [SCREENS[0], SCREENS[1], SCREENS[3]];
        assert_eq!(answered(&screens, BACKED), [252, 108, 144]);
    }

    /// What it answered of `y` by `+`, `-` and `_` on the same
    /// three: each alone and after a count of 2, 3 and 9, with
    /// `2y2+`, `2y2_` and `2y2-`.
    const FIRSTS: &str = include_str!("firsts.neovim.txt");

    #[test]
    fn y_takes_by_plus_minus_and_underscore_what_neovim_s_takes_from_every_square() {
        let screens = [SCREENS[0], SCREENS[1], SCREENS[3]];
        assert_eq!(answered(&screens, FIRSTS), [420, 180, 240]);
    }

    /// What it answered of `y` by `|` on the same three: alone and
    /// after counts from 1 to 99, with `2y2|` and `3y|`.
    const COLUMNS: &str = include_str!("columns.neovim.txt");

    #[test]
    fn y_takes_to_the_column_a_count_names_what_neovim_s_takes_from_every_square() {
        let screens = [SCREENS[0], SCREENS[1], SCREENS[3]];
        assert_eq!(answered(&screens, COLUMNS), [252, 108, 144]);
    }

    /// What it answered of `y` to a mark of his own, by its line
    /// and by its square, with the mark on each square of the
    /// first two, the fourth and the fifth and the cursor on each:
    /// every third square of the fourth and every second of the
    /// fifth. An ask says the mark's line and square after an `@`.
    const MARKED: &str = include_str!("marked.neovim.txt");

    #[test]
    fn y_takes_to_a_mark_what_neovim_s_takes_from_every_square_with_it_on_each() {
        let screens = [SCREENS[0], SCREENS[1], SCREENS[3], SHORT];
        assert_eq!(answered(&screens, MARKED), [1568, 288, 512, 338]);
    }

    /// What it answered of `y` before Ctrl+End, which an ask says
    /// `CE`, from every square of the screens no line wraps on:
    /// alone, after counts from 1 to 9, and `2yCE`, `3yCE` and
    /// `2y2CE`, whose counts it multiplies. And alone from every
    /// square of the one whose first line wraps.
    const LASTS: &str = include_str!("lasts.neovim.txt");

    #[test]
    fn y_takes_to_the_last_letter_of_the_last_line_or_a_count_s_what_neovim_s_takes() {
        let screens = [SCREENS[0], SCREENS[1], SCREENS[2], SHORT, SCREENS[3]];
        let asked = answered_by(&screens, LASTS, to_the_last);
        assert_eq!(asked, [280, 120, 470, 220, 41], "the asks read");
    }

    /// The rows `y` took lines between and where its cursor went.
    type Rows = (Option<(i32, i32)>, (i32, usize));

    /// The first and last row `y` takes lines between from a square
    /// of a screen, the last being the first row of its line, and
    /// where the cursor then goes.
    fn rows_of(lines: &str, from: (i32, usize), (taken, times): (Taken, u32)) -> Rows {
        let screen = screen(lines);
        let cursor = Point::new(Line(from.0), Column(from.1));
        let took = super::super::operated(&screen, cursor, taken, times);
        let rows = |(first, last): (Point, Point)| {
            let (first, last) = (first.line.0, last.line.0);
            (first.min(last), first.max(last))
        };
        let held = took.held.map(|(ends, _)| rows(ends));
        (held, (took.goes.line.0, took.goes.column.0))
    }

    /// Those of `y` and the keys after it on the fourth screen.
    fn wrapped(from: (i32, usize), keys: &str) -> Rows {
        rows_of(SCREENS[3], from, asked(keys))
    }

    // His editor counts a line the window wraps as one, and the
    // cursor's own counted G here counts each row of it, so the
    // copy does too: the second row is the first line still.
    #[test]
    fn y_to_a_counted_line_counts_a_wrapped_line_s_rows_as_the_cursor_s_g_does() {
        // From the line after it, to either row of the wrapped one:
        // both lines whole, the cursor on the first as far along.
        assert_eq!(wrapped((2, 3), "y1G"), (Some((0, 2)), (0, 3)));
        assert_eq!(wrapped((2, 3), "y2G"), (Some((0, 2)), (0, 3)));
        // To its own row it's that line alone.
        assert_eq!(wrapped((2, 3), "y3gg"), (Some((2, 2)), (2, 3)));
        // From the wrapped line's second row to itself, by either
        // row's number: the line alone, the cursor where it stood.
        assert_eq!(wrapped((1, 4), "y1G"), (Some((0, 1)), (1, 4)));
        assert_eq!(wrapped((1, 4), "y2G"), (Some((0, 1)), (1, 4)));
        // And on from it, past the screen's last row to the last.
        assert_eq!(wrapped((0, 2), "y4G"), (Some((0, 3)), (0, 2)));
        assert_eq!(wrapped((0, 2), "y99G"), (Some((0, 5)), (0, 2)));
    }

    // The first line is the oldest the screen keeps, scrolled off
    // its top or not, as it is for the cursor's own counted G.
    #[test]
    fn y_to_a_counted_line_counts_from_the_oldest_line_scrolled_off_the_top() {
        // Eight lines on six rows: two are scrolled off, and the
        // third line is the first row shown.
        let lines = "one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\nseven\r\neight";
        let to = |from, keys| rows_of(lines, from, asked(keys));
        assert_eq!(to((1, 2), "y1G"), (Some((-2, 1)), (-2, 2)));
        assert_eq!(to((1, 2), "y2gg"), (Some((-1, 1)), (-1, 2)));
        assert_eq!(to((1, 2), "y4G"), (Some((1, 1)), (1, 2)));
        assert_eq!(to((1, 2), "y6G"), (Some((1, 3)), (1, 2)));
        assert_eq!(to((1, 2), "2y4G"), (Some((1, 5)), (1, 2)));
        assert_eq!(to((1, 2), "y9G"), (Some((1, 5)), (1, 2)));
        // No key says a count of none; were one said, it's the first.
        let none = rows_of(lines, (1, 2), (Taken::Line, 0));
        assert_eq!(none, (Some((-2, 1)), (-2, 2)));
    }
}
