//! Vim's search on a cell's screen: what `/` and `?` find, where `n`
//! and `N` go from a cursor, which match that is of how many, and the
//! matches on the rows shown, which the screen lights.
//!
//! The pattern is a regular expression in the dialect the screen's own
//! search speaks, Rust's, not Vim's: a word, a path or a figure reads
//! the same in both, and `\v` and Vim's other escapes don't, but for
//! a pattern between `\<` and `\>`, sought whole as `*` writes a word,
//! and one after `\V`, sought letter for letter as it writes what was
//! selected.
//! It is matched without regard to case until it holds a capital, as
//! his editor's `ignorecase` and `smartcase` have it, and a search
//! that passes an end of what the screen holds goes round to the
//! other, as `wrapscan` does. `*` and `#` seek the word under the
//! cursor, which `word` holds.

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Boundary, Column, Direction, Line, Point, Side};
use alacritty_terminal::term::Term;
use alacritty_terminal::term::search::{Match, RegexIter, RegexSearch};

use crate::folds::Hidden;
use crate::view::{self, Bare};

mod word;

/// The most matches the place among them is counted to, as his status
/// line's `searchcount` has it: past it the count says so and stops.
pub const MOST: usize = 999;

/// A pattern sought, and the way it was sought in.
pub struct Sought {
    /// The pattern as he typed it.
    pub said: String,
    /// Whether it was sought backwards, by `?`.
    pub back: bool,
    finds: RegexSearch,
    /// Whether only a whole word is a match, as of a word `*` sought.
    whole: bool,
    /// The word `*` or `#` sought, where one of them sought it.
    word: Option<String>,
    /// What was selected when one of them sought that.
    picked: Option<String>,
}

impl Sought {
    /// The pattern `said`, sought backwards or forwards; none where
    /// it's no pattern the search can read.
    pub fn new(said: &str, back: bool) -> Option<Self> {
        // The screen's search reads no mark for a word's end itself.
        let word = word::between(said);
        let finds = match said.strip_prefix(word::VERBATIM) {
            Some(text) => RegexSearch::new(&word::verbatim(text)?),
            None => RegexSearch::new(word.unwrap_or(said)),
        };
        let finds = finds.ok()?;
        Some(Self {
            said: said.to_owned(),
            back,
            finds,
            whole: word.is_some(),
            word: None,
            picked: None,
        })
    }
}

/// Where a match is among every match the screen holds, counted from
/// the top and from one, and how many there are; each no further than
/// `MOST`, past which it's one more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub nth: usize,
    pub of: usize,
}

/// The first square the screen holds, history and all, and the last.
fn ends<T>(screen: &Term<T>) -> (Point, Point) {
    (
        Point::new(screen.topmost_line(), Column(0)),
        Point::new(screen.bottommost_line(), screen.last_column()),
    )
}

/// The first match a square on from one, the way a search goes and
/// round an end as it goes. Where the pattern is a word sought whole,
/// a match that is a part of a longer word is passed, and back at the
/// first one passed the screen holds no whole one.
fn step<T>(screen: &Term<T>, sought: &mut Sought, from: Point, way: Direction) -> Option<Match> {
    let mut point = from;
    let mut first = None;
    loop {
        // The search takes in a match at the square it starts from,
        // so it starts a square on, round an end as the search goes.
        let origin = match way {
            Direction::Right => point.add(screen, Boundary::None, 1),
            Direction::Left => point.sub(screen, Boundary::None, 1),
        };
        let matched = screen.search_next(&mut sought.finds, origin, way, Side::Left, None)?;
        if !sought.whole || word::whole(screen, &matched) {
            return Some(matched);
        }
        point = *matched.start();
        if first == Some(point) {
            return None;
        }
        first = first.or(Some(point));
    }
}

