//! Vim's objects on a cell's screen: what `iw`, `aw`, `iW` and `aW`
//! take while it selects (Joel, 2026-12-06: "our UIs' keys must
//! feel exactly like Neovim"), here; what `i(` and its kin take, in
//! `blocks`; what `i"` and its kin take, in `quotes`; what `ip`
//! and `ap` take, in `paragraphs`; and what `y` takes of each from
//! Normal, in `operated`.
//!
//! Over a selection of one square an object takes the word under the
//! cursor, or the blanks there, and `aw` the blanks after the word
//! too, or those before it where none come after. Over a longer one
//! it takes one more word or run of blanks, on from the cursor or
//! back from it, whichever end the cursor is. A count is that many,
//! blanks and words each counting as `iw` takes them. Every case is
//! his editor's own, its steps followed one for one, so its corners
//! are its corners: a line's end is a blank between two lines, and a
//! line that holds nothing is a word. A line is what the screen
//! wrapped across its rows, as it is for Vim's words (`words`), and
//! ends at the last square that holds anything. An end of the
//! selection on a line's break, the square past its last letter
//! where `$` leaves the cursor while it selects, is past that
//! letter as Vim's is on a line's end, and stays on the break where
//! an object leaves it be.

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::Term;

use crate::modes::{Object, Of, Span};
use crate::words::{Kind, Word, rows, spilt};

mod blocks;
mod moved;
mod operated;
mod paragraphs;
mod quotes;

pub use operated::{Took, operated};

/// How a step along the screen went: within its line, onto the place
/// past a line's last letter, across to another line, or nowhere at
/// the screen's edge.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Went {
    Within,
    Past,
    Across,
    Nowhere,
}

impl Went {
    /// Whether the step left the letters of the line it began on.
    fn left(self) -> bool {
        matches!(self, Self::Past | Self::Across)
    }
}

/// How the last of the words an object took ended: at the screen's
/// edge, where Vim says it can't; on the cursor's square, which is
/// taken; or before it, on a line's first square that isn't. Only
/// an operator tells the last two apart.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ended {
    Stopped,
    On,
    Before,
}

/// A place on a line of the screen as Vim counts one: on one of its
/// letters, or past its last, where a line that holds nothing has its
/// only place.
struct Place<'a, T> {
    screen: &'a Term<T>,
    word: Word,
    /// The line's first row and its last.
    rows: (Line, Line),
    /// The squares of the line that hold its letters, in their order.
    held: Vec<Point>,
    /// Which of them it's on, or how many there are when past them.
    at: usize,
}

// Not derived, which would ask that a screen's listener be cloned.
impl<T> Clone for Place<'_, T> {
    fn clone(&self) -> Self {
        Self {
            screen: self.screen,
            word: self.word,
            rows: self.rows,
            held: self.held.clone(),
            at: self.at,
        }
    }
}

impl<'a, T> Place<'a, T> {
    /// The place a square of the screen is: on its letter, past the
    /// line's last where the square is its break, or on the line's
    /// last where the square is further past it.
    fn on(screen: &'a Term<T>, point: Point, word: Word) -> Self {
        let mut place = Self {
            screen,
            word,
            rows: (point.line, point.line),
            held: Vec::new(),
            at: 0,
        };
        place.reads(point.line);
        let at = place.held.iter().position(|square| *square >= point);
        let broke = place.breaks() == Some(point);
        let past = place.held.len() - usize::from(!broke && !place.held.is_empty());
        place.at = at.unwrap_or(past);
        place
    }

    /// The square of its line's break, one past its last letter,
    /// where an end of a selection may stand as Vim's Visual cursor
    /// does after `$`: none on a line that holds nothing, or whose
    /// letters reach the window's edge.
    fn breaks(&self) -> Option<Point> {
        let last = self.held.last()?;
        let fits = last.column < self.screen.last_column();
        fits.then(|| Point::new(last.line, last.column + 1))
    }

    /// The square an end of a selection rests on: its line's break
    /// where it's past the line's letters, and else the one it's on.
    fn rests(&self) -> Point {
        let past = self.at >= self.held.len();
        let broke = self.breaks().filter(|_| past);
        broke.unwrap_or_else(|| self.square())
    }

