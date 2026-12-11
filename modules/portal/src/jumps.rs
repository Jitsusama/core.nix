//! The places Normal's cursor jumped from, kept as Vim keeps its jump
//! list, so that Ctrl+O and Ctrl+I walk them and `''` goes back to
//! the last as they do in his editor.
//!
//! Vim's rule, read from its source and held to what Neovim 0.12.6
//! answers (`jumps.neovim.txt`): a key that jumps leaves the place it
//! jumped from at the list's end; the first Ctrl+O of a walk leaves
//! where he stands there too, so Ctrl+I can come back to it; a place
//! on a line that a later place is on is dropped as a walk begins, and
//! so is a last place on the line he stands on; a count past either
//! end of the list goes nowhere. The place before the latest jump is
//! kept apart for `''`, which is a jump itself, so twice it's there
//! and back. A mark of his own is a place named by a letter
//! (`marks.neovim.txt`): going to one is a jump, which like `''`
//! leaves the place `''` goes to as it was where it took him to the
//! square he stood on, and `m` before either of the keys that go to
//! one leaves where he stands as a jump would.
//!
//! A screen's lines move as its cell talks on, so a place is its line
//! as counted from the first line the screen kept, how far into the
//! line it is, and what the line's first row read: gone back to, it's
//! the row that many lines down where that still reads the same, or
//! the nearest row up that does
//! (past all the lines a screen keeps the count stands still), or
//! else that row whatever it reads, since a session draws its last
//! rows again and again and a place among them is still the screen's
//! end.

use std::collections::BTreeMap;

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::Term;

use crate::words;

/// The most places kept, as Vim keeps a hundred: the oldest goes
/// first.
const MOST: usize = 100;

/// A place the cursor was at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// Its line, counted from the first the screen kept: the first
    /// row of it, where the screen wrapped it across several.
    pub line: i64,
    /// How many squares into the line, over every row of it.
    pub column: usize,
    /// What the line's first row read.
    pub reads: String,
}

impl Place {
    /// Whether this is the square another is, whatever either read.
    fn is(&self, other: &Self) -> bool {
        (self.line, self.column) == (other.line, other.column)
    }
}

/// The places jumped from, and which of them he's walked to.
#[derive(Debug, Default)]
pub struct Jumps {
    places: Vec<Place>,
    /// The place of the list he walked to last: past its last while
    /// he has walked to none since a jump.
    at: usize,
    /// The place the latest jump was made from, which `''` goes to.
    before: Option<Place>,
    /// The one before that, until the jump is seen to have moved him.
    earlier: Option<Place>,
    /// The marks of his own, by their letters.
    named: BTreeMap<char, Place>,
}

impl Jumps {
    /// Keeps the place a jump is made from, at the list's end.
    pub fn leaves(&mut self, from: Place) {
        self.earlier = self.before.replace(from.clone());
        self.places.push(from);
        if self.places.len() > MOST {
            self.places.remove(0);
        }
        self.at = self.places.len();
    }

    /// Hears where the key that left a place has put him: on the
    /// square he left, the place `''` goes to is the one it was.
    pub fn lands(&mut self, on: &Place) {
        let earlier = self.earlier.take();
        if earlier.is_some() && self.before.as_ref().is_some_and(|before| before.is(on)) {
            self.before = earlier;
        }
    }

    /// Keeps a place he marks as one a jump was made from: wherever
    /// he then is, on it too, it's the place `''` goes to.
    pub fn marks(&mut self, from: Place) {
        self.leaves(from);
        self.earlier = None;
    }

    /// The place the latest jump was made from, where one was made.
    pub fn before(&self) -> Option<&Place> {
        self.before.as_ref()
    }

    /// Names a place by a letter, as a mark of his own, in place of
    /// any the letter named.
    pub fn names(&mut self, letter: char, place: Place) {
        self.named.insert(letter, place);
    }

    /// The place a letter names, where he's named one by it.
    pub fn named(&self, letter: char) -> Option<&Place> {
        self.named.get(&letter)
    }

    /// Walks `times` places back through the list from where he
    /// stands, or on, and gives the place walked to: none where the
    /// list holds no place that far.
    pub fn walks(&mut self, from: &Place, back: bool, times: u32) -> Option<&Place> {
        self.tidies(from.line);
        let times = usize::try_from(times).unwrap_or(usize::MAX);
        let to = |at: usize, held: usize| {
            let to = if back {
                at.checked_sub(times)
            } else {
                at.checked_add(times)
            };
            to.filter(|to| *to < held)
        };
        to(self.at, self.places.len())?;
        // A walk's first step back leaves where he stands at the
        // list's end, for Ctrl+I to come back to.
        if self.at == self.places.len() {
            self.leaves(from.clone());
            self.at -= 1;
        }
        self.at = to(self.at, self.places.len())?;
        self.places.get(self.at)
    }