/// The match `times` on from a cursor, the way the pattern was sought
/// or, `turned`, the other way, as Vim's `n` and `N` go: the match the
/// cursor stands in isn't one of them, and past an end of the screen
/// it goes round to the other, which is said with the match. None
/// where nothing matches.
pub fn next<T>(
    screen: &Term<T>,
    sought: &mut Sought,
    from: Point,
    turned: bool,
    times: u32,
) -> Option<(Match, bool)> {
    let way = if sought.back == turned {
        Direction::Right
    } else {
        Direction::Left
    };
    let mut found = None;
    let mut point = from;
    let mut round = false;
    let mut first = None;
    let (mut left, mut lap) = (times.max(1), 0);
    while left > 0 {
        let matched = step(screen, sought, point, way)?;
        let at = *matched.start();
        // A step that lands no further on went round an end.
        round |= match way {
            Direction::Right => at <= point,
            Direction::Left => at >= point,
        };
        point = at;
        found = Some(matched);
        left -= 1;
        // Back on the first match it reached, every lap after lands
        // as this one did, so only what's left of the last is walked:
        // a count far past the matches costs two laps and no more.
        if first == Some(at) {
            left %= lap;
        }
        first = first.or(Some(at));
        lap += 1;
    }
    found.map(|matched| (matched, round))
}

/// Where a match is among all the screen holds.
pub fn placed<T>(screen: &Term<T>, sought: &mut Sought, at: &Match) -> Place {
    let (top, bottom) = ends(screen);
    let mut place = Place { nth: 0, of: 0 };
    let whole = sought.whole;
    let all = RegexIter::new(top, bottom, Direction::Right, screen, &mut sought.finds);
    for matched in all.filter(|matched| !whole || word::whole(screen, matched)) {
        place.of += 1;
        if matched.start() <= at.start() {
            place.nth = place.of;
        }
        if place.of > MOST {
            break;
        }
    }
    place
}

/// The matches on the rows the screen shows, each whole where a row
/// shown holds only a part of it, in the order they're read, and
/// those on `more` lines over and under them: a window that draws a
/// closed fold as one row shows as many lines from past the view.
pub fn shown<T>(screen: &Term<T>, sought: &mut Sought, more: i32) -> Vec<Match> {
    let offset = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
    let rows = i32::try_from(screen.screen_lines()).unwrap_or(i32::MAX);
    let over = (-offset).saturating_sub(more).max(screen.topmost_line().0);
    let first = Point::new(Line(over), Column(0));
    let under = (rows - 1 - offset).saturating_add(more);
    let under = Line(under.min(screen.bottommost_line().0));
    let last = Point::new(under, screen.last_column());
    // A line the screen wrapped is searched whole, so a match that
    // starts on a row above the first shown is lit where it shows.
    let first = screen.line_search_left(first);
    let last = screen.line_search_right(last);
    let whole = sought.whole;
    RegexIter::new(first, last, Direction::Right, screen, &mut sought.finds)
        .filter(|matched| !whole || word::whole(screen, matched))
        .collect()
}

/// How a search came out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The cursor is on a match; it went round an end of the screen to
    /// reach it where an end is named.
    At(Option<End>),
    /// Nothing the screen holds matches the pattern.
    Nowhere(String),
    /// What was typed is no pattern the search can read.
    Unread(String),
    /// No pattern has been sought yet.
    Unsought,
    /// No word is under the cursor or after it on its line for `*`
    /// or `#` to seek, or nothing is selected for them.
    Wordless,
    /// What's selected for `*` or `#` to seek is on more than one
    /// line, and the screen's search stops at a line's end.
    Lines,
}

/// An end of what the screen holds, which a search went round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Top,
    Bottom,
}

/// A search being typed: where it began, as how far that is from
/// where the last key typed left the cursor and the view, and what's
/// typed so far where it's a pattern.
///
/// A cell goes on writing as he types, and a row and a view counted
/// from its newest are on other lines by the next key, where his
/// editor's search over a terminal begins on a line and goes back to
/// that line. The screen takes a cursor with its line, and the cell
/// keeps what's shown on its lines between keys, so the search's
/// line is found from those; where they couldn't be kept, it begins
/// as near them as it was.
struct Typing {
    /// How many lines under the cursor it began: over it, fewer than
    /// none.
    lines: i32,
    column: Column,
    /// How many lines further back than what's shown its view was.
    back: i32,
    sought: Option<Sought>,
}

/// A count of lines as what a cursor's line is counted in.
fn count(lines: usize) -> i32 {
    i32::try_from(lines).unwrap_or(i32::MAX)
}