    /// Reads the line a row is one of.
    fn reads(&mut self, row: Line) {
        let screen = self.screen;
        let (first, last) = rows(screen, row);
        let columns = screen.columns();
        let squares = (first.0..=last.0)
            .flat_map(|line| (0..columns).map(move |column| Point::new(Line(line), Column(column))))
            .filter(|square| !spilt(screen, *square));
        self.held = squares.collect();
        let blank = |square: &Point| Word::Big.kind(screen.grid()[*square].c) == Kind::Blank;
        let ends = self.held.iter().rposition(|square| !blank(square));
        self.held.truncate(ends.map_or(0, |last| last + 1));
        self.rows = (first, last);
    }

    /// The square it's on: for a line that holds nothing, its first.
    fn square(&self) -> Point {
        let last = self.held.len().saturating_sub(1);
        let on = self.held.get(self.at.min(last));
        on.copied().unwrap_or(Point::new(self.rows.0, Column(0)))
    }

    /// Where it is as Vim orders places: by line, then along it.
    fn stands(&self) -> (Line, usize) {
        (self.rows.0, self.at)
    }

    /// What Vim takes its square for; past a line's last letter it's
    /// a blank.
    fn kind(&self) -> Kind {
        let on = self.held.get(self.at);
        on.map_or(Kind::Blank, |square| {
            self.word.kind(self.screen.grid()[*square].c)
        })
    }

    /// Whether its line holds nothing and it's at its start.
    fn on_an_empty_line(&self) -> bool {
        self.at == 0 && self.held.is_empty()
    }

    /// Whether its line is the screen's last.
    fn on_the_last_line(&self) -> bool {
        self.rows.1 >= self.screen.bottommost_line()
    }

    /// A step on, as Vim's cursor takes one over a line's end.
    fn steps_on(&mut self) -> Went {
        if self.at < self.held.len() {
            self.at += 1;
            if self.at < self.held.len() {
                return Went::Within;
            }
            return Went::Past;
        }
        if self.on_the_last_line() {
            return Went::Nowhere;
        }
        self.reads(self.rows.1 + 1);
        self.at = 0;
        Went::Across
    }

    /// A step back, onto the place past the last letter of the line
    /// before where it's at a line's start.
    fn steps_back(&mut self) -> Went {
        if self.at > 0 {
            self.at -= 1;
            return Went::Within;
        }
        if self.rows.0 <= self.screen.topmost_line() {
            return Went::Nowhere;
        }
        self.reads(self.rows.0 - 1);
        self.at = self.held.len();
        Went::Across
    }

    /// A step on that rests on no place past a line's letters, but on
    /// a line that holds nothing.
    fn steps_on_a_letter(&mut self) -> Went {
        let went = self.steps_on();
        if went.left() && self.at > 0 {
            return self.steps_on();
        }
        went
    }

    /// A step back that rests on no place past a line's letters, but
    /// on a line that holds nothing.
    fn steps_back_a_letter(&mut self) -> Went {
        let went = self.steps_back();
        if went == Went::Across && self.at > 0 {
            return self.steps_back();
        }
        went
    }

    /// A step left along the line, where it isn't at its start.
    fn steps_left(&mut self) -> bool {
        let can = self.at > 0;
        self.at -= usize::from(can);
        can
    }

    /// Back to the first of the run of one kind it's in, on its line.
    fn goes_to_the_run_s_start(&mut self) {
        let of = self.kind();
        while self.at > 0 {
            self.at -= 1;
            if self.kind() != of {
                self.at += 1;
                break;
            }
        }
    }

    /// Over every square of a kind, on or back; whether the screen's
    /// edge ended it.
    fn passes(&mut self, of: Kind, back: bool) -> bool {
        while self.kind() == of {
            let went = if back {
                self.steps_back()
            } else {
                self.steps_on()
            };
            if went == Went::Nowhere {
                return true;
            }
        }
        false
    }

    /// Vim's `w` as an operator asks it: to the next word's start,
    /// or where it `stops`, as an object's does and the last an
    /// operator counts, no further than its line's end. Whether it
    /// could go at all.
    fn goes_to_the_next_start(&mut self, stops: bool) -> bool {
        let of = self.kind();
        let last = self.on_the_last_line();
        let went = self.steps_on();
        if went == Went::Nowhere || (went.left() && last) {
            return false;
        }
        if went.left() && stops {
            return true;
        }
        if of != Kind::Blank {
            while self.kind() == of {
                if self.steps_on() != Went::Within && stops {
                    return true;
                }
            }
        }
        while self.kind() == Kind::Blank && !self.on_an_empty_line() {
            let went = self.steps_on();
            if went == Went::Nowhere || (went.left() && last) {
                break;
            }
        }
        true
    }

