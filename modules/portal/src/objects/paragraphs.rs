//! Vim's paragraph objects on a cell's screen: what `ip` and `ap`
//! take while it selects.
//!
//! A paragraph is the lines that hold something between two that
//! hold nothing, a line being what the screen wrapped across its
//! rows. `ip` takes the paragraph the cursor's in, or the lines that
//! hold nothing it's among; `ap` the paragraph and the empty lines
//! after it, or those before with none after. The selection is then
//! by lines, as his editor's is. Over a selection of more lines than
//! one it takes one more instead, on from the cursor or back from
//! it, and the selection stays the kind it was. Every case is his
//! editor's own, its steps followed one for one (`current_par`),
//! but one: a line that opens with one of nroff's macros begins no
//! paragraph here, as it begins none for `{` and `}`.

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::Term;

use crate::modes::Span;
use crate::words::{Kind, Word, wraps};

/// The screen's lines from its first to its last: each one's first
/// row, and whether it holds nothing.
struct Lines(Vec<(Line, bool)>);

impl Lines {
    /// Reads the lines of a screen, what it scrolled away among them.
    fn of<T>(screen: &Term<T>) -> Self {
        let blank = |row: Line| {
            let squares = &screen.grid()[row];
            let mut held = (0..screen.columns()).map(|column| squares[Column(column)].c);
            held.all(|letter| Word::Big.kind(letter) == Kind::Blank)
        };
        let mut lines: Vec<(Line, bool)> = Vec::new();
        let mut wrapped = false;
        for row in (screen.topmost_line().0..=screen.bottommost_line().0).map(Line) {
            match lines.last_mut() {
                Some((_, empty)) if wrapped => *empty = *empty && blank(row),
                _ => lines.push((row, blank(row))),
            }
            wrapped = wraps(screen, row);
        }
        Self(lines)
    }

    /// Which line a row is one of.
    fn holding(&self, row: Line) -> usize {
        let after = self.0.partition_point(|(first, _)| *first <= row);
        after.saturating_sub(1)
    }

    /// Whether a line holds nothing.
    fn empty(&self, line: usize) -> bool {
        self.0[line].1
    }

    /// A line's first square.
    fn start(&self, line: usize) -> Point {
        Point::new(self.0[line].0, Column(0))
    }

    /// The line a selection over more lines than one goes to from
    /// the cursor's, `back` from it or on: over the lines of one kind
    /// next to it, those that hold something or those that hold
    /// nothing, and `around` over the other kind after them too,
    /// `times` over. It stops at the screen's edge.
    fn further(&self, mut line: usize, back: bool, around: bool, times: u32) -> usize {
        let edge = if back { 0 } else { self.0.len() - 1 };
        let next = |line: usize| if back { line - 1 } else { line + 1 };
        let runs = if around { 2 } else { 1 };
        for _ in 0..times.saturating_mul(runs) {
            if line == edge {
                break;
            }
            line = next(line);
            let empty = self.empty(line);
            while line != edge && self.empty(next(line)) == empty {
                line = next(line);
            }
        }
        line
    }

    /// The first line and the last of what an object takes round the
    /// cursor's line. None where it's asked more paragraphs than the
    /// screen holds after it.
    fn round(&self, cursor: usize, around: bool, times: u32) -> Option<(usize, usize)> {
        let lines = self.0.len();
        // Back to the first line of its paragraph, or of the lines
        // that hold nothing where it's among those.
        let among = self.empty(cursor);
        let mut start = cursor;
        while start > 0 && self.empty(start - 1) == among {
            start -= 1;
        }
        // The line after the last taken: past the empty lines first.
        let mut past = start;
        while past < lines && self.empty(past) {
            past += 1;
        }
        // Those were all `ip` is asked for once, begun among them.
        let mut left = times.saturating_sub(u32::from(!around && among));
        while left > 0 {
            left -= 1;
            if past == lines {
                return None;
            }
            // Only `ip` comes to empty lines here, and takes them as
            // it takes a paragraph.
            let empties = self.empty(past);
            if !empties {
                past += 1;
                while past < lines && !self.empty(past) {
                    past += 1;
                }
            }
            if left == 0 && among && around {
                break;
            }
            if around || empties {
                while past < lines && self.empty(past) {
                    past += 1;
                }
            }
        }
        // With no empty lines after it, `ap` takes those before.
        let last = past.saturating_sub(1);
        if around && !self.empty(last) {
            while start > 0 && self.empty(start - 1) {
                start -= 1;
            }
        }
        Some((start, last))
    }
}

