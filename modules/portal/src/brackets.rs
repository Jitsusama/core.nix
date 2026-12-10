//! Vim's `%` on a cell's screen: where it takes a cursor, to the
//! other end of the bracket it's on, or of the next one on its line
//! (Joel, 2026-12-06: "our UIs' keys must feel exactly like Neovim").
//!
//! The brackets are the three pairs his editor's `matchpairs` names,
//! round, square and curly. The other end is found as his editor
//! finds one on a terminal's page, with the match plugin it loads
//! for itself: brackets of the one kind are counted off against each
//! other, through every line the screen keeps, and a quote or a
//! backslash is a letter like any other. Where the line holds no
//! bracket at the cursor or after it, or the one found has no other
//! end, the cursor stays. A line is what the screen wrapped across
//! its rows, as it is for Vim's words (`words`).

use alacritty_terminal::index::Point;
use alacritty_terminal::term::Term;

use crate::words::{after, before};

/// The pairs `%` goes between, each with its opening end first.
const PAIRS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

/// The other end of the pair a letter is one end of, and whether it
/// lies back from it; none for a letter that's no bracket.
fn other(letter: char) -> Option<(char, bool)> {
    PAIRS.iter().find_map(|&(opens, closes)| match letter {
        end if end == opens => Some((closes, false)),
        end if end == closes => Some((opens, true)),
        _ => None,
    })
}

/// Where `%` takes a cursor: the square it stood on where its line
/// holds no bracket from there on, or that bracket has no other end.
pub fn to<T>(screen: &Term<T>, from: Point) -> Point {
    let held = |at: Point| screen.grid()[at].c;
    let along = |at: &Point| after(screen, *at).filter(|(_, ended)| !ended);
    let mut line = std::iter::successors(Some(from), |at| along(at).map(|(next, _)| next));
    let found = line.find_map(|at| other(held(at)).map(|end| (at, held(at), end)));
    let Some((start, own, (wanted, back))) = found else {
        return from;
    };
    let next = |at: &Point| {
        let stepped = if back {
            before(screen, *at)
        } else {
            after(screen, *at)
        };
        stepped.map(|(point, _)| point)
    };
    // Each of its own kind met on the way has an end of its own
    // to pass before this one's.
    let mut nested = 0_usize;
    for at in std::iter::successors(next(&start), next) {
        match held(at) {
            letter if letter == own => nested += 1,
            letter if letter == wanted && nested == 0 => return at,
            letter if letter == wanted => nested -= 1,
            _ => {}
        }
    }
    from
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::index::{Column, Line};

    use super::*;
    use crate::written::screen;

    /// Five lines on a screen twenty squares wide, the fifth wrapped
    /// onto a second row: the lines Neovim 0.12.6 was asked `%` on,
    /// whose answers the tests hold.
    const LINES: &str =
        "a (b [c] {d}) e\r\nf(a,\r\n  [b, {c}],\r\n  d) x ) (\r\nabcdefghijklmnopq (rs tu) v";

    /// Where `%` takes a cursor from a square of a screen.
    fn gone_on(screen: &Term<VoidListener>, from: (i32, usize)) -> (i32, usize) {
        let point = to(screen, Point::new(Line(from.0), Column(from.1)));
        (point.line.0, point.column.0)
    }

    fn gone(from: (i32, usize)) -> (i32, usize) {
        gone_on(&screen(LINES), from)
    }

    #[test]
    fn the_bracket_under_the_cursor_or_the_next_on_its_line_goes_to_its_other_end() {
        let ends = [12, 12, 12, 7, 7, 7, 5, 5, 11, 11, 9, 9, 2];
        for (from, to) in ends.into_iter().enumerate() {
            assert_eq!(gone((0, from)), (0, to), "from square {from}");
        }
        // Twice is back where the first bracket was, not the cursor.
        let screen = screen(LINES);
        assert_eq!(gone_on(&screen, gone_on(&screen, (0, 0))), (0, 2));
        assert_eq!(gone_on(&screen, gone_on(&screen, (0, 3))), (0, 5));
    }

    #[test]
    fn the_other_end_may_be_lines_away_and_those_of_its_kind_between_pair_off() {
        assert_eq!(gone((1, 0)), (3, 3));
        assert_eq!(gone((1, 1)), (3, 3));
        assert_eq!(gone((3, 0)), (1, 1));
        assert_eq!(gone((3, 3)), (1, 1));
        assert_eq!(gone((2, 0)), (2, 9));
        assert_eq!(gone((2, 9)), (2, 2));
        assert_eq!(gone((2, 6)), (2, 8));
        assert_eq!(gone((2, 8)), (2, 6));
        // Another kind between the two is no end of this one.
        let crossed = screen("( [ ) ]");
        assert_eq!(gone_on(&crossed, (0, 0)), (0, 4));
        assert_eq!(gone_on(&crossed, (0, 2)), (0, 6));
        let nested = screen("((a)(b))");
        assert_eq!(gone_on(&nested, (0, 0)), (0, 7));
        assert_eq!(gone_on(&nested, (0, 1)), (0, 3));
        assert_eq!(gone_on(&nested, (0, 4)), (0, 6));
        assert_eq!(gone_on(&nested, (0, 7)), (0, 0));
    }

    #[test]
    fn a_line_with_no_bracket_on_and_a_bracket_with_no_other_end_leave_the_cursor() {
        // None from the cursor on, though the line holds some before.
        assert_eq!(gone((0, 13)), (0, 13));
        assert_eq!(gone((0, 14)), (0, 14));
        assert_eq!(gone((1, 3)), (1, 3));
        assert_eq!(gone((2, 10)), (2, 10));
        // The next on the line is the one asked, though it has no
        // other end and one after it has.
        assert_eq!(gone((3, 4)), (3, 4));
        assert_eq!(gone((3, 7)), (3, 7));
        assert_eq!(gone((3, 8)), (3, 8));
        assert_eq!(gone((3, 9)), (3, 9));
        let only = screen("a ) (b)");
        assert_eq!(gone_on(&only, (0, 0)), (0, 0));
        assert_eq!(gone_on(&screen("a <b> c"), (0, 0)), (0, 0));
        assert_eq!(gone_on(&screen(""), (0, 0)), (0, 0));
    }

    #[test]
    fn a_line_the_screen_wrapped_is_one_line_to_find_the_next_bracket_on() {
        assert_eq!(gone((4, 0)), (5, 4));
        assert_eq!(gone((4, 18)), (5, 4));
        assert_eq!(gone((5, 0)), (4, 18));
        assert_eq!(gone((5, 4)), (4, 18));
        assert_eq!(gone((5, 5)), (5, 5));
    }

    #[test]
    fn a_quote_and_a_backslash_are_letters_like_any_other_to_it() {
        // His editor's own `%`, without its match plugin, reads these
        // three otherwise; with it, on a terminal's page, it's this.
        assert_eq!(gone_on(&screen("(a \")\" b) c"), (0, 0)), (0, 4));
        assert_eq!(gone_on(&screen("( \\) )"), (0, 0)), (0, 3));
        assert_eq!(gone_on(&screen("( \\( )"), (0, 0)), (0, 0));
        assert_eq!(gone_on(&screen("a \"(\" b (c)"), (0, 0)), (0, 0));
        // Over a wide letter, which is no bracket's end.
        assert_eq!(gone_on(&screen("\u{4e16} (\u{754c}) x"), (0, 0)), (0, 6));
    }
}
