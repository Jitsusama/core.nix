//! Vim's `*` and `#` on a cell's screen: the word under the cursor is
//! sought on from it or back, and kept as the pattern `n` and `N` go
//! on with.
//!
//! A word of letters is sought whole, so `gate` isn't found in
//! `gates`, and a run of marks wherever it is, as Vim seeks each. It
//! is sought whatever its case, capitals and all: his editor's
//! `smartcase` is for a pattern he typed and not for these two keys.
//!
//! The screen's own search reads a word's edge by ASCII's letters
//! alone, so the edge isn't written in the pattern: the word is sought
//! as its letters, and a match with a letter beside it on its line is
//! passed over.

use alacritty_terminal::event::EventListener;
use alacritty_terminal::term::Term;
use alacritty_terminal::term::search::{Match, RegexSearch};

use super::{Found, Seeking, Sought};
use crate::words;

/// The marks the screen's search reads as more than themselves, each
/// sought as itself once a backslash is before it.
const READ: &str = r"\.+*?()|[]{}^$#&-~";

/// The marks Vim's own pattern reads so, which `*` writes after a
/// backslash in the pattern it keeps.
const VIMS: &str = r"\/.*$^~[";

/// Whether a match is a whole word: no letter is beside either end of
/// it on its line.
pub(super) fn whole<T>(screen: &Term<T>, matched: &Match) -> bool {
    !words::goes_past(screen, *matched.start(), false)
        && !words::goes_past(screen, *matched.end(), true)
}

impl Sought {
    /// A word sought as `*` seeks the one under the cursor, or as `#`
    /// does when `back`. It's said as Vim says the pattern it keeps
    /// for one; none where the search can't read it.
    pub fn word(word: &str, back: bool) -> Option<Self> {
        let whole = word.chars().next().is_some_and(words::lettered);
        let written = |marks: &str| -> String {
            let slashed = |letter: char| marks.contains(letter).then_some('\\');
            word.chars()
                .flat_map(|letter| slashed(letter).into_iter().chain([letter]))
                .collect()
        };
        let finds = RegexSearch::new(&format!("(?i){}", written(READ))).ok()?;
        let said = if whole {
            format!(r"\<{}\>", written(VIMS))
        } else {
            written(VIMS)
        };
        Some(Self {
            said,
            back,
            finds,
            whole,
            word: Some(word.to_owned()),
        })
    }

    /// The same pattern sought the same way, for another screen.
    pub(super) fn anew(&self) -> Option<Self> {
        match &self.word {
            Some(word) => Self::word(word, self.back),
            None => Self::new(&self.said, self.back),
        }
    }
}