/// The two ends of a selection once a paragraph object is taken, from
/// where it began and where the cursor stood, and the kind it then
/// is: where it now begins and where the cursor goes, which is the
/// first square of a line. `span` is the kind it was, `around` is
/// `ap` for `ip`, and `times` is how many it's asked. None where Vim
/// takes nothing: it's asked more than the screen holds.
pub(super) fn taken<T>(
    screen: &Term<T>,
    (began, stood): (Point, Point),
    span: Span,
    around: bool,
    times: u32,
) -> Option<((Point, Point), Span)> {
    let lines = Lines::of(screen);
    let (first, cursor) = (lines.holding(began.line), lines.holding(stood.line));
    if first != cursor {
        // More lines than one are selected: one more is taken, and
        // it stays the kind it was.
        let goes = lines.further(cursor, cursor < first, around, times);
        return Some(((began, lines.start(goes)), span));
    }
    let (start, end) = lines.round(cursor, around, times)?;
    if span == Span::Lines && start == cursor {
        // By lines from a paragraph's first line it would take what
        // it holds already, over and over: it goes on instead.
        let goes = lines.further(cursor, false, around, times);
        return Some(((began, lines.start(goes)), span));
    }
    let began = if start == first {
        began
    } else {
        lines.start(start)
    };
    Some(((began, lines.start(end)), Span::Lines))
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::index::{Column, Line, Point};

    use super::super::tests::square;
    use crate::modes::Span;
    use crate::written::screen;

    /// Twelve lines on a screen six rows high, so six have scrolled
    /// away: paragraphs of one line, two and three, with one line
    /// that holds nothing between them, and two, one of them blanks.
    const TWELVE: &str = "a b\r\ncc\r\n\r\n  \r\nd\r\n\r\ne e\r\nf\r\ng\r\n\r\n\r\nh";

    /// And a screen with one line that holds something, the second
    /// of its six.
    const ONE: &str = "\r\nx";

    /// What Neovim 0.12.6 answered of `ip` and `ap` on them, once,
    /// twice and three times over, begun by `v` and by `V` from
    /// every line with the cursor on every line: an ask as
    /// `objects` reads one, with the key that began the selection
    /// before the object's and the kind it then was after its ends.
    /// An empty line stands between the two screens' asks.
    const ASKED: &str = include_str!("paragraphs.neovim.txt");

    /// The kind of selection a letter of Neovim's says.
    fn kind(said: &str) -> Span {
        match said {
            "v" => Span::Letters,
            "V" => Span::Lines,
            _ => panic!("a selection is by letters or by lines, and this is {said}"),
        }
    }

    /// How many asks were read, and each whose answer isn't what the
    /// object takes on a screen that holds `lines`, of which `gone`
    /// have scrolled away.
    fn differing(lines: &str, gone: i32, asks: &str) -> (usize, Vec<String>) {
        let screen = screen(lines);
        let shown = |said: &str| {
            let Point { line, column } = square(said);
            Point::new(Line(line.0 - gone), Column(column.0))
        };
        let mut asked = 0;
        let mut differ = Vec::new();
        for ask in asks.split_whitespace() {
            let (from, to) = ask.split_once('=').expect("an ask and its answer");
            let from: Vec<&str> = from.split(';').collect();
            let to: Vec<&str> = to.split(';').collect();
            let ends = (shown(from[0]), shown(from[1]));
            let (began, object) = from[2].split_at(1);
            let times = from[3].parse().expect("a count");
            let took = super::taken(&screen, ends, kind(began), object == "ap", times);
            let took = took.unwrap_or((ends, kind(began)));
            if took != ((shown(to[0]), shown(to[1])), kind(to[2])) {
                differ.push(format!("{ask} took {took:?}"));
            }
            asked += 1;
        }
        (asked, differ)
    }

    #[test]
    fn each_paragraph_object_takes_what_neovim_s_takes_from_every_two_lines_of_a_screen() {
        let asks = ASKED.split_once("\n\n").expect("two screens' asks");
        for (lines, gone, asks, read) in [(TWELVE, 6, asks.0, 1776), (ONE, 0, asks.1, 432)] {
            let (asked, differ) = differing(lines, gone, asks);
            assert_eq!(asked, read, "the asks read");
            assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
        }
    }

    #[test]
    fn a_line_the_screen_wrapped_is_one_line_of_a_paragraph() {
        // Twenty squares to a row: the first line goes on along the
        // second row, and the third row holds nothing.
        let wrapped = screen("abcdefghijklmnopqrst uv\r\n\r\nwx");
        let at = |said: &str| (square(said), square(said));
        let took = |said: &str, around| super::taken(&wrapped, at(said), Span::Letters, around, 1);
        // From its second row the paragraph is its one line: it
        // begins where it did, being on that line, and the cursor
        // goes to the line's first square.
        let inside = ((square("2,1"), square("1,0")), Span::Lines);
        assert_eq!(took("2,1", false), Some(inside));
        // And around it, the line and the empty one after.
        let around = ((square("2,1"), square("3,0")), Span::Lines);
        assert_eq!(took("2,1", true), Some(around));
        // A line whose last row holds only a blank holds something.
        let wrapped = screen("abcdefghijklmnopqrst \r\n\r\nwx");
        let took = super::taken(&wrapped, at("2,0"), Span::Letters, false, 1);
        assert_eq!(took, Some(((square("2,0"), square("1,0")), Span::Lines)));
    }
}
