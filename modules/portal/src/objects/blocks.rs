//! Vim's block objects on a cell's screen: what `i(` and `a(` take
//! while it selects, and the same of `[`, `{` and `<`, each named by
//! either of its brackets, a round one by `b` too and a curly by `B`.
//!
//! A block is the one round the cursor: from the nearest bracket
//! before it that nothing closed yet, to the one that closes it,
//! lines away or not. `a` takes the brackets too and `i` what's
//! between them, and a count takes that many blocks out. Over a
//! selection that already holds all a block has inside, `i` takes the
//! block round that one. Every case is his editor's own, its steps
//! followed one for one (`current_block`), so its corners are its
//! corners: a bracket after an odd run of backslashes is no bracket,
//! and quotes hide none; with no block round the cursor it takes the
//! next to open after it, each closing bracket on the way one more
//! to pass; an inside of one letter isn't grown; and where only its
//! line's indent stands before the closing bracket, the inside ends
//! with the line before and takes that line's end too: the cursor
//! goes to its break, a square past its last letter, or rests on
//! the letter where the row's letters reach the window's edge.

use alacritty_terminal::index::Point;
use alacritty_terminal::term::Term;

use super::{Place, Went};
use crate::words::{Kind, Word};

impl<T> Place<'_, T> {
    /// The letter it's on: none past a line's last.
    fn letter(&self) -> Option<char> {
        let on = self.held.get(self.at)?;
        Some(self.screen.grid()[*on].c)
    }

    /// Whether it's in its line's indent: on a blank with nothing
    /// but blanks before it.
    pub(super) fn in_the_indent(&self) -> bool {
        let blank = |square: &Point| Word::Big.kind(self.screen.grid()[*square].c) == Kind::Blank;
        self.at < self.held.len() && self.held[..=self.at].iter().all(blank)
    }

    /// Whether an odd run of backslashes stands just before it on
    /// its line, which makes a bracket there no bracket to Vim.
    fn escaped(&self) -> bool {
        let before = self.held[..self.at].iter().rev();
        let run = before.take_while(|square| self.screen.grid()[**square].c == '\\');
        run.count() % 2 == 1
    }

    /// The nearest bracket `seeks` names, back from it or on, that
    /// none of its pair between the two belongs to: each `pairs` on
    /// the way is one more `seeks` to pass. None where the screen
    /// holds no such bracket.
    fn finds(&self, (seeks, pairs): (char, char), back: bool) -> Option<Self> {
        let mut place = self.clone();
        let mut nested = 0_u32;
        loop {
            let went = if back {
                place.steps_back()
            } else {
                place.steps_on()
            };
            if went == Went::Nowhere {
                return None;
            }
            let bracket = place.letter().filter(|_| !place.escaped());
            if bracket == Some(pairs) {
                nested += 1;
            } else if bracket == Some(seeks) {
                if nested == 0 {
                    return Some(place);
                }
                nested -= 1;
            }
        }
    }
}

/// The two ends of a selection once a block object is taken `times`
/// over, from where it began and where the cursor stood: where it now
/// begins and where the cursor goes. `around` is `a(` for `i(`. None
/// where Vim takes nothing: no such block is round the selection or
/// after it, or the one there holds nothing for `i(` to take.
pub(super) fn taken<T>(
    screen: &Term<T>,
    (began, stood): (Point, Point),
    (around, opens, closes): (bool, char, char),
    times: u32,
) -> Option<(Point, Point)> {
    let began = Place::on(screen, began, Word::Big);
    let stood = Place::on(screen, stood, Word::Big);
    let (low, high) = if began.stands() < stood.stands() {
        (began, stood)
    } else {
        (stood, began)
    };
    let (start, end) = round(&low, low.stands() == high.stands(), (opens, closes), times)?;
    if around {
        return Some((start.square(), end.square()));
    }
    inside((start, end), (&low, &high), (opens, closes))
}

/// The two brackets of the block `times` out from a place, or of the
/// next to open after it where none is round it: `alone` is whether
/// no more than its square is selected. None where the screen holds
/// no such block.
pub(super) fn round<'a, T>(
    low: &Place<'a, T>,
    alone: bool,
    (opens, closes): (char, char),
    times: u32,
) -> Option<(Place<'a, T>, Place<'a, T>)> {
    let mut cursor = low.clone();
    if alone {
        // A curly block is sought from past the indent, and a cursor
        // on the bracket that opens one is inside it.
        while opens == '{' && cursor.in_the_indent() {
            cursor.steps_on();
        }
        if cursor.letter() == Some(opens) {
            cursor.at += 1;
        }
    }
    // With none round the cursor, the next to open after it.
    let back = cursor.finds((opens, closes), true).is_some();
    for _ in 0..times {
        cursor = cursor.finds((opens, closes), back)?;
    }
    let start = cursor;
    let end = start.finds((closes, opens), false)?;
    Some((start, end))
}