    /// Drops each place on a line a later place is on, and a last
    /// place on the line he stands on while he has walked to none.
    fn tidies(&mut self, line: i64) {
        let places = std::mem::take(&mut self.places);
        let mut at = None;
        for (nth, place) in places.iter().enumerate() {
            if nth == self.at {
                at = Some(self.places.len());
            }
            if !places[nth + 1..]
                .iter()
                .any(|later| later.line == place.line)
            {
                self.places.push(place.clone());
            }
        }
        self.at = at.unwrap_or(self.places.len());
        let ends_here = self.places.last().is_some_and(|last| last.line == line);
        if self.at == self.places.len() && ends_here {
            self.places.pop();
            self.at = self.places.len();
        }
    }
}

/// What a row of the screen reads.
fn reads<T>(screen: &Term<T>, row: i32) -> String {
    let (first, last) = (Column(0), screen.last_column());
    screen.bounds_to_string(Point::new(Line(row), first), Point::new(Line(row), last))
}

/// How many lines have scrolled off the screen's top.
fn off<T>(screen: &Term<T>) -> i64 {
    i64::try_from(screen.history_size()).unwrap_or(i64::MAX)
}

/// The place the window's own cursor is at.
pub fn place<T>(screen: &Term<T>) -> Place {
    let point = screen.vi_mode_cursor.point;
    let first = words::rows(screen, point.line).0;
    let down = usize::try_from(point.line.0 - first.0).unwrap_or(0);
    Place {
        line: off(screen).saturating_add(i64::from(first.0)),
        column: down * screen.columns() + point.column.0,
        reads: reads(screen, first.0),
    }
}