    /// Vim's `e`: to the end of the word it's in, or of the next.
    /// An `object` asks it of the next only where it's on a blank,
    /// a line that holds nothing being a word to it. Whether the
    /// screen held one to go to.
    fn goes_to_the_end(&mut self, object: bool) -> bool {
        let of = self.kind();
        if self.steps_on() == Went::Nowhere {
            return false;
        }
        if self.kind() == of && of != Kind::Blank {
            if self.passes(of, false) {
                return false;
            }
        } else if !object || of == Kind::Blank {
            while self.kind() == Kind::Blank {
                if object && self.on_an_empty_line() {
                    return true;
                }
                if self.steps_on() == Went::Nowhere {
                    return false;
                }
            }
            if self.passes(self.kind(), false) {
                return false;
            }
        }
        self.steps_back();
        true
    }

    /// Vim's `b`: to the start of the word it's in, or of the one
    /// before, which an `object` asks only where it's on a blank.
    /// Whether the screen held anything before it.
    fn goes_to_the_start(&mut self, object: bool) -> bool {
        let of = self.kind();
        if self.steps_back() == Went::Nowhere {
            return false;
        }
        if !object || of == self.kind() || of == Kind::Blank {
            while self.kind() == Kind::Blank {
                if self.on_an_empty_line() || self.steps_back() == Went::Nowhere {
                    return true;
                }
            }
            if self.passes(self.kind(), true) {
                return true;
            }
        }
        self.steps_on();
        true
    }

    /// Vim's `ge`: back to the end of the word before the one it's
    /// in, a line that holds nothing being one, or to the screen's
    /// first square where none is before. Whether the screen held
    /// anything before it.
    fn goes_back_to_an_end(&mut self) -> bool {
        let of = self.kind();
        if self.steps_back() == Went::Nowhere {
            return false;
        }
        if of != Kind::Blank && self.passes(of, true) {
            return true;
        }
        while self.kind() == Kind::Blank && !self.on_an_empty_line() {
            if self.steps_back() == Went::Nowhere {
                break;
            }
        }
        true
    }

    /// Vim's `ge` as an object asks it: back to the end of the word
    /// before, or no further than the end of the line before.
    /// Whether the screen held anything before it.
    fn goes_to_the_end_before(&mut self) -> bool {
        let of = self.kind();
        let went = self.steps_back();
        if went == Went::Nowhere {
            return false;
        }
        if of != Kind::Blank {
            while self.kind() == of {
                if self.steps_back() != Went::Within {
                    return true;
                }
            }
        }
        while self.kind() == Kind::Blank && !self.on_an_empty_line() {
            if self.steps_back() != Went::Within {
                break;
            }
        }
        true
    }

    /// Takes the object under it, where nothing longer than a square
    /// is selected yet: the end of the word or blanks it's in, and
    /// whether the blanks before are owed for want of any after.
    /// None where the screen's edge stopped it.
    fn takes_its_own(&mut self, around: bool) -> Option<bool> {
        if (self.kind() == Kind::Blank) == around {
            return self.goes_to_the_end(true).then_some(false);
        }
        self.goes_to_the_next_start(true);
        if self.at == 0 {
            self.steps_back_a_letter();
        } else {
            self.steps_left();
        }
        Some(around)
    }

    /// Takes one object more, back from it where the selection began
    /// after it and on from it otherwise: how that ended.
    fn takes_one_more(&mut self, around: bool, back: bool, last: bool) -> Ended {
        let took = |could: bool| if could { Ended::On } else { Ended::Stopped };
        if back {
            if self.steps_back_a_letter() == Went::Nowhere {
                return Ended::Stopped;
            }
            if around != (self.kind() != Kind::Blank) {
                return took(self.goes_to_the_start(true));
            }
            if !self.goes_to_the_end_before() {
                return Ended::Stopped;
            }
            self.steps_on_a_letter();
            return Ended::On;
        }
        if self.steps_on_a_letter() == Went::Nowhere {
            return Ended::Stopped;
        }
        if around != (self.kind() == Kind::Blank) {
            if !self.goes_to_the_next_start(true) && !last {
                return Ended::Stopped;
            }
            // From a line that holds nothing it's the next line's
            // first square, which an operator leaves out.
            if self.steps_left() {
                return Ended::On;
            }
            return Ended::Before;
        }
        took(self.goes_to_the_end(true))
    }
}