impl Typing {
    /// Puts the cursor and the view back where the search began,
    /// which each key typed starts from anew, and says that line and
    /// how far back that view is, whether or not the screen has them.
    fn began<T: EventListener>(&self, screen: &mut Term<T>) -> (i32, i32) {
        let line = screen.vi_mode_cursor.point.line.0 + self.lines;
        let view = count(screen.grid().display_offset()) + self.back;
        // A window that changed size since holds other squares, as
        // does a cell that cleared its lines, and a cursor on none of
        // them breaks whatever reads the one under it: the column and
        // the line are kept to those the screen has. The grid is
        // moved and not the screen asked to, which would take the
        // cursor to a line of its own view: a window with a fold
        // closed shows it on rows drawn up from under that.
        let kept = Line(line).clamp(screen.topmost_line(), screen.bottommost_line());
        screen.vi_mode_cursor.point = Point::new(kept, self.column.min(screen.last_column()));
        screen.grid_mut().scroll_display(Scroll::Delta(self.back));
        (line, view)
    }

    /// Counts where the search `began` from where a key has left the
    /// cursor and the view.
    fn counts<T>(&mut self, screen: &Term<T>, (line, view): (i32, i32)) {
        self.lines = line - screen.vi_mode_cursor.point.line.0;
        self.back = view - count(screen.grid().display_offset());
    }
}

/// A screen's search as it stands: the pattern kept for `n` and `N`,
/// the one being typed, and whether the kept one's matches are lit.
#[derive(Default)]
pub struct Seeking {
    kept: Option<Sought>,
    typing: Option<Typing>,
    lit: bool,
    /// Where the match the cursor was last taken to is among all, and
    /// the square it starts at: said while the cursor stays there.
    place: Option<(Point, Place)>,
}

impl Seeking {
    /// Seeks what's typed so far from where the search began, as his
    /// editor's `incsearch` shows each match as it's typed: the cursor
    /// goes to the first match and its matches are lit, or stays where
    /// it began while nothing matches. A cell that cleared the lines
    /// he was on and still owes them, `owed`, has the cursor and the
    /// view put back where the key before this left them once they're
    /// drawn, so it's from there the search stays counted.
    pub fn tries<T: EventListener>(
        &mut self,
        screen: &mut Term<T>,
        said: &str,
        back: bool,
        owed: bool,
    ) {
        let typing = self.typing.get_or_insert_with(|| Typing {
            lines: 0,
            column: screen.vi_mode_cursor.point.column,
            back: 0,
            sought: None,
        });
        let began = typing.began(screen);
        typing.sought = Some(said)
            .filter(|said| !said.is_empty())
            .and_then(|said| Sought::new(said, back));
        let from = screen.vi_mode_cursor.point;
        let found = typing
            .sought
            .as_mut()
            .and_then(|sought| next(screen, sought, from, false, 1));
        if let Some((matched, _)) = found {
            screen.vi_mode_cursor.point = *matched.start();
            view::bring(screen, &Hidden::default(), &Bare::default());
        }
        if !owed {
            typing.counts(screen, began);
        }
    }

    /// Whether a search is being typed.
    pub fn typed(&self) -> bool {
        self.typing.is_some()
    }

    /// How many lines back the view was where the search being typed
    /// began, or is now where none is: where a window looks from
    /// once the search has gone to what it found.
    pub fn from<T>(&self, screen: &Term<T>) -> usize {
        let back = self.typing.as_ref().map_or(0, |typing| typing.back);
        usize::try_from(count(screen.grid().display_offset()) + back).unwrap_or(0)
    }

    /// Forgets how far from here the search being typed began: asked
    /// once the lines that was counted in are no more, the cell having
    /// begun anew or the window wrapped them another way, so that it
    /// begins where he's been left.
    pub fn loses(&mut self) {
        if let Some(typing) = &mut self.typing {
            (typing.lines, typing.back) = (0, 0);
        }
    }

    /// Gives up the search being typed: the cursor and the view go
    /// back where it began, and the pattern kept before it is kept.
    /// Says how far that was from where the key before left them, as
    /// lines under the cursor and lines the view is further back.
    pub fn drops<T: EventListener>(&mut self, screen: &mut Term<T>) -> (i32, i32) {
        let Some(typing) = self.typing.take() else {
            return (0, 0);
        };
        typing.began(screen);
        (typing.lines, typing.back)
    }

