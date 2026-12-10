//! Vim's keys to a letter of the cursor's line on a cell's screen:
//! where `f` and `F` take a cursor, onto the letter typed after, and
//! `t` and `T`, up to it; and `;` and `,`, which go again the same way
//! and the other (Joel, 2026-12-06: "our UIs' keys must feel exactly
//! like Neovim").
//!
//! A line is what the screen wrapped across its rows, as it is for
//! Vim's words (`words`), and ends at the last square that holds
//! anything: the blanks a screen keeps after it are no letters of it.
//! A count is that many of the letter on, and where the line holds
//! fewer the cursor stays, as Vim's does. Going again up to a letter
//! passes the one the cursor stands beside, where Vim's own `;` would
//! otherwise go nowhere; a count says which one and passes none.

use alacritty_terminal::index::Point;
use alacritty_terminal::term::Term;

use crate::modes::Letter;
use crate::words::{after, before};

/// The squares of a line on from one of them, or back from it, in the
/// order a cursor would cross them, to the line's own end.
fn along<T>(screen: &Term<T>, from: Point, back: bool) -> Vec<Point> {
    let next = |at: &Point| {
        let stepped = if back {
            before(screen, *at)
        } else {
            after(screen, *at)
        };
        stepped.filter(|(_, ended)| !ended).map(|(point, _)| point)
    };
    let mut squares: Vec<Point> = std::iter::successors(next(&from), next).collect();
    if !back {
        let held = squares.iter().rposition(|at| screen.grid()[*at].c != ' ');
        squares.truncate(held.map_or(0, |last| last + 1));
    }
    squares
}

/// Where a key to a letter of the line takes a cursor: the square it
/// stood on where the line holds no such letter, or fewer than
/// `times` of them.
pub fn to<T>(screen: &Term<T>, from: Point, to: Letter, times: u32) -> Point {
    found(screen, from, to, times).unwrap_or(from)
}

