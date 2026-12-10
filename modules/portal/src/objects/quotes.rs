//! Vim's quote objects on a cell's screen: what `i"` and `a"` take
//! while it selects, and the same of `'` and a backtick.
//!
//! A quote object is of one line, as his editor's is: a selection
//! over two lines takes none. From one square it takes what stands
//! between the quote before the cursor and the next after that, or
//! with none before it the first pair after; on a quote, the pair
//! that quote is one of, counted from the line's start. `a` takes
//! the quotes too and the blanks after them, or those before with
//! none after, and a count of two takes the quotes and no blanks.
//! Over a longer selection it takes more, as his editor does: the
//! quotes round an inside already held, or the pair after the one
//! the cursor's on. Every case is his editor's own, its steps
//! followed one for one (`current_quote`), so its corners are its
//! corners: a quote after a backslash closes nothing, yet opens.

use std::cmp::Ordering;

use alacritty_terminal::index::Point;
use alacritty_terminal::term::Term;

use super::Place;
use crate::words::{Kind, Word};

/// A line's letters, and the quote an object is asked of on it.
struct Quoted {
    line: Vec<char>,
    quote: char,
}

/// Where what's selected began, to the cursor: on its square, with
/// nothing longer selected, or before it or after it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Began {
    Here,
    Before,
    After,
}

impl Quoted {
    /// Whether a place on the line holds the quote.
    fn is(&self, at: usize) -> bool {
        self.line.get(at) == Some(&self.quote)
    }

    /// Whether a place on the line holds a blank.
    fn blank(&self, at: usize) -> bool {
        let letter = self.line.get(at);
        letter.is_some_and(|letter| Word::Big.kind(*letter) == Kind::Blank)
    }

    /// The first quote at a place or after it, one after a backslash
    /// passed over where the quote sought `closes` a pair.
    fn next(&self, mut at: usize, closes: bool) -> Option<usize> {
        loop {
            let letter = *self.line.get(at)?;
            if closes && letter == '\\' {
                at += 1;
                self.line.get(at)?;
            } else if letter == self.quote {
                return Some(at);
            }
            at += 1;
        }
    }

    /// The nearest quote before a place, or the line's start with
    /// none: one after an odd run of backslashes is passed over
    /// where the quote sought `opens` a pair.
    fn before(&self, mut at: usize, opens: bool) -> usize {
        while at > 0 {
            at -= 1;
            let escapes = self.line[..at].iter().rev();
            let run = escapes
                .take_while(|letter| opens && **letter == '\\')
                .count();
            if run % 2 == 1 {
                at -= run;
            } else if self.is(at) {
                break;
            }
        }
        at
    }

    /// The pair of quotes the object is of, for a cursor at a place
    /// of the line: where it opens and where it closes. None where
    /// the line holds no pair for it.
    fn pair(&self, cursor: usize, began: Began) -> Option<(usize, usize)> {
        if began != Began::Here && self.is(cursor) {
            // More is selected and the cursor's on a quote, which is
            // taken for the far one of a pair: the pair after it.
            if began == Began::Before {
                let opens = self.next(cursor + 1, false)?;
                let closes = self.next(opens + 1, true);
                // With none to close it, the cursor's opened one.
                return Some(closes.map_or((cursor, opens), |closes| (opens, closes)));
            }
            let closes = self.before(cursor, false);
            if !self.is(closes) {
                return None;
            }
            let opens = self.before(closes, true);
            if self.is(opens) {
                return Some((opens, closes));
            }
            // With none to open it, the cursor's closed one.
            return Some((closes, cursor));
        }
        if self.is(cursor) || began != Began::Here {
            // On a quote, or between two pairs: which it is of is
            // counted from the line's start.
            let from = match began {
                Began::Here => cursor,
                Began::Before => self.next(cursor, false)?,
                Began::After => self.before(cursor, false),
            };
            let mut opens = 0;
            loop {
                opens = self.next(opens, false).filter(|opens| *opens <= from)?;
                let closes = self.next(opens + 1, true)?;
                if from <= closes {
                    return Some((opens, closes));
                }
                opens = closes + 1;
            }
        }
        let mut opens = self.before(cursor, true);
        if !self.is(opens) {
            opens = self.next(opens, false)?;
        }
        Some((opens, self.next(opens + 1, true)?))
    }
}