    /// Keeps what was typed as the pattern and goes to its first
    /// match from where the search began; typed as nothing, it's the
    /// pattern kept before, sought the way now asked.
    pub fn keeps<T: EventListener>(
        &mut self,
        screen: &mut Term<T>,
        said: &str,
        back: bool,
    ) -> Found {
        self.drops(screen);
        if said.is_empty() {
            let Some(kept) = &mut self.kept else {
                return Found::Unsought;
            };
            kept.back = back;
        } else {
            let Some(sought) = Sought::new(said, back) else {
                return Found::Unread(said.to_owned());
            };
            self.kept = Some(sought);
        }
        self.again(screen, false, 1)
    }

    /// Goes `times` matches on from the cursor the way the pattern
    /// was sought, or `turned` the other way, and lights its matches.
    pub fn again<T: EventListener>(
        &mut self,
        screen: &mut Term<T>,
        turned: bool,
        times: u32,
    ) -> Found {
        let from = screen.vi_mode_cursor.point;
        self.on(screen, from, turned, times)
    }

    /// Goes `times` matches on from a square as `again` goes from
    /// the cursor, which stays where it is while nothing matches.
    fn on<T: EventListener>(
        &mut self,
        screen: &mut Term<T>,
        from: Point,
        turned: bool,
        times: u32,
    ) -> Found {
        let Some(kept) = &mut self.kept else {
            return Found::Unsought;
        };
        self.lit = true;
        self.place = None;
        let Some((matched, round)) = next(screen, kept, from, turned, times) else {
            return Found::Nowhere(kept.said.clone());
        };
        let at = *matched.start();
        screen.vi_mode_cursor.point = at;
        view::bring(screen, &Hidden::default(), &Bare::default());
        self.place = Some((at, placed(screen, kept, &matched)));
        // Whichever step went round, the end it went round is said, as
        // Vim says it of a counted `n`.
        let end = if kept.back == turned {
            End::Bottom
        } else {
            End::Top
        };
        Found::At(round.then_some(end))
    }

    /// The same search for another screen: the pattern kept and
    /// whether it's lit, with nothing typed and no place said.
    #[must_use]
    pub fn carried(&self) -> Self {
        Self {
            kept: self.kept.as_ref().and_then(Sought::anew),
            lit: self.lit,
            ..Self::default()
        }
    }

    /// Puts out the kept pattern's matches until it's sought again, as
    /// `:nohlsearch` does.
    pub fn unlights(&mut self) {
        self.lit = false;
    }

    /// The matches to light on the rows shown and on `more` lines
    /// over and under them: those of what's being typed, or of the
    /// pattern kept while it's lit.
    pub fn lights<T>(&mut self, screen: &Term<T>, more: i32) -> Vec<Match> {
        let lit = self.lit;
        let sought = match &mut self.typing {
            Some(typing) => typing.sought.as_mut(),
            None => self.kept.as_mut().filter(|_| lit),
        };
        sought.map_or_else(Vec::new, |sought| shown(screen, sought, more))
    }

