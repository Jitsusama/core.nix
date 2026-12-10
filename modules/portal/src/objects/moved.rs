//! What `y` takes by a motion from Normal on a cell's screen, as
//! Vim's operator takes what one of its motions crosses: `yw`, `y$`,
//! `yfx`.
//!
//! A motion under an operator is his editor's own, which isn't
//! always where the same key takes a cursor, each followed here one
//! for one. `w` goes no further than the end of the line its last
//! word is on. `e` and `w` that run into the screen's end take up
//! to it all the same, and `b` what it crossed before the screen's
//! start. `h`, `l`, `0`, `w`, `b`, `{`, `}` and the keys back to a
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
//! along as it stood.

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Point};
use alacritty_terminal::term::Term;

use super::Place;
use super::operated::{Took, between};
use crate::modes::{Motion, Span};
use crate::words::{Word, first_letter, paragraph};
use crate::{brackets, letters};

impl<T> Place<'_, T> {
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
    let word = if big.contains(&motion) {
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
        // Either way from the cursor, and however many are asked.
        Motion::LineFirst => {
            let to = Place::on(screen, first_letter(screen, cursor), word);
            if to.stands() < stood.stands() {
                between(&to, stood, true)
            } else {
                between(&stood, to, true)
            }
        }
        Motion::LineEnd => {
            let mut to = stood.lines_on(false, times.saturating_sub(1))?;
            to.at = to.held.len();
            between(&stood, to, false)
        }
        Motion::Down | Motion::Up => return lines(&stood, motion == Motion::Up, times),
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

/// The lines from the cursor's to another, which is before it when
/// `back`, whole. The cursor goes to the first of them, as far
/// along it as it stood, or to its last letter.
fn whole<T>(stood: &Place<'_, T>, mut to: Place<'_, T>, back: bool) -> Took {
    to.at = stood.at.min(to.held.len().saturating_sub(1));
    let (first, last) = if back { (&to, stood) } else { (stood, &to) };
    let goes = first.square();
    let last = Point::new(last.rows.0, Column(0));
    Took {
        held: Some(((goes, last), Span::Lines)),
        goes,
        ends_its_line: false,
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
    use crossterm::event::{Event, KeyCode};

    use super::super::operated::tests::differing;
    use super::super::tests::square;
    use super::*;
    use crate::modes::{Does, Mode, Modes, Taken};
    use crate::pressed::{NONE, SHIFT, key, pressed};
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
        pressed(&mut modes, &[key(KeyCode::Esc, SHIFT)]);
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

    /// How many asks each screen answered, all as Neovim did.
    fn answered(screens: &[&str], asked_of: &str) -> Vec<usize> {
        let asks: Vec<&str> = asked_of.split("\n\n").collect();
        assert_eq!(asks.len(), screens.len(), "a screen's asks are missing");
        let mut read = Vec::new();
        for (at, (lines, asks)) in screens.iter().zip(asks).enumerate() {
            let placed = if at == 3 { rowed } else { square };
            let (differ, read_of) = differing(&mut screen(lines), asks, (asked, placed));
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

    #[test]
    fn y_takes_to_a_line_s_first_letter_and_to_the_lines_ends_what_neovim_s_takes() {
        let short = "ab\r\n\r\n   long one here\r\nx\r\n\r\ny";
        let screens = [SCREENS[0], SCREENS[1], SCREENS[2], SCREENS[3], short];
        assert_eq!(answered(&screens, ENDED), [112, 48, 188, 64, 88]);
    }
}
