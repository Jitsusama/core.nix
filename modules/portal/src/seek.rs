//! Vim's search on a cell's screen: what `/` and `?` find, where `n`
//! and `N` go from a cursor, which match that is of how many, and the
//! matches on the rows shown, which the screen lights.
//!
//! The pattern is a regular expression in the dialect the screen's own
//! search speaks, Rust's, not Vim's: a word, a path or a figure reads
//! the same in both, and `\v`, `\<` and Vim's other escapes don't. It
//! is matched without regard to case until it holds a capital, as his
//! editor's `ignorecase` and `smartcase` have it, and a search that
//! passes an end of what the screen holds goes round to the other, as
//! `wrapscan` does.

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Boundary, Column, Direction, Line, Point, Side};
use alacritty_terminal::term::Term;
use alacritty_terminal::term::search::{Match, RegexIter, RegexSearch};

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
}

impl Sought {
    /// The pattern `said`, sought backwards or forwards; none where
    /// it's no pattern the search can read.
    pub fn new(said: &str, back: bool) -> Option<Self> {
        let finds = RegexSearch::new(said).ok()?;
        Some(Self {
            said: said.to_owned(),
            back,
            finds,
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
        // The search takes in a match at the square it starts from,
        // so it starts a square on, round an end as the search goes.
        let origin = match way {
            Direction::Right => point.add(screen, Boundary::None, 1),
            Direction::Left => point.sub(screen, Boundary::None, 1),
        };
        let matched = screen.search_next(&mut sought.finds, origin, way, Side::Left, None)?;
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
    for matched in RegexIter::new(top, bottom, Direction::Right, screen, &mut sought.finds) {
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
/// shown holds only a part of it, in the order they're read.
pub fn shown<T>(screen: &Term<T>, sought: &mut Sought) -> Vec<Match> {
    let offset = i32::try_from(screen.grid().display_offset()).unwrap_or(i32::MAX);
    let rows = i32::try_from(screen.screen_lines()).unwrap_or(i32::MAX);
    let first = Point::new(Line(-offset), Column(0));
    let last = Point::new(Line(rows - 1 - offset), screen.last_column());
    // A line the screen wrapped is searched whole, so a match that
    // starts on a row above the first shown is lit where it shows.
    let first = screen.line_search_left(first);
    let last = screen.line_search_right(last);
    RegexIter::new(first, last, Direction::Right, screen, &mut sought.finds).collect()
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
}

/// An end of what the screen holds, which a search went round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Top,
    Bottom,
}

/// Where the cursor stood and how far back the view was as a search
/// began to be typed, with how many lines had scrolled off the top
/// by then, and what's typed so far where it's a pattern.
struct Typing {
    off: usize,
    from: Point,
    back: usize,
    sought: Option<Sought>,
}

impl Typing {
    /// Puts the cursor and the view back where the search began,
    /// which each key typed starts from anew, and says where that is
    /// now: as far down the cell's talk as it was, counted from its
    /// top. A cell that goes on writing takes a row and a view
    /// counted from its newest onto other lines, as his editor's
    /// search over a terminal begins on a line and not on a row.
    fn began<T: EventListener>(&self, screen: &mut Term<T>) -> Point {
        let count = |lines: usize| i32::try_from(lines).unwrap_or(i32::MAX);
        let grown = count(screen.history_size()) - count(self.off);
        // A window that changed size since holds other squares, as
        // does a cell that cleared its lines, and a cursor on none of
        // them breaks whatever reads the one under it: the column is
        // kept to those the screen has, and the screen keeps the line
        // to those shown each time the view is moved.
        screen.vi_mode_cursor.point = Point::new(
            Line(self.from.line.0 - grown),
            self.from.column.min(screen.last_column()),
        );
        let by = count(self.back) + grown - count(screen.grid().display_offset());
        screen.scroll_display(Scroll::Delta(by));
        screen.vi_mode_cursor.point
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
    /// it began while nothing matches.
    pub fn tries<T: EventListener>(&mut self, screen: &mut Term<T>, said: &str, back: bool) {
        let typing = self.typing.get_or_insert_with(|| Typing {
            off: screen.history_size(),
            from: screen.vi_mode_cursor.point,
            back: screen.grid().display_offset(),
            sought: None,
        });
        let from = typing.began(screen);
        typing.sought = Some(said)
            .filter(|said| !said.is_empty())
            .and_then(|said| Sought::new(said, back));
        let Some(sought) = &mut typing.sought else {
            return;
        };
        if let Some((matched, _)) = next(screen, sought, from, false, 1) {
            screen.vi_mode_cursor.point = *matched.start();
            screen.scroll_to_point(*matched.start());
        }
    }

    /// Gives up the search being typed: the cursor and the view go
    /// back where it began, and the pattern kept before it is kept.
    pub fn drops<T: EventListener>(&mut self, screen: &mut Term<T>) {
        if let Some(typing) = self.typing.take() {
            typing.began(screen);
        }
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
        let Some(kept) = &mut self.kept else {
            return Found::Unsought;
        };
        self.lit = true;
        self.place = None;
        let from = screen.vi_mode_cursor.point;
        let Some((matched, round)) = next(screen, kept, from, turned, times) else {
            return Found::Nowhere(kept.said.clone());
        };
        let at = *matched.start();
        screen.vi_mode_cursor.point = at;
        screen.scroll_to_point(at);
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
            kept: self
                .kept
                .as_ref()
                .and_then(|kept| Sought::new(&kept.said, kept.back)),
            lit: self.lit,
            ..Self::default()
        }
    }

    /// Puts out the kept pattern's matches until it's sought again, as
    /// `:nohlsearch` does.
    pub fn unlights(&mut self) {
        self.lit = false;
    }

    /// The matches to light on the rows shown: those of what's being
    /// typed, or of the pattern kept while it's lit.
    pub fn lights<T>(&mut self, screen: &Term<T>) -> Vec<Match> {
        let lit = self.lit;
        let sought = match &mut self.typing {
            Some(typing) => typing.sought.as_mut(),
            None => self.kept.as_mut().filter(|_| lit),
        };
        sought.map_or_else(Vec::new, |sought| shown(screen, sought))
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
        seeking.tries(&mut screen, "", false);
        assert!(seeking.lights(&screen).is_empty(), "nothing typed was lit");
        seeking.tries(&mut screen, "line 1", false);
        assert_eq!(
            stands(&screen),
            (-3, 0, 3),
            "line 1 wasn't gone to as typed"
        );
        assert_eq!(seeking.lights(&screen).len(), 1);
        // Each key seeks anew from where the search began.
        seeking.tries(&mut screen, "line 9", false);
        assert_eq!(stands(&screen), (5, 0, 0));
        seeking.tries(&mut screen, "line 2", false);
        seeking.drops(&mut screen);
        assert_eq!(stands(&screen), (5, 0, 0), "given up, it stayed");
        assert!(
            seeking.lights(&screen).is_empty(),
            "given up, it stayed lit"
        );
        assert_eq!(seeking.again(&mut screen, false, 1), Found::Unsought);
    }

    #[test]
    fn a_search_typed_while_the_cell_writes_on_begins_on_the_line_it_began_on() {
        let lines: Vec<String> = (0..10).map(|nth| format!("line {nth}")).collect();
        let mut screen = screen(&lines.join("\r\n"));
        // On line 7, the newest shown.
        screen.vi_mode_cursor.point = at(3, 0);
        let mut seeking = Seeking::default();
        let stands = |screen: &Term<_>| {
            let point = screen.vi_mode_cursor.point;
            (point.line.0, point.column.0, screen.grid().display_offset())
        };
        seeking.tries(&mut screen, "", false);
        goes_on(&mut screen, "\r\nline 10\r\nline 11");
        // The next match from line 7 is line 8, and what's shown is
        // what was shown as the search began, two lines back by now.
        seeking.tries(&mut screen, "line", false);
        assert_eq!(stands(&screen), (2, 0, 2), "it began on another line");
        goes_on(&mut screen, "\r\nline 12");
        seeking.drops(&mut screen);
        assert_eq!(stands(&screen), (0, 0, 3), "given up, it's elsewhere");
        // A cell that cleared what scrolled off has drawn fewer lines
        // than it began on: the cursor is on a square the screen has,
        // its last row, and the search goes from there.
        seeking.tries(&mut screen, "", false);
        goes_on(
            &mut screen,
            "\x1b[2J\x1b[H\x1b[3Jone\r\n\r\n\r\none\r\n\r\none",
        );
        seeking.tries(&mut screen, "one", true);
        assert_eq!(stands(&screen), (3, 0, 0), "it began off the screen");
        seeking.drops(&mut screen);
        assert_eq!(stands(&screen), (5, 0, 0));
    }

    #[test]
    fn a_search_given_up_in_a_window_since_made_smaller_leaves_the_cursor_on_the_screen() {
        let mut screen = screen("one");
        screen.vi_mode_cursor.point = at(5, 19);
        let mut seeking = Seeking::default();
        seeking.tries(&mut screen, "", false);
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
        seeking.tries(&mut screen, "one", false);
        assert_eq!(seeking.keeps(&mut screen, "one", false), Found::At(None));
        assert_eq!(screen.vi_mode_cursor.point, at(1, 4));
        assert_eq!(seeking.place(&screen), Some(Place { nth: 2, of: 3 }));
        assert_eq!(seeking.lights(&screen).len(), 3);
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
        assert!(seeking.lights(&screen).is_empty(), "put out, it stayed lit");
        // Typed as nothing, the last pattern is sought the way asked.
        screen.vi_mode_cursor.point = at(0, 0);
        assert_eq!(
            seeking.keeps(&mut screen, "", true),
            Found::At(Some(End::Top))
        );
        assert_eq!(screen.vi_mode_cursor.point, at(2, 0));
        assert_eq!(
            seeking.lights(&screen).len(),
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
        assert_eq!(rows(shown(&screen, &mut sought)), [0, 1, 2, 3, 4, 5]);
        screen.scroll_display(Scroll::Delta(2));
        assert_eq!(rows(shown(&screen, &mut sought)), [-2, -1, 0, 1, 2, 3]);
    }
}