/// The two ends of what a block holds between its brackets, or of
/// what the block round it holds where that's no more than the
/// selection from `low` to `high` held already. None where the block
/// holds nothing, or no block is round one whose inside was held.
fn inside<'a, T>(
    (mut start, mut end): (Place<'a, T>, Place<'a, T>),
    (low, high): (&Place<'a, T>, &Place<'a, T>),
    (opens, closes): (char, char),
) -> Option<(Point, Point)> {
    loop {
        let mut cursor = end.clone();
        start.steps_on_a_letter();
        // Whether its line's indent alone stands before the bracket
        // that closes it: the bracket that opens it stands before
        // any indent here.
        let mut ends_a_line = cursor.at == 0;
        cursor.steps_back_a_letter();
        while cursor.in_the_indent() {
            ends_a_line = true;
            cursor.steps_back_a_letter();
        }
        if start.stands() == end.stands() {
            return None;
        }
        let more = start.stands() < low.stands() || high.stands() < cursor.stands();
        if more || start.stands() == cursor.stands() {
            if ends_a_line {
                cursor.at = cursor.held.len();
            }
            return Some((start.square(), cursor.rests()));
        }
        // It's no more than was selected: the block round that one.
        let mut before = low.clone();
        before.steps_back_a_letter();
        start = before.finds((opens, closes), true)?;
        end = start.finds((closes, opens), false)?;
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{differing, square};
    use crate::written::screen;

    /// Six lines on a screen twenty squares wide: blocks inside one
    /// another on a line and across lines, one whose closing bracket
    /// stands after its line's indent, some that hold nothing, and a
    /// bracket that closes nothing before one that opens nothing.
    /// Neovim 0.12.6 was asked each object on them, once and twice
    /// over, from every square alone and from longer selections, and
    /// by each key that names one.
    const NESTED: &str = "f(a, (b c)) [x]\r\nif (x) {\r\n  y[(z)];\r\n  }\r\n\
        <a <b> c> )(\r\n((x)) {} ()";

    /// Six more, with brackets after one backslash and after two, a
    /// round block over three lines and brackets side by side.
    const ESCAPED: &str = "a\\(b (c\\) d) \\\\(e)\r\n(\r\n  x\r\n  )\r\n\
        { y }  [[ ]]\r\n()(a)(( ))";

    /// And six with a block inside each of two kinds, its opening
    /// bracket after its line's indent: from the indent a curly one
    /// is the block that opens there, and a round one the block
    /// round it.
    const INDENTED: &str = "({\r\n  {a}\r\n  (b)\r\n})\r\n\r\n  (c) {d}";

    /// What it answered, an ask to a word as `objects` reads one,
    /// an empty line between two screens' asks.
    const ASKED: &str = include_str!("blocks.neovim.txt");

    #[test]
    fn each_block_object_takes_what_neovim_s_takes_from_every_selection_it_was_asked_on() {
        let screens = [(NESTED, 1368), (ESCAPED, 1008), (INDENTED, 536)];
        let asks: Vec<&str> = ASKED.split("\n\n").collect();
        assert_eq!(asks.len(), screens.len(), "a screen's asks are missing");
        for ((lines, read), asks) in screens.into_iter().zip(asks) {
            let (asked, differ) = differing(lines, asks);
            assert_eq!(asked, read, "the asks read");
            assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
        }
    }

    /// Three lines: a round block inside another, one over two
    /// lines and a curly one over the same two. Neovim 0.12.6 was
    /// asked the round objects on them, once and twice over, and
    /// the curly ones once, from every selection the screen can
    /// hold: each square it could begin on, with the cursor on each.
    const PAIRED: &str = "f(a (b) c)\r\n  (d {\r\n  e) }";

    /// What it answered.
    const ASKED_PAIRED: &str = include_str!("blocks.pairs.neovim.txt");

    #[test]
    fn a_block_object_takes_what_neovim_s_takes_from_every_two_ends_on_a_screen() {
        let (asked, differ) = differing(PAIRED, ASKED_PAIRED);
        assert_eq!(asked, 2904, "the asks read");
        assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
    }

    #[test]
    fn a_block_never_closed_or_one_that_holds_nothing_takes_nothing() {
        let screen = screen("no (round here\r\n() [x]");
        let took = |from: &str, around, (opens, closes)| {
            let ends = (square(from), square(from));
            super::taken(&screen, ends, (around, opens, closes), 1)
        };
        assert_eq!(took("1,5", false, ('(', ')')), None, "never closed");
        assert_eq!(took("1,5", true, ('(', ')')), None, "never closed");
        assert_eq!(took("1,5", false, ('{', '}')), None, "none on the screen");
        // With none round the cursor it's the next to open after it.
        let inside = Some((square("2,4"), square("2,4")));
        assert_eq!(took("1,5", false, ('[', ']')), inside);
        // One that holds nothing has no inside, yet its brackets.
        assert_eq!(took("2,0", false, ('(', ')')), None, "nothing inside");
        let both = Some((square("2,0"), square("2,1")));
        assert_eq!(took("2,0", true, ('(', ')')), both);
    }

    #[test]
    fn a_block_the_screen_wrapped_onto_a_second_row_is_on_one_line() {
        // Twenty squares to a row: the r ends the first, and the
        // block goes on along the second.
        let screen = screen("abcdefghijklmnop (qr stuv) x");
        let ends = (square("2,2"), square("2,2"));
        let inside = super::taken(&screen, ends, (false, '(', ')'), 1);
        assert_eq!(inside, Some((square("1,18"), square("2,4"))));
        let around = super::taken(&screen, ends, (true, '(', ')'), 1);
        assert_eq!(around, Some((square("1,17"), square("2,5"))));
    }
}