impl Seeking {
    /// Seeks the word under the cursor as Vim's `*` does, or its `#`
    /// when `back`: `times` matches on from the word's first square,
    /// so a cursor on a blank before the word lands past it, and the
    /// word is kept as the pattern. With no word to seek the pattern
    /// kept before stays and the cursor where it stood.
    pub fn word<T: EventListener>(
        &mut self,
        screen: &mut Term<T>,
        back: bool,
        times: u32,
    ) -> Found {
        let stood = screen.vi_mode_cursor.point;
        let Some((start, word)) = words::under(screen, stood) else {
            return Found::Wordless;
        };
        let Some(sought) = Sought::word(&word, back) else {
            return Found::Unread(word);
        };
        self.kept = Some(sought);
        self.on(screen, start, false, times)
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::index::{Column, Line, Point};

    use super::super::{End, Place};
    use super::*;
    use crate::written::screen;

    /// What Neovim's own buffer held when it was asked where `*` and
    /// `#` go: its lines counted from one and these from none.
    const ASKED: &str = "foo bar foo.bar Foo\r\n  --foo food foo_bar\r\n... ---\r\nx foo";

    fn at(line: i32, column: usize) -> Point {
        Point::new(Line(line), Column(column))
    }

    /// Where `*` leaves a cursor from a square, or `#` when `back`,
    /// and the end of the screen it went round.
    fn star(
        screen: &mut Term<VoidListener>,
        from: (i32, usize),
        back: bool,
        times: u32,
    ) -> ((i32, usize), Option<End>) {
        screen.vi_mode_cursor.point = at(from.0, from.1);
        let found = Seeking::default().word(screen, back, times);
        let Found::At(round) = found else {
            panic!("from {from:?} it came out {found:?}");
        };
        let stands = screen.vi_mode_cursor.point;
        ((stands.line.0, stands.column.0), round)
    }

    #[test]
    fn star_goes_to_the_next_whole_word_as_neovim_s_does() {
        let mut screen = screen(ASKED);
        let mut on = |from, times| star(&mut screen, from, false, times);
        // From anywhere in the word, and not to food or foo_bar.
        assert_eq!(on((0, 0), 1), ((0, 8), None));
        assert_eq!(on((0, 1), 1), ((0, 8), None));
        assert_eq!(on((0, 8), 1), ((0, 16), None));
        // Whatever its case, a capital in it or not.
        assert_eq!(on((0, 16), 1), ((1, 4), None));
        // A count goes that many on, round the bottom where it must.
        assert_eq!(on((0, 0), 2), ((0, 16), None));
        assert_eq!(on((0, 0), 3), ((1, 4), None));
        assert_eq!(on((0, 0), 9), ((3, 2), Some(End::Bottom)));
        assert_eq!(on((3, 2), 1), ((0, 0), Some(End::Bottom)));
        // On a blank or a mark it's the word after, sought from that
        // word's start: the one the cursor was before isn't the next.
        assert_eq!(on((0, 3), 1), ((0, 12), None));
        assert_eq!(on((1, 0), 1), ((3, 2), None));
        // A word the screen holds once is gone round to.
        assert_eq!(on((1, 8), 1), ((1, 8), Some(End::Bottom)));
        assert_eq!(on((1, 13), 1), ((1, 13), Some(End::Bottom)));
        assert_eq!(on((3, 0), 1), ((3, 0), Some(End::Bottom)));
    }

    #[test]
    fn hash_goes_to_the_whole_word_before_as_neovim_s_does() {
        let mut screen = screen(ASKED);
        let mut back = |from| star(&mut screen, from, true, 1);
        assert_eq!(back((0, 1)), ((3, 2), Some(End::Top)));
        assert_eq!(back((0, 8)), ((0, 0), None));
        assert_eq!(back((0, 16)), ((0, 8), None));
        // From the start of the word after the cursor, not the cursor.
        assert_eq!(back((1, 0)), ((0, 16), None));
    }

    #[test]
    fn a_run_of_marks_is_sought_wherever_it_is_and_said_as_vim_says_it() {
        let mut screen = screen("... ---\r\n....\r\n  !!  \r\na.b a.b ab\r\nx-> ->");
        let mut on = |from| star(&mut screen, from, false, 1);
        // Three dots are found in four, where a word wouldn't be.
        assert_eq!(on((0, 0)), ((1, 0), None));
        assert_eq!(on((0, 4)), ((0, 4), Some(End::Bottom)));
        // Before the only marks on a line, it goes round to them.
        assert_eq!(on((2, 0)), ((2, 2), Some(End::Bottom)));
        // On the dot between two letters it's the letter after.
        assert_eq!(on((3, 0)), ((3, 4), None));
        assert_eq!(on((3, 1)), ((3, 6), None));
        assert_eq!(on((3, 8)), ((3, 8), Some(End::Bottom)));
        // Marks are found beside a letter as anywhere else.
        assert_eq!(on((4, 1)), ((4, 4), None));
        assert_eq!(on((4, 4)), ((4, 1), Some(End::Bottom)));
        let said = |word: &str| Sought::word(word, false).map(|sought| sought.said);
        assert_eq!(said("foo_1").as_deref(), Some(r"\<foo_1\>"));
        assert_eq!(said("...").as_deref(), Some(r"\.\.\."));
        assert_eq!(said(r"/[.*]~^$\?").as_deref(), Some(r"\/\[\.\*]\~\^\$\\?"));
        assert_eq!(said("->").as_deref(), Some("->"));
    }

    #[test]
    fn a_word_of_letters_past_ascii_s_is_sought_whole_too() {
        let mut screen = screen("caf\u{e9} xcaf\u{e9} caf\u{e9}s\r\ncaf\u{e9}");
        assert_eq!(star(&mut screen, (0, 0), false, 1), ((1, 0), None));
        assert_eq!(
            star(&mut screen, (1, 0), true, 1),
            ((0, 0), None),
            "# stopped in a longer word"
        );
    }

    #[test]
    fn a_word_of_wide_letters_is_found_by_its_first_squares() {
        // Each letter takes two squares, the second no letter's own.
        let mut screen = screen("\u{65e5}\u{672c} x \u{65e5}\u{672c}\u{8a9e}\r\n \u{65e5}\u{672c}");
        assert_eq!(star(&mut screen, (0, 2), false, 1), ((1, 1), None));
        assert_eq!(star(&mut screen, (1, 0), true, 1), ((0, 0), None));
    }

    #[test]
    fn a_word_the_screen_wrapped_is_found_whole_and_no_part_of_it_is() {
        // Twenty squares to a row: wrapped is on two rows, and its
        // first four letters are no word.
        let mut screen = screen("wrap 0123456789 wrapped\r\nwrap wrapped");
        assert_eq!(star(&mut screen, (0, 0), false, 1), ((2, 0), None));
        assert_eq!(star(&mut screen, (1, 1), false, 1), ((2, 5), None));
        assert_eq!(star(&mut screen, (2, 6), true, 1), ((0, 16), None));
    }

    #[test]
    fn the_word_is_kept_for_n_and_lit_and_placed_among_the_whole_ones() {
        let mut screen = screen(ASKED);
        screen.vi_mode_cursor.point = at(0, 0);
        let mut seeking = Seeking::default();
        assert_eq!(
            seeking.word(&mut screen, true, 1),
            Found::At(Some(End::Top))
        );
        assert_eq!(screen.vi_mode_cursor.point, at(3, 2));
        assert_eq!(seeking.place(&screen), Some(Place { nth: 5, of: 5 }));
        // n goes on the way # sought, and N the other.
        assert_eq!(seeking.again(&mut screen, false, 1), Found::At(None));
        assert_eq!(screen.vi_mode_cursor.point, at(1, 4));
        assert_eq!(seeking.place(&screen), Some(Place { nth: 4, of: 5 }));
        assert_eq!(
            seeking.again(&mut screen, true, 2),
            Found::At(Some(End::Bottom))
        );
        assert_eq!(screen.vi_mode_cursor.point, at(0, 0));
        // Only the whole words are lit.
        let lit: Vec<(i32, usize)> = seeking
            .lights(&screen, 0)
            .iter()
            .map(|matched| (matched.start().line.0, matched.start().column.0))
            .collect();
        assert_eq!(lit, [(0, 0), (0, 8), (0, 16), (1, 4), (3, 2)]);
    }

    #[test]
    fn with_no_word_on_the_line_nothing_is_sought_and_the_pattern_before_is_kept() {
        let mut screen = screen("foo\r\n\r\nfoo  ");
        let mut seeking = Seeking::default();
        screen.vi_mode_cursor.point = at(1, 0);
        assert_eq!(seeking.word(&mut screen, false, 1), Found::Wordless);
        assert_eq!(seeking.again(&mut screen, false, 1), Found::Unsought);
        screen.vi_mode_cursor.point = at(0, 0);
        assert_eq!(seeking.word(&mut screen, false, 1), Found::At(None));
        // Past the last word of its line, with the line under it
        // holding one: a line's end is not read past.
        screen.vi_mode_cursor.point = at(2, 4);
        assert_eq!(seeking.word(&mut screen, false, 1), Found::Wordless);
        assert_eq!(screen.vi_mode_cursor.point, at(2, 4));
        assert_eq!(
            seeking.again(&mut screen, false, 1),
            Found::At(Some(End::Bottom))
        );
        assert_eq!(screen.vi_mode_cursor.point, at(0, 0));
    }

    #[test]
    fn a_word_carried_to_a_screen_that_holds_it_only_in_longer_ones_is_not_found() {
        let mut first = screen("gate");
        first.vi_mode_cursor.point = at(0, 0);
        let mut seeking = Seeking::default();
        seeking.word(&mut first, false, 1);
        // Another cell's screen takes the pattern up whole as it was
        // sought: n there passes every part of a longer word, and
        // comes back once it has been round them all.
        let mut parts = screen("gates agate\r\ngate_1");
        let mut carried = seeking.carried();
        let said = r"\<gate\>".to_owned();
        assert_eq!(carried.again(&mut parts, false, 1), Found::Nowhere(said));
        assert_eq!(
            carried.again(&mut parts, true, 3),
            Found::Nowhere(r"\<gate\>".to_owned())
        );
        assert!(carried.lights(&parts, 0).is_empty(), "a part was lit");
        let mut whole = screen("gates\r\nGATE");
        let mut carried = seeking.carried();
        assert_eq!(carried.again(&mut whole, false, 1), Found::At(None));
        assert_eq!(whole.vi_mode_cursor.point, at(1, 0));
    }
}