/// The square of the screen a place is on now (the module's note):
/// as many squares into the line whose first row is the one its
/// count names, kept to the rows the screen holds, or the nearest up
/// from it that reads as the place did where that one doesn't.
pub fn square<T>(screen: &Term<T>, place: &Place) -> Point {
    let (top, bottom) = (screen.topmost_line().0, screen.bottommost_line().0);
    let counted = place.line.saturating_sub(off(screen));
    let counted = counted.clamp(i64::from(top), i64::from(bottom));
    let counted = i32::try_from(counted).unwrap_or(bottom);
    let same = |row: &i32| reads(screen, *row) == place.reads;
    let found = std::iter::once(counted)
        .chain((top..counted).rev())
        .find(same);
    let first = found.unwrap_or(counted);
    let down = i32::try_from(place.column / screen.columns()).unwrap_or(i32::MAX);
    let last = words::rows(screen, Line(first)).1.0;
    let row = first.saturating_add(down).min(last);
    Point::new(Line(row), Column(place.column % screen.columns()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::written::{goes_on, screen};

    /// What Neovim 0.12.6 answers: on each line a run of keys typed
    /// from the first line of sixty, each two blanks in, and after
    /// each key the cursor's line and column, with a `!` where Neovim
    /// said no mark is set.
    const NEOVIM: &str = include_str!("jumps.neovim.txt");
    const LINES: i64 = 60;
    const INDENT: usize = 2;

    fn at(line: i64, column: usize) -> Place {
        Place {
            line,
            column,
            reads: String::new(),
        }
    }

    /// A key of a run and the count before it: `12G` is `G` and 12.
    fn counted(key: &str) -> (&str, Option<u32>) {
        let figures = key.len() - key.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        (&key[figures..], key[..figures].parse().ok())
    }

    /// Presses a key of a run as the cell would: where it leaves the
    /// cursor, and whether there was no place for it to go to.
    fn pressed(jumps: &mut Jumps, stands: &Place, key: &str) -> (Place, bool) {
        let (key, count) = counted(key);
        let (line, column) = (stands.line, stands.column);
        let mut unset = false;
        let to = match key {
            "j" => at((line + 1).min(LINES), column),
            "k" => at((line - 1).max(1), column),
            "l" => at(line, column + 1),
            "G" | "gg" => {
                jumps.leaves(stands.clone());
                let last = if key == "G" { LINES } else { 1 };
                at(count.map_or(last, i64::from), column)
            }
            "''" | "``" => {
                let before = jumps.before().cloned();
                unset = before.is_none();
                before.map_or_else(
                    || stands.clone(),
                    |before| {
                        jumps.leaves(stands.clone());
                        let column = if key == "''" { INDENT } else { before.column };
                        at(before.line, column)
                    },
                )
            }
            "<C-o>" | "<C-i>" => {
                let walked = jumps.walks(stands, key == "<C-o>", count.unwrap_or(1));
                walked.cloned().unwrap_or_else(|| stands.clone())
            }
            other => panic!("no key of a run: {other}"),
        };
        jumps.lands(&to);
        (to, unset)
    }

    /// What Neovim 0.12.6 answers with marks of his own among the
    /// keys, as `NEOVIM` says the rest: `ma` and `mb` name a place,
    /// a quote or a backtick before a letter goes to the one it
    /// names, and none is ever named by `c`.
    const MARKED: &str = include_str!("marks.neovim.txt");

    /// Presses a key of a run that names a place or goes to one
    /// named, or any other as `pressed` does.
    fn marked(jumps: &mut Jumps, stands: &Place, key: &str) -> (Place, bool) {
        let mut letters = counted(key).0.chars();
        match (letters.next(), letters.next()) {
            (Some('m'), Some('\'' | '`')) => jumps.marks(stands.clone()),
            (Some('m'), Some(letter)) => jumps.names(letter, stands.clone()),
            (Some(by @ ('\'' | '`')), Some(letter)) if letter.is_ascii_lowercase() => {
                let Some(named) = jumps.named(letter).cloned() else {
                    return (stands.clone(), true);
                };
                jumps.leaves(stands.clone());
                let column = if by == '`' { named.column } else { INDENT };
                let to = at(named.line, column);
                jumps.lands(&to);
                return (to, false);
            }
            _ => return pressed(jumps, stands, key),
        }
        (stands.clone(), false)
    }

    /// Presses each run of an answer file from the first line's
    /// first square, holding each key to its answer, and counts the
    /// keys pressed.
    fn agrees(answers: &str, press: fn(&mut Jumps, &Place, &str) -> (Place, bool)) -> usize {
        let mut steps = 0;
        for (nth, run) in answers.lines().enumerate() {
            let mut jumps = Jumps::default();
            let mut stands = at(1, 0);
            for step in run.split(' ') {
                let (key, answer) = step.split_once('=').expect("a key and its answer");
                let (said, unset) = press(&mut jumps, &stands, key);
                let no_mark = if unset { "!" } else { "" };
                let ours = format!("{},{}{no_mark}", said.line, said.column);
                assert_eq!(ours, answer, "run {}: {key} of {run}", nth + 1);
                stands = said;
                steps += 1;
            }
        }
        steps
    }

    #[test]
    fn the_list_is_walked_and_gone_back_through_as_neovim_s() {
        assert_eq!(agrees(NEOVIM, pressed), 9600);
    }

    #[test]
    fn a_mark_of_his_own_is_named_and_gone_to_as_neovim_s() {
        assert_eq!(agrees(MARKED, marked), 9600);
        assert!(MARKED.contains(" `a="), "no run goes to a mark");
    }

    /// What Neovim 0.12.6 answers with `y` up to a mark among the
    /// keys, as `MARKED` says the rest: `y'a`, a backtick's, and
    /// either key twice after the `y`, each line of the buffer
    /// indented alike.
    const YANKED: &str = include_str!("ymarks.neovim.txt");

    /// Presses a key of a run that copies up to a mark as the cell
    /// does (cell/jumped.rs), or any other as `marked` does: going
    /// to the mark is a jump from where he stands, and where the
    /// cursor rests once it has copied is where that jump landed.
    fn yanked(jumps: &mut Jumps, stands: &Place, key: &str) -> (Place, bool) {
        let Some(to) = key.strip_prefix('y') else {
            return marked(jumps, stands, key);
        };
        let mut keys = to.chars();
        let (by, what) = (keys.next(), keys.next());
        let to = match what {
            Some(letter) if what != by => jumps.named(letter).cloned(),
            _ => jumps.before().cloned(),
        };
        let Some(to) = to else {
            return (stands.clone(), true);
        };
        jumps.leaves(stands.clone());
        let rests = if by == Some('`') {
            let first = (to.line, to.column).min((stands.line, stands.column));
            at(first.0, first.1)
        } else if to.line < stands.line {
            at(to.line, INDENT)
        } else if to.line == stands.line {
            at(stands.line, stands.column.min(INDENT))
        } else {
            stands.clone()
        };
        jumps.lands(&rests);
        (rests, false)
    }

    #[test]
    fn y_to_a_mark_is_a_jump_that_lands_where_the_cursor_rests_as_neovim_s() {
        assert_eq!(agrees(YANKED, yanked), 9600);
        for by in [" y'a=", " y`a=", " y''=", " y``="] {
            assert!(YANKED.contains(by), "no run copies by{by}");
        }
    }

    #[test]
    fn a_place_marked_is_the_one_gone_back_to_though_he_stands_on_it_after() {
        let mut jumps = Jumps::default();
        jumps.leaves(at(5, 0));
        jumps.lands(&at(9, 0));
        // A jump that left him where he was leaves the place before.
        jumps.leaves(at(9, 0));
        jumps.lands(&at(9, 0));
        assert_eq!(jumps.before(), Some(&at(5, 0)));
        // A place he marks stays the one, on it or not.
        jumps.marks(at(9, 0));
        jumps.lands(&at(9, 0));
        assert_eq!(jumps.before(), Some(&at(9, 0)));
        assert_eq!(jumps.named('a'), None, "a mark nobody named");
        jumps.names('a', at(3, 1));
        jumps.names('a', at(4, 2));
        assert_eq!(jumps.named('a'), Some(&at(4, 2)));
        assert_eq!(jumps.named('b'), None, "another letter's mark");
    }

    #[test]
    fn a_hundred_places_are_kept_and_the_oldest_let_go() {
        let mut jumps = Jumps::default();
        for line in 1..=101 {
            jumps.leaves(at(line, 0));
            jumps.lands(&at(line + 1, 0));
        }
        // The walk's first step leaves where he stands too, which
        // lets the place of line 2 go as line 1's went.
        let stands = at(200, 0);
        assert_eq!(jumps.walks(&stands, true, 99), Some(&at(3, 0)));
        assert_eq!(
            jumps.walks(&at(3, 0), true, 1),
            None,
            "an older place was kept"
        );
        assert_eq!(jumps.walks(&at(3, 0), false, 99), Some(&stands));
    }

    #[test]
    fn a_place_is_found_again_where_the_cell_s_talk_took_its_line() {
        let mut held = screen("one\r\ntwo\r\nthree");
        held.vi_mode_cursor.point = Point::new(Line(1), Column(2));
        let was = place(&held);
        assert_eq!((was.line, was.column, was.reads.trim_end()), (1, 2, "two"));
        assert_eq!(square(&held, &was), Point::new(Line(1), Column(2)));
        // Lines added under it scroll it off the top, counted there.
        for nth in 0..30 {
            goes_on(&mut held, &format!("\r\nmore {nth}"));
        }
        let scrolled = i32::try_from(held.history_size()).expect("a few lines");
        assert!(scrolled > 0, "nothing scrolled off");
        let there = Point::new(Line(1 - scrolled), Column(2));
        assert_eq!(square(&held, &was), there);
        // Where the count is off, it's the nearest row up that reads
        // the same.
        let lower = Place {
            line: was.line + 2,
            ..was.clone()
        };
        assert_eq!(square(&held, &lower), there);
        // Read as nothing the screen holds, it's the row counted, and
        // a count past either end is the screen's first row or last.
        let unread = Place {
            reads: "gone".to_owned(),
            ..was.clone()
        };
        assert_eq!(square(&held, &unread), there);
        let over = Place {
            line: -9,
            ..unread.clone()
        };
        assert_eq!(square(&held, &over).line, held.topmost_line());
        let under = Place {
            line: 9_000,
            ..unread
        };
        assert_eq!(square(&held, &under).line, held.bottommost_line());
    }

    #[test]
    fn a_place_on_a_line_the_screen_wrapped_is_counted_from_the_line_s_first_row() {
        // Twenty squares a row: the line wraps onto a second.
        let mut held = screen("short\r\nfive5 five5 five5 five5 and more\r\nlast");
        held.vi_mode_cursor.point = Point::new(Line(2), Column(4));
        let was = place(&held);
        assert_eq!((was.line, was.column), (1, 24));
        assert_eq!(was.reads.trim_end(), "five5 five5 five5 fi");
        assert_eq!(square(&held, &was), Point::new(Line(2), Column(4)));
        // The same line from its first row is the same line.
        held.vi_mode_cursor.point = Point::new(Line(1), Column(4));
        assert_eq!(place(&held).line, was.line);
        // A place further in than its line has rows is on the last
        // of them.
        let deep = Place {
            column: 20 * 9 + 3,
            ..was
        };
        assert_eq!(square(&held, &deep), Point::new(Line(2), Column(3)));
    }
}