/// The same, for an operator, which takes a letter where the key
/// goes up to the one beside the cursor and nothing where the line
/// holds none: none then, and the square it stood on for the first.
pub fn found<T>(screen: &Term<T>, from: Point, to: Letter, times: u32) -> Option<Point> {
    let squares = along(screen, from, to.back);
    let passed = usize::from(to.till && to.again && times == 1);
    let nth = usize::try_from(times.saturating_sub(1)).unwrap_or(usize::MAX);
    let (at, square) = squares
        .iter()
        .enumerate()
        .skip(passed)
        .filter(|(_, at)| screen.grid()[**at].c == to.letter)
        .nth(nth)?;
    Some(match at {
        0 if to.till => from,
        at if to.till => squares[at - 1],
        _ => *square,
    })
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::index::{Column, Line};

    use super::*;
    use crate::written::screen;

    /// Five lines on a screen twenty squares wide, the fourth wrapped
    /// onto a second row: the lines Neovim 0.12.6 was asked the same
    /// keys on, whose answers the tests hold.
    const LINES: &str =
        "one two one two one\r\na.b.c.d x\r\n\r\nabcdefghijabcdefghijabcd Z t\r\nlast o line";

    /// A key to a letter: `f`, `F`, `t` or `T` and the letter after.
    fn key(way: char, letter: char) -> Letter {
        Letter {
            letter,
            back: way.is_uppercase(),
            till: way.eq_ignore_ascii_case(&'t'),
            again: false,
        }
    }

    /// Where keys take a cursor from a square, each key with the
    /// count before it and whether it's `;`, `,` or the key itself.
    fn gone(from: (i32, usize), keys: &[(u32, char, Letter)]) -> (i32, usize) {
        gone_on(&screen(LINES), from, keys)
    }

    fn gone_on(
        screen: &Term<VoidListener>,
        from: (i32, usize),
        keys: &[(u32, char, Letter)],
    ) -> (i32, usize) {
        let mut point = Point::new(Line(from.0), Column(from.1));
        for (times, how, letter) in keys {
            let asked = match how {
                ';' => Letter {
                    again: true,
                    ..*letter
                },
                ',' => Letter {
                    again: true,
                    back: !letter.back,
                    ..*letter
                },
                _ => *letter,
            };
            point = to(screen, point, asked, *times);
        }
        (point.line.0, point.column.0)
    }

    #[test]
    fn f_and_capital_f_go_onto_the_count_s_letter_of_the_line_or_nowhere() {
        let on = |from, times, way, letter| gone(from, &[(times, way, key(way, letter))]);
        assert_eq!(on((0, 0), 1, 'f', 'o'), (0, 6));
        assert_eq!(on((0, 0), 2, 'f', 'o'), (0, 8));
        assert_eq!(on((0, 0), 4, 'f', 'o'), (0, 16));
        // Fewer than the count on the line, and the cursor stays.
        assert_eq!(on((0, 0), 5, 'f', 'o'), (0, 0));
        assert_eq!(on((0, 18), 1, 'F', 'o'), (0, 16));
        assert_eq!(on((0, 18), 2, 'F', 'o'), (0, 14));
        assert_eq!(on((0, 18), 9, 'F', 'o'), (0, 18));
        // The letter under the cursor is never the one found.
        assert_eq!(on((0, 6), 1, 'f', 'o'), (0, 8));
        assert_eq!(on((0, 6), 1, 'F', 'o'), (0, 0));
        assert_eq!(on((0, 0), 1, 'f', 'z'), (0, 0));
        // Its case is the letter's own.
        assert_eq!(on((0, 6), 1, 'F', 'O'), (0, 6));
        // Never past the line, on or back.
        assert_eq!(on((0, 18), 1, 'f', 'l'), (0, 18));
        assert_eq!(on((5, 0), 1, 'F', 'e'), (5, 0));
        assert_eq!(on((2, 0), 1, 'f', 'x'), (2, 0));
        assert_eq!(on((1, 8), 1, 'F', 'a'), (1, 0));
        assert_eq!(on((1, 8), 1, 'F', 'x'), (1, 8));
    }

    #[test]
    fn a_blank_is_a_letter_of_the_line_but_for_the_blanks_after_its_end() {
        let on = |from, times, way| gone(from, &[(times, way, key(way, ' '))]);
        assert_eq!(on((0, 0), 1, 'f'), (0, 3));
        assert_eq!(on((0, 0), 4, 'f'), (0, 15));
        assert_eq!(on((0, 0), 5, 'f'), (0, 0));
        // The screen's own blanks after the last word are none of it.
        assert_eq!(on((0, 16), 1, 'f'), (0, 16));
        assert_eq!(on((2, 0), 1, 'f'), (2, 0));
        assert_eq!(on((5, 0), 2, 'f'), (5, 6));
        assert_eq!(on((5, 10), 1, 'F'), (5, 6));
        assert_eq!(on((5, 10), 1, 'T'), (5, 7));
    }

    #[test]
    fn t_and_capital_t_stop_a_square_short_of_the_letter() {
        let on = |from, times, way, letter| gone(from, &[(times, way, key(way, letter))]);
        assert_eq!(on((0, 0), 1, 't', 'o'), (0, 5));
        assert_eq!(on((0, 0), 2, 't', 'o'), (0, 7));
        assert_eq!(on((0, 18), 1, 'T', 'o'), (0, 17));
        // Beside the letter already, the cursor stays where it is.
        assert_eq!(on((0, 0), 1, 't', 'n'), (0, 0));
        assert_eq!(on((0, 18), 1, 'T', 'n'), (0, 18));
        assert_eq!(on((0, 5), 1, 't', 'o'), (0, 5));
        assert_eq!(on((0, 7), 1, 'T', 'o'), (0, 7));
        assert_eq!(on((1, 0), 1, 't', '.'), (1, 0));
        assert_eq!(on((1, 8), 1, 'T', 'a'), (1, 1));
        assert_eq!(on((2, 0), 1, 'T', 'x'), (2, 0));
    }

    #[test]
    fn semicolon_goes_again_the_same_way_and_comma_the_other() {
        let f = key('f', 'o');
        let capital = key('F', 'o');
        assert_eq!(gone((0, 0), &[(1, 'f', f), (1, ';', f)]), (0, 8));
        assert_eq!(gone((0, 0), &[(1, 'f', f), (2, ';', f)]), (0, 14));
        assert_eq!(gone((0, 0), &[(2, 'f', f), (1, ';', f)]), (0, 14));
        let run = [(1, 'f', f), (1, ';', f), (1, ',', f)];
        assert_eq!(gone((0, 0), &run), (0, 6));
        assert_eq!(gone((0, 0), &[(1, 'f', f), (1, ',', f)]), (0, 0));
        // More than the line holds, and the cursor stays.
        assert_eq!(gone((0, 0), &[(1, 'f', f), (9, ';', f)]), (0, 6));
        assert_eq!(
            gone((0, 18), &[(1, 'F', capital), (1, ';', capital)]),
            (0, 14)
        );
        assert_eq!(
            gone((0, 18), &[(1, 'F', capital), (1, ',', capital)]),
            (0, 16)
        );
        let run = [(1, 'F', capital), (2, ',', capital)];
        assert_eq!(gone((0, 8), &run), (0, 14));
        let dot = key('f', '.');
        assert_eq!(gone((1, 0), &[(1, 'f', dot), (3, ';', dot)]), (1, 1));
        // On a line that holds nothing there's nowhere to go.
        assert_eq!(gone((2, 0), &[(1, ';', f)]), (2, 0));
        // Onto a letter, the one beside the cursor is the next.
        let a = key('f', 'a');
        assert_eq!(gone_on(&screen("aabaa"), (0, 0), &[(1, ';', a)]), (0, 1));
        assert_eq!(gone_on(&screen("aabaa"), (0, 4), &[(1, ',', a)]), (0, 3));
    }

    #[test]
    fn going_again_up_to_a_letter_passes_the_one_beside_the_cursor() {
        let t = key('t', 'o');
        let capital = key('T', 'o');
        assert_eq!(gone((0, 0), &[(1, 't', t), (1, ';', t)]), (0, 7));
        let run = [(1, 't', t), (1, ';', t), (1, ';', t)];
        assert_eq!(gone((0, 0), &run), (0, 13));
        let run = [(1, 't', t), (1, ';', t), (1, ',', t)];
        assert_eq!(gone((0, 0), &run), (0, 1));
        assert_eq!(
            gone((0, 18), &[(1, 'T', capital), (1, ';', capital)]),
            (0, 15)
        );
        // The other way there's none past the one beside it.
        let run = [(1, 'T', capital), (1, ';', capital), (1, ',', capital)];
        assert_eq!(gone((0, 18), &run), (0, 15));
        // A count says which, and passes none.
        let dot = key('t', '.');
        assert_eq!(gone((1, 0), &[(1, 't', dot), (1, ';', dot)]), (1, 2));
        assert_eq!(gone((1, 0), &[(1, 't', dot), (2, ';', dot)]), (1, 2));
    }

    #[test]
    fn a_line_the_screen_wrapped_is_one_line_to_them() {
        let on = |from, times, way, letter| gone(from, &[(times, way, key(way, letter))]);
        assert_eq!(on((3, 0), 1, 'f', 'Z'), (4, 5));
        assert_eq!(on((3, 0), 2, 'f', 'a'), (4, 0));
        assert_eq!(on((3, 0), 3, 'f', 'a'), (3, 0));
        assert_eq!(on((4, 7), 1, 'F', 'a'), (4, 0));
        assert_eq!(on((4, 7), 2, 'F', 'a'), (3, 10));
        assert_eq!(on((4, 7), 3, 'F', 'a'), (3, 0));
        assert_eq!(on((4, 7), 4, 'F', 'a'), (4, 7));
        assert_eq!(on((3, 0), 1, 't', 'Z'), (4, 4));
        // Up to a letter at a row's start is the row before's end.
        assert_eq!(on((3, 18), 1, 't', 'a'), (3, 19));
        assert_eq!(on((4, 1), 1, 'T', 'j'), (4, 0));
        assert_eq!(on((4, 1), 1, 'T', 'a'), (4, 1));
        let j = key('T', 'j');
        assert_eq!(gone((4, 1), &[(1, 'T', j), (1, ';', j)]), (3, 10));
        let a = key('t', 'a');
        assert_eq!(gone((3, 18), &[(1, 't', a), (1, ';', a)]), (3, 19));
        let d = key('T', 'd');
        assert_eq!(gone((4, 7), &[(1, 'T', d), (1, ';', d)]), (3, 14));
    }

    #[test]
    fn a_wide_letter_is_one_square_to_go_onto_or_stop_beside() {
        let wide = screen("ab漢x字cd");
        let on = |from, way, letter| gone_on(&wide, from, &[(1, way, key(way, letter))]);
        assert_eq!(on((0, 0), 'f', '漢'), (0, 2));
        assert_eq!(on((0, 0), 'f', '字'), (0, 5));
        // Up to the letter after a wide one the cursor is on the wide
        // letter's first square, and back up to one on the square
        // after both of its.
        assert_eq!(on((0, 0), 't', 'x'), (0, 2));
        assert_eq!(on((0, 8), 'T', '漢'), (0, 4));
        assert_eq!(on((0, 8), 'T', 'x'), (0, 5));
    }
}