/// The two ends of a selection once a quote object is taken, from
/// where it began and where the cursor stood: where it now begins
/// and where the cursor goes. `around` is `a"` for `i"`, and `times`
/// past one takes the quotes with no blanks. None where Vim takes
/// nothing: the selection is over two lines, or its line holds no
/// pair of the quote for it.
pub(super) fn taken<T>(
    screen: &Term<T>,
    (began, stood): (Point, Point),
    (around, quote): (bool, char),
    times: u32,
) -> Option<(Point, Point)> {
    let mut began = Place::on(screen, began, Word::Big);
    let mut stood = Place::on(screen, stood, Word::Big);
    if began.rows != stood.rows {
        return None;
    }
    let line = stood.held.iter().map(|square| screen.grid()[*square].c);
    let line = Quoted {
        line: line.collect(),
        quote,
    };
    let (low, high) = (began.at.min(stood.at), began.at.max(stood.at));
    let lies = match began.at.cmp(&stood.at) {
        Ordering::Less => Began::Before,
        Ordering::Equal => Began::Here,
        Ordering::Greater => Began::After,
    };
    // Whether quotes stand just outside what's selected, and whether
    // it holds one.
    let empty = lies == Began::Here;
    let inside = !empty && low > 0 && line.is(low - 1) && line.is(high + 1);
    let quoted = (low..=high).any(|at| line.is(at));
    let (mut opens, mut closes) = line.pair(stood.at, lies)?;
    if around {
        let after = closes;
        while line.blank(closes + 1) {
            closes += 1;
        }
        while closes == after && opens > 0 && line.blank(opens - 1) {
            opens -= 1;
        }
    }
    // An inside already held is taken with its quotes next.
    let whole = around || times > 1 || inside;
    if !whole {
        opens += 1;
    }
    // Asked only where it's used: a pair found behind a cursor on a
    // quote may close on the line's first square, and its inside's
    // end is then never wanted.
    let ends = || if whole { closes } else { closes - 1 };
    if lies == Began::After {
        // The cursor is at the selection's start, and stays there.
        // Where it began goes to the object's end if no quote
        // stood just after it and it held none.
        let apart = !line.is(began.at + 1);
        if inside || (!quoted && apart) {
            began.at = ends();
        }
        stood.at = opens;
    } else {
        // Where it began stays, but where no quote stood just
        // before it and it held none.
        let apart = began.at == 0 || !line.is(began.at - 1);
        if empty || (!quoted && (inside || apart)) {
            began.at = opens;
        }
        stood.at = ends();
    }
    Some((began.square(), stood.square()))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{differing, square};
    use crate::written::screen;

    /// Six lines on a screen twenty squares wide: two pairs on a
    /// line, the three quotes side by side and inside one another,
    /// quotes after a backslash, a pair that holds nothing, one
    /// never closed, blanks inside a pair and after it, and a line
    /// with no quote. Neovim 0.12.6 was asked each object on them,
    /// once and twice over, from every square alone and from longer
    /// selections begun before the cursor and after it.
    const LINES: &str = "say \"a b\" and \"c\"\r\n'x' \"it's\" \\\"q\\\" \"\r\n  `cmd \"in\" x`\r\n\
        \"\" \"a\"  \"b\r\nno quotes here\r\n\"sp  \"  'y'  z";

    /// What it answered, an ask to a word as `objects` reads one.
    const ASKED: &str = include_str!("quotes.neovim.txt");

    #[test]
    fn each_quote_object_takes_what_neovim_s_takes_from_every_selection_it_was_asked_on() {
        let (asked, differ) = differing(LINES, ASKED);
        assert_eq!(asked, 1356, "the asks read");
        assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
    }

    /// Two lines: two pairs with blanks between them, and a pair
    /// that holds nothing, a quote after a backslash, another kind
    /// of quote and one never closed. Neovim 0.12.6 was asked `i"`
    /// and `a"` on them, once and twice over, from every selection
    /// a line can hold: each square it could begin on, with the
    /// cursor on each.
    const PAIRED: &str = "a \"b c\"  d \"e\"\r\n\"\" x\\\"y\" 'q' \"z";

    /// What it answered.
    const ASKED_PAIRED: &str = include_str!("quotes.pairs.neovim.txt");

    #[test]
    fn a_quote_object_takes_what_neovim_s_takes_from_every_two_ends_on_a_line() {
        let (asked, differ) = differing(PAIRED, ASKED_PAIRED);
        assert_eq!(asked, 1684, "the asks read");
        assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
    }

    #[test]
    fn quotes_the_screen_wrapped_onto_a_second_row_are_on_one_line() {
        // Twenty squares to a row: the r ends the first, and what's
        // quoted goes on along the second.
        let wrapped = screen("abcdefghijklmnop \"qr stu\" x");
        let ends = (square("2,1"), square("2,1"));
        let inside = super::taken(&wrapped, ends, (false, '"'), 1);
        assert_eq!(inside, Some((square("1,18"), square("2,3"))));
        // Two lines of the cell's own are two lines: a selection
        // over both takes none, as Vim's doesn't.
        let apart = screen("say \"qr\r\nstu\" x");
        let over = (square("1,5"), square("2,1"));
        assert_eq!(super::taken(&apart, over, (false, '"'), 1), None);
        // And from one square, a quote on the next line closes none.
        let ends = (square("1,5"), square("1,5"));
        assert_eq!(super::taken(&apart, ends, (false, '"'), 1), None);
    }
}