/// The two ends of a selection once an object is taken `times` over,
/// from where it began and where the cursor stood: where it now
/// begins and where the cursor goes, and the kind it then is, which
/// is by letters but for a paragraph: `span` is the kind it was.
/// None where his editor would take nothing and leave the selection
/// as it stood, as it does with no bracket round the cursor or after
/// it.
pub fn taken<T>(
    screen: &Term<T>,
    ends: (Point, Point),
    span: Span,
    object: Object,
    times: u32,
) -> Option<((Point, Point), Span)> {
    let around = object.around;
    let ends = match object.of {
        Of::Word(of) => Some(word(screen, ends, (around, of), times)),
        Of::Block(opens, closes) => blocks::taken(screen, ends, (around, opens, closes), times),
        Of::Quote(quote) => quotes::taken(screen, ends, (around, quote), times),
        Of::Paragraph => return paragraphs::taken(screen, ends, span, around, times),
    };
    ends.map(|ends| (ends, Span::Letters))
}

/// The two ends of a selection once a word object is taken `times`
/// over, from where it began and where the cursor stood: where it now
/// begins and where the cursor goes. `around` is `aw` for `iw`.
fn word<T>(screen: &Term<T>, ends: (Point, Point), of: (bool, Word), times: u32) -> (Point, Point) {
    let (begins, cursor, _) = words(screen, ends, of, times);
    (begins, cursor.rests())
}