    /// Where the match the cursor stands on is among all, while its
    /// matches are lit and the cursor hasn't left it.
    pub fn place<T>(&self, screen: &Term<T>) -> Option<Place> {
        let (at, place) = self.place?;
        (self.lit && self.typing.is_none() && screen.vi_mode_cursor.point == at).then_some(place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::written::{goes_on, screen};

    fn at(line: i32, column: usize) -> Point {
        Point::new(Line(line), Column(column))
    }

    /// Where each of `times` presses of a key lands, as its row and
    /// column, from a cursor.
    fn lands(
        screen: &Term<alacritty_terminal::event::VoidListener>,
        sought: &mut Sought,
        from: (i32, usize),
        turned: bool,
        times: usize,
    ) -> Vec<(i32, usize)> {
        let mut point = at(from.0, from.1);
        (0..times)
            .map_while(|_| {
                let (matched, _) = next(screen, sought, point, turned, 1)?;
                point = *matched.start();
                Some((point.line.0, point.column.0))
            })
            .collect()
    }

    #[test]
    fn n_goes_to_each_match_after_the_cursor_and_round_to_the_first() {
        let screen = screen("one two\r\ntwo one\r\none");
        let mut sought = Sought::new("one", false).expect("a pattern");
        // The match the cursor stands on isn't the next.
        assert_eq!(
            lands(&screen, &mut sought, (0, 0), false, 4),
            [(1, 4), (2, 0), (0, 0), (1, 4)]
        );
        assert_eq!(
            lands(&screen, &mut sought, (0, 0), true, 3),
            [(2, 0), (1, 4), (0, 0)],
            "N went another way than back"
        );
        // Sought backwards, n goes back and N on.
        let mut back = Sought::new("one", true).expect("a pattern");
        assert_eq!(
            lands(&screen, &mut back, (1, 0), false, 2),
            [(0, 0), (2, 0)]
        );
        assert_eq!(lands(&screen, &mut back, (1, 0), true, 2), [(1, 4), (2, 0)]);
        // A count goes that many matches on.
        let (third, round) = next(&screen, &mut sought, at(0, 0), false, 3).expect("a match");
        assert_eq!(*third.start(), at(0, 0));
        assert!(round, "three on went round the bottom unsaid");
        let mut none = Sought::new("four", false).expect("a pattern");
        assert_eq!(next(&screen, &mut none, at(0, 0), false, 1), None);
    }

    #[test]
    fn a_pattern_is_matched_whatever_its_case_until_it_holds_a_capital() {
        let screen = screen("Gate gate GATE");
        let mut small = Sought::new("gate", false).expect("a pattern");
        assert_eq!(
            lands(&screen, &mut small, (0, 13), false, 3),
            [(0, 0), (0, 5), (0, 10)]
        );
        let mut capital = Sought::new("Gate", false).expect("a pattern");
        assert_eq!(
            lands(&screen, &mut capital, (0, 13), false, 2),
            [(0, 0), (0, 0)]
        );
        assert!(
            Sought::new("a(", false).is_none(),
            "a( was read as a pattern"
        );
    }

    #[test]
    fn a_match_is_placed_among_all_the_screen_holds_history_too() {
        // Six rows show; the first four lines have scrolled off.
        let lines: Vec<String> = (0..10).map(|nth| format!("line {nth}")).collect();
        let screen = screen(&lines.join("\r\n"));
        let mut sought = Sought::new("line", false).expect("a pattern");
        let (first, _) = next(&screen, &mut sought, at(5, 0), false, 1).expect("a match");
        assert_eq!(*first.start(), at(-4, 0), "it didn't go round to the top");
        assert_eq!(
            placed(&screen, &mut sought, &first),
            Place { nth: 1, of: 10 }
        );
        let (last, _) = next(&screen, &mut sought, at(-4, 0), true, 1).expect("a match");
        assert_eq!(
            placed(&screen, &mut sought, &last),
            Place { nth: 10, of: 10 }
        );
    }

    #[test]
    fn a_count_past_the_most_says_one_more_and_stops() {
        let row = "a ".repeat(10);
        let rows: Vec<&str> = std::iter::repeat_n(row.as_str(), 110).collect();
        let screen = screen(&rows.join("\r\n"));
        let mut sought = Sought::new("a", false).expect("a pattern");
        let (_, bottom) = ends(&screen);
        let (last, _) = next(&screen, &mut sought, bottom, true, 1).expect("a match");
        let place = placed(&screen, &mut sought, &last);
        assert_eq!(place.of, MOST + 1);
        assert_eq!(place.nth, MOST + 1);
    }

    #[test]
    fn a_search_shows_each_match_as_it_s_typed_and_goes_back_where_it_began_given_up() {
        let lines: Vec<String> = (0..10).map(|nth| format!("line {nth}")).collect();
        let mut screen = screen(&lines.join("\r\n"));
        screen.vi_mode_cursor.point = at(5, 0);
        let mut seeking = Seeking::default();
        let stands = |screen: &Term<_>| {
            let point = screen.vi_mode_cursor.point;
            (point.line.0, point.column.0, screen.grid().display_offset())
        };
        seeking.tries(&mut screen, "", false, false);
        assert!(
            seeking.lights(&screen, 0).is_empty(),
            "nothing typed was lit"
        );
        // Line 1 has one line over it: the view is on the oldest
        // six, as near his margin over it as they let it be.
        seeking.tries(&mut screen, "line 1", false, false);
        assert_eq!(
            stands(&screen),
            (-3, 0, 4),
            "line 1 wasn't gone to as typed"
        );
        assert_eq!(seeking.lights(&screen, 0).len(), 1);
        // Each key seeks anew from where the search began.
        seeking.tries(&mut screen, "line 9", false, false);
        assert_eq!(stands(&screen), (5, 0, 0));
        seeking.tries(&mut screen, "line 2", false, false);
        seeking.drops(&mut screen);
        assert_eq!(stands(&screen), (5, 0, 0), "given up, it stayed");
        assert!(
            seeking.lights(&screen, 0).is_empty(),
            "given up, it stayed lit"
        );
        assert_eq!(seeking.again(&mut screen, false, 1), Found::Unsought);
    }

    #[test]
    fn a_search_typed_while_the_cell_writes_on_begins_on_the_line_it_began_on() {
        let lines: Vec<String> = (0..10).map(|nth| format!("line {nth}")).collect();
        let mut screen = screen(&lines.join("\r\n"));
        // On line 7, the fourth of the six rows shown.
        screen.vi_mode_cursor.point = at(3, 0);
        let mut seeking = Seeking::default();
        let stands = |screen: &Term<_>| {
            let point = screen.vi_mode_cursor.point;
            (point.line.0, point.column.0, screen.grid().display_offset())
        };
        seeking.tries(&mut screen, "", false, false);
        // The screen takes the cursor up with its line, and the next
        // match from line 7 is line 8.
        goes_on(&mut screen, "\r\nline 10\r\nline 11");
        seeking.tries(&mut screen, "line", false, false);
        assert_eq!(stands(&screen), (2, 0, 0), "it began on another line");
        // A match that takes the view back, which the screen holds on
        // its lines: the search began where it began, and what's shown
        // is what was shown then, as far back as the cell has written.
        seeking.tries(&mut screen, "line 2", false, false);
        assert_eq!(stands(&screen), (-4, 0, 6), "it isn't on line 2");
        goes_on(&mut screen, "\r\nline 12\r\nline 13");
        seeking.tries(&mut screen, "line 3", false, false);
        assert_eq!(stands(&screen), (-5, 0, 7), "it isn't on line 3");
        goes_on(&mut screen, "\r\nline 14");
        seeking.drops(&mut screen);
        assert_eq!(stands(&screen), (-2, 0, 3), "given up, it's elsewhere");
    }

    #[test]
    fn a_search_typed_while_a_cell_owes_its_lines_stays_counted_from_the_key_before() {
        let lines: Vec<String> = (0..10).map(|nth| format!("line {nth}")).collect();
        let mut screen = screen(&lines.join("\r\n"));
        screen.vi_mode_cursor.point = at(5, 0);
        let mut seeking = Seeking::default();
        seeking.tries(&mut screen, "line 1", false, false);
        let was = (screen.vi_mode_cursor.point, screen.grid().display_offset());
        assert_eq!(was, (at(-3, 0), 4));
        // A key over what a cell has drawn so far goes where it goes,
        // and the cell puts him back where the key before left him.
        seeking.tries(&mut screen, "line 3", false, true);
        assert_eq!(screen.vi_mode_cursor.point, at(-1, 0));
        screen.vi_mode_cursor.point = was.0;
        screen.scroll_display(Scroll::Delta(2));
        seeking.drops(&mut screen);
        assert_eq!(
            (screen.vi_mode_cursor.point, screen.grid().display_offset()),
            (at(5, 0), 0),
            "given up, it's not where it began"
        );
    }

    #[test]
    fn a_search_given_up_on_a_screen_that_lost_its_lines_leaves_the_cursor_on_one_it_has() {
        let lines: Vec<String> = (0..10).map(|nth| format!("line {nth}")).collect();
        let mut screen = screen(&lines.join("\r\n"));
        screen.vi_mode_cursor.point = at(5, 0);
        let mut seeking = Seeking::default();
        seeking.tries(&mut screen, "line 1", false, false);
        assert_eq!(screen.vi_mode_cursor.point, at(-3, 0));
        // Eight lines under a cursor the screen has brought onto its
        // first row is no line it has.
        goes_on(&mut screen, "\x1b[3J");
        assert_eq!(seeking.drops(&mut screen), (8, -4));
        assert_eq!(
            (screen.vi_mode_cursor.point, screen.grid().display_offset()),
            (at(5, 0), 0),
            "the cursor went back to a line the screen no longer has"
        );
    }

    #[test]
    fn a_search_given_up_in_a_window_since_made_smaller_leaves_the_cursor_on_the_screen() {
        let mut screen = screen("one");
        screen.vi_mode_cursor.point = at(5, 19);
        let mut seeking = Seeking::default();
        seeking.tries(&mut screen, "", false, false);
        screen.resize(alacritty_terminal::term::test::TermSize::new(10, 3));
        seeking.drops(&mut screen);
        assert_eq!(
            screen.vi_mode_cursor.point,
            at(2, 9),
            "the cursor went back to a square the screen no longer has"
        );
    }

    #[test]
    fn a_search_kept_is_gone_through_by_n_and_says_its_place_until_the_cursor_leaves() {
        let mut screen = screen("one two\r\ntwo one\r\none");
        screen.vi_mode_cursor.point = at(0, 0);
        let mut seeking = Seeking::default();
        seeking.tries(&mut screen, "one", false, false);
        assert_eq!(seeking.keeps(&mut screen, "one", false), Found::At(None));
        assert_eq!(screen.vi_mode_cursor.point, at(1, 4));
        assert_eq!(seeking.place(&screen), Some(Place { nth: 2, of: 3 }));
        assert_eq!(seeking.lights(&screen, 0).len(), 3);
        assert_eq!(seeking.again(&mut screen, false, 1), Found::At(None));
        assert_eq!(
            seeking.again(&mut screen, false, 1),
            Found::At(Some(End::Bottom)),
            "going round wasn't said"
        );
        assert_eq!(seeking.place(&screen), Some(Place { nth: 1, of: 3 }));
        assert_eq!(
            seeking.again(&mut screen, true, 1),
            Found::At(Some(End::Top))
        );
        assert_eq!(seeking.again(&mut screen, true, 2), Found::At(None));
        assert_eq!(screen.vi_mode_cursor.point, at(0, 0));
        // A count that goes round says so whichever step did, and one
        // far past the matches lands where every step walked would.
        assert_eq!(
            seeking.again(&mut screen, false, 4),
            Found::At(Some(End::Bottom)),
            "a count that went round didn't say so"
        );
        assert_eq!(screen.vi_mode_cursor.point, at(1, 4));
        assert_eq!(
            seeking.again(&mut screen, true, u32::MAX - 1),
            Found::At(Some(End::Top))
        );
        assert_eq!(screen.vi_mode_cursor.point, at(2, 0));
        // The place is the match's, and goes as the cursor leaves it.
        screen.vi_mode_cursor.point = at(0, 1);
        assert_eq!(seeking.place(&screen), None);
        seeking.unlights();
        assert!(
            seeking.lights(&screen, 0).is_empty(),
            "put out, it stayed lit"
        );
        // Typed as nothing, the last pattern is sought the way asked.
        screen.vi_mode_cursor.point = at(0, 0);
        assert_eq!(
            seeking.keeps(&mut screen, "", true),
            Found::At(Some(End::Top))
        );
        assert_eq!(screen.vi_mode_cursor.point, at(2, 0));
        assert_eq!(
            seeking.lights(&screen, 0).len(),
            3,
            "sought again, it wasn't lit"
        );
        assert_eq!(
            seeking.keeps(&mut screen, "four", false),
            Found::Nowhere("four".to_owned())
        );
        assert_eq!(
            screen.vi_mode_cursor.point,
            at(2, 0),
            "nothing found moved it"
        );
        assert_eq!(
            seeking.keeps(&mut screen, "a(", false),
            Found::Unread("a(".to_owned())
        );
    }

    #[test]
    fn the_matches_shown_are_the_ones_on_the_rows_in_view() {
        let lines: Vec<String> = (0..10).map(|nth| format!("line {nth}")).collect();
        let mut screen = screen(&lines.join("\r\n"));
        let mut sought = Sought::new("line", false).expect("a pattern");
        let rows = |matches: Vec<Match>| -> Vec<i32> {
            matches
                .iter()
                .map(|matched| matched.start().line.0)
                .collect()
        };
        assert_eq!(rows(shown(&screen, &mut sought, 0)), [0, 1, 2, 3, 4, 5]);
        screen.scroll_display(Scroll::Delta(2));
        assert_eq!(rows(shown(&screen, &mut sought, 0)), [-2, -1, 0, 1, 2, 3]);
        // A window that shows a line more from past the view, as one
        // with a fold closed does, has that line's match lit too, and
        // none from past the lines the screen holds.
        let past = [-3, -2, -1, 0, 1, 2, 3, 4];
        assert_eq!(rows(shown(&screen, &mut sought, 1)), past);
        let all: Vec<i32> = (-4..=5).collect();
        assert_eq!(rows(shown(&screen, &mut sought, 9)), all);
    }
}