/// What a word object takes `times` over, from where a selection
/// began and where the cursor stood: the square it then begins on,
/// the place the cursor goes to, and how the last of them ended.
fn words<T>(
    screen: &Term<T>,
    (began, stood): (Point, Point),
    (around, word): (bool, Word),
    times: u32,
) -> (Point, Place<'_, T>, Ended) {
    let mut cursor = Place::on(screen, stood, word);
    let mut begins = Place::on(screen, began, word);
    let mut left = times.max(1);
    let mut owed = None;
    let mut ended = Ended::On;
    if began == stood {
        cursor.goes_to_the_run_s_start();
        let start = cursor.clone();
        let Some(blanks) = cursor.takes_its_own(around) else {
            return (began, cursor, Ended::Stopped);
        };
        owed = blanks.then(|| start.clone());
        begins = start;
        left -= 1;
    }
    while left > 0 {
        let back = cursor.stands() < begins.stands();
        ended = cursor.takes_one_more(around, back, left == 1);
        if ended == Ended::Stopped {
            return (begins.rests(), cursor, ended);
        }
        left -= 1;
    }
    // With no blanks after the word to take, those before it are
    // taken, but for a line's indent. Vim takes them too where the
    // last word had blanks after it that ran to its line's end; a
    // line here ends at its last letter, so none does.
    let wants = cursor.kind() != Kind::Blank;
    if let Some(mut before) = owed.filter(|_| wants)
        && before.steps_left()
    {
        before.goes_to_the_run_s_start();
        if before.kind() == Kind::Blank && before.at > 0 {
            begins = before;
        }
    }
    (begins.rests(), cursor, ended)
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;

    use super::*;
    use crate::written::screen;

    /// Six lines on a screen twenty squares wide, the sixth holding
    /// nothing: the lines Neovim 0.12.6 was asked the four objects
    /// on, each from every square alone and from longer selections
    /// begun before the cursor and after it, once, twice and thrice.
    const LINES: &str = "on two  ab.cd  five\r\n\r\n  ab cd\r\nx\r\nend. of";

    /// What it answered, an ask to a word: where the selection
    /// began and the cursor stood, each a line counted from one and
    /// a square from nought, the object, the count, and after the
    /// equals sign where the selection then began and the cursor
    /// stood.
    const ASKED: &str = include_str!("objects.neovim.txt");

    /// Six lines more, the sixth the screen's last row and holding
    /// words, where an object runs into the end of all there is: the
    /// last two were asked from every square alone and from longer
    /// selections, once, twice and thrice. And six whose last ends
    /// in a word of one letter, asked the same.
    const LAST: [&str; 2] = [
        "x\r\n\r\n  ab cd\r\n\r\nend. of\r\non two  it.is",
        "\r\n\r\n\r\n\r\n\r\nab .c",
    ];

    /// What it answered of those, an empty line between the two.
    const ASKED_LAST: &str = include_str!("objects.neovim.end.txt");

    /// The square a line and a square say, as Neovim counts lines.
    pub(super) fn square(said: &str) -> Point {
        let (line, column) = said.split_once(',').expect("a line and a square");
        let line: i32 = line.parse().expect("a line's number");
        Point::new(Line(line - 1), Column(column.parse().expect("a square")))
    }

    /// The object its two keys name.
    fn named(object: &str) -> Object {
        let of = object.chars().nth(1).and_then(Of::named);
        Object {
            around: object.starts_with('a'),
            of: of.expect("an object's key"),
        }
    }

    /// An object's two ends by its name: those the selection had
    /// where there's nothing for it to take.
    fn taken(
        screen: &Term<VoidListener>,
        ends: (&str, &str),
        object: &str,
        times: u32,
    ) -> (Point, Point) {
        let object = named(object);
        let ends = (square(ends.0), square(ends.1));
        let took = super::taken(screen, ends, Span::Lines, object, times);
        took.map_or(ends, |(ends, span)| {
            assert_eq!(span, Span::Letters, "{object:?} is by letters once taken");
            ends
        })
    }

    /// How many asks were read, and each whose answer isn't, square
    /// for square, what the object takes on a screen that holds
    /// `lines`: a selection Neovim left as it stood is one the
    /// object takes nothing into, and an answer by whole lines ends
    /// in `!V`. Where the asks are `lettered`, each was begun by a
    /// cursor Neovim keeps on a letter, so one said to begin past a
    /// line's last began on that letter.
    fn answered(lines: &str, asks: &str, lettered: bool) -> (usize, Vec<String>) {
        let ends: Vec<usize> = lines.split("\r\n").map(str::len).collect();
        let on_a_letter = |mut square: Point| {
            let line = usize::try_from(square.line.0).expect("a line of the screen");
            let letters = ends.get(line).copied().unwrap_or(0);
            square.column = square.column.min(Column(letters.saturating_sub(1)));
            square
        };
        let screen = screen(lines);
        let mut asked = 0;
        let mut differ = Vec::new();
        for ask in asks.split_whitespace() {
            let (from, to) = ask.split_once('=').expect("an ask and its answer");
            let from: Vec<&str> = from.split(';').collect();
            let by_lines = to.strip_suffix("!V");
            let span = by_lines.map_or(Span::Letters, |_| Span::Lines);
            let (began, stood) = by_lines.unwrap_or(to).split_once(';').expect("two ends");
            let mut ends = (square(from[0]), square(from[1]));
            if lettered {
                let alone = ends.0 == ends.1;
                ends.0 = on_a_letter(ends.0);
                ends.1 = if alone { ends.0 } else { ends.1 };
            }
            let times = from[3].parse().expect("a count");
            let took = super::taken(&screen, ends, Span::Letters, named(from[2]), times);
            let took = took.unwrap_or((ends, Span::Letters));
            if took != ((square(began), square(stood)), span) {
                differ.push(format!("{ask} took {took:?}"));
            }
            asked += 1;
        }
        (asked, differ)
    }

    /// The same of asks each begun on a letter.
    pub(super) fn differing(lines: &str, asks: &str) -> (usize, Vec<String>) {
        answered(lines, asks, true)
    }

    #[test]
    fn each_object_takes_what_neovim_s_takes_from_every_selection_it_was_asked_on() {
        let (asked, differ) = differing(LINES, ASKED);
        assert_eq!(asked, 536, "the asks read");
        assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
    }

    #[test]
    fn an_object_that_runs_into_the_screen_s_last_square_takes_what_neovim_s_does() {
        let asks = ASKED_LAST.split_once("\n\n").expect("two screens' asks");
        for (lines, asks, read) in [(LAST[0], asks.0, 384), (LAST[1], asks.1, 120)] {
            let (asked, differ) = differing(lines, asks);
            assert_eq!(asked, read, "the asks read");
            assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
        }
    }

    /// The third of three screens asked with an end of the selection
    /// on a line's break, the square past its last letter where `$`
    /// leaves Visual's cursor: brackets and quotes, where the first
    /// two are `LINES` and the first of `LAST`.
    const PAIRED: &str = "a (b c)\r\n(d\r\ne) \"f g\"\r\n\r\nh \"i\" j\r\n(k)";

    /// What Neovim 0.12.6 answered there, once, twice and thrice, an
    /// empty line between two screens' asks: of words and paragraphs
    /// on the first two and of round brackets and double quotes on
    /// the third, with the cursor on each line's break and the
    /// selection begun on every letter of that line and on the
    /// first of the lines beside it, with it begun on the break and
    /// the cursor on every letter, and with both on the break. An
    /// answer by whole lines ends in `!V`.
    const ASKED_BROKEN: &str = include_str!("objects.breaks.neovim.txt");

    #[test]
    fn an_object_asked_from_a_line_s_break_takes_what_neovim_s_does() {
        let asks: Vec<&str> = ASKED_BROKEN.split("\n\n").collect();
        let screens = [(LINES, 1368), (LAST[0], 1116), (PAIRED, 780)];
        assert_eq!(asks.len(), screens.len(), "a screen's asks each");
        for ((lines, read), asks) in screens.into_iter().zip(asks) {
            let (asked, differ) = answered(lines, asks, false);
            assert_eq!(asked, read, "the asks read");
            assert_eq!(differ, [""; 0], "{} of them differ", differ.len());
        }
    }

    #[test]
    fn a_line_the_screen_wrapped_is_one_line_to_an_object() {
        // Twenty squares to a row: the s ends the first, and its
        // word goes on along the second.
        let screen = screen("abcdefghijklmnopqr stuvw xy");
        let took = |from: &str, object: &str| taken(&screen, (from, from), object, 1);
        assert_eq!(took("2,0", "iw"), (square("1,19"), square("2,3")));
        assert_eq!(took("1,19", "aw"), (square("1,19"), square("2,4")));
        assert_eq!(took("1,18", "iw"), (square("1,18"), square("1,18")));
        assert_eq!(took("2,6", "aw"), (square("2,4"), square("2,6")));
        // Twice over, it's the word and the blank after it.
        let twice = taken(&screen, ("1,3", "1,3"), "iw", 2);
        assert_eq!(twice, (square("1,0"), square("1,18")));
    }

    #[test]
    fn a_line_s_break_is_past_its_last_row_and_only_where_a_row_has_one() {
        // Twenty squares to a row: the line's break is the eighth
        // square of its second row, and Neovim 0.12.6 keeps a
        // selection begun there on it as the cursor goes back.
        let wrapped = screen("abcdefghijklmnopqr stuvw xy");
        let took = |ends, object: &str| taken(&wrapped, ends, object, 1);
        assert_eq!(took(("2,7", "2,5"), "iw"), (square("2,7"), square("2,4")));
        assert_eq!(took(("2,7", "2,4"), "iw"), (square("2,7"), square("1,19")));
        // A row whose letters reach the window's edge has no square
        // for one: where Neovim's cursor is left past the last
        // letter, an object having run into the end of all there
        // is, this one rests on the letter.
        let full = screen("\r\n\r\n\r\n\r\n\r\nabcdefghijklmnopq rs");
        let twice = taken(&full, ("6,18", "6,18"), "iw", 2);
        assert_eq!(twice, (square("6,18"), square("6,19")));
        // Coloured blanks after a line's letters are none of it: the
        // break is the square past the last letter, where `$` is
        // left, and a word asked from it is the next line's first.
        let padded = screen("ab\x1b[42m   \x1b[m\r\ncd ef");
        let word = taken(&padded, ("1,0", "1,2"), "iw", 1);
        assert_eq!(word, (square("1,0"), square("2,1")));
    }

    #[test]
    fn a_cursor_past_a_line_s_last_letter_is_on_that_letter_to_an_object() {
        let screen = screen(LINES);
        let took = |from: &str, object: &str| taken(&screen, (from, from), object, 1);
        assert_eq!(took("3,12", "iw"), (square("3,5"), square("3,6")));
        assert_eq!(took("4,9", "aw"), (square("4,0"), square("4,0")));
        // A wide letter is one letter of its word.
        let wide = crate::written::screen("a \u{4e16}\u{754c}b c");
        let took = taken(&wide, ("1,4", "1,4"), "iw", 1);
        assert_eq!(took, (square("1,2"), square("1,6")));
    }
}
