//! Vim's `*` and `#` on a cell's screen: the word under the cursor is
//! sought on from it or back, and kept as the pattern `n` and `N` go
//! on with.
//!
//! A word of letters is sought whole, so `gate` isn't found in
//! `gates`, and a run of marks wherever it is, as Vim seeks each. It
//! is sought whatever its case, capitals and all: his editor's
//! `smartcase` is for a pattern he typed and not for these two keys.
//! After `g` the two seek the same word wherever it is, so `gate` is
//! found in `gates` and in `agate`, as Vim's `g*` and `g#` find it.
//!
//! The screen's own search reads a word's edge by ASCII's letters
//! alone, so the edge isn't written in the pattern: the word is sought
//! as its letters, and a match with a letter beside it on its line is
//! passed over.
//!
//! While he selects, the two seek what's selected and no word, as his
//! editor's do: letter for letter wherever it is, and whatever its
//! case until it holds a capital, as a pattern he typed. The search
//! stops at a line's end, so what's selected over more than one line
//! isn't sought.

use alacritty_terminal::event::EventListener;
use alacritty_terminal::index::Point;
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

/// The text with a backslash before each of the marks.
fn written(text: &str, marks: &str) -> String {
    let slashed = |letter: char| marks.contains(letter).then_some('\\');
    text.chars()
        .flat_map(|letter| slashed(letter).into_iter().chain([letter]))
        .collect()
}

/// What's written between Vim's marks for a word's ends, where `said`
/// is so written and holds anything between them: how `*` writes the
/// word it sought, which the search line's history recalls and the
/// line then seeks whole, as a pattern he typed otherwise.
pub(super) fn between(said: &str) -> Option<&str> {
    let between = said.strip_prefix(r"\<")?.strip_suffix(r"\>")?;
    (!between.is_empty()).then_some(between)
}

/// Vim's mark that what follows it is sought letter for letter: how
/// `*` writes what it sought while he selected.
pub(super) const VERBATIM: &str = r"\V";

/// What the screen's search is to find for what was `said` after that
/// mark, which the search line's history recalls: each letter as
/// itself. Two backslashes are one, as Vim reads them there; one
/// before anything else is a form of Vim's the screen's search has
/// none for, and nothing is nothing to seek, so neither is read.
pub(super) fn verbatim(said: &str) -> Option<String> {
    let mut letters = said.chars();
    let mut text = String::new();
    while let Some(letter) = letters.next() {
        let slashed = letter == '\\';
        let read = if slashed { letters.next()? } else { letter };
        if slashed && read != '\\' {
            return None;
        }
        text.push(read);
    }
    (!text.is_empty()).then(|| written(&text, READ))
}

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
        Self::worded(word, back, true)
    }

    /// The same word sought as `g*` seeks it, or as `g#` does when
    /// `back`: wherever it is, inside a longer word too, and said as
    /// Vim says that pattern, with no mark for a word's ends.
    pub fn part(word: &str, back: bool) -> Option<Self> {
        Self::worded(word, back, false)
    }

    /// A word sought whatever its case: whole where `bounded` and it
    /// is one of letters, wherever it is otherwise.
    fn worded(word: &str, back: bool, bounded: bool) -> Option<Self> {
        let whole = bounded && word.chars().next().is_some_and(words::lettered);
        let finds = RegexSearch::new(&format!("(?i){}", written(word, READ))).ok()?;
        let said = if whole {
            format!(r"\<{}\>", written(word, VIMS))
        } else {
            written(word, VIMS)
        };
        Some(Self {
            said,
            back,
            finds,
            whole,
            word: Some(word.to_owned()),
            picked: None,
        })
    }

    /// What was selected, sought as `*` seeks it while he selects, or
    /// as `#` does when `back`: wherever it is, and whatever its case
    /// until it holds a capital. It's said as Vim says the pattern it
    /// keeps for one; none where the search can't read it.
    pub fn picked(text: &str, back: bool) -> Option<Self> {
        let finds = RegexSearch::new(&written(text, READ)).ok()?;
        Some(Self {
            said: format!("{VERBATIM}{}", written(text, r"\")),
            back,
            finds,
            whole: false,
            word: None,
            picked: Some(text.to_owned()),
        })
    }

    /// The same pattern sought the same way, for another screen.
    pub(super) fn anew(&self) -> Option<Self> {
        match (&self.word, &self.picked) {
            (Some(word), _) => Self::worded(word, self.back, self.whole),
            (_, Some(text)) => Self::picked(text, self.back),
            _ => Self::new(&self.said, self.back),
        }
    }
}

impl Seeking {
    /// The pattern kept, as his editor would write it: what the
    /// search line's history is told a key sought.
    pub fn said(&self) -> Option<&str> {
        self.kept.as_ref().map(|kept| kept.said.as_str())
    }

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
        self.under(screen, Sought::word, back, times)
    }

    /// Seeks the word under the cursor as Vim's `g*` does, or its
    /// `g#` when `back`: as [`Self::word`] seeks it, but wherever it
    /// is, inside a longer word too.
    pub fn part<T: EventListener>(
        &mut self,
        screen: &mut Term<T>,
        back: bool,
        times: u32,
    ) -> Found {
        self.under(screen, Sought::part, back, times)
    }

    /// Seeks the word under the cursor as `sought` makes a pattern of
    /// it, from the word's first square.
    fn under<T: EventListener>(
        &mut self,
        screen: &mut Term<T>,
        sought: fn(&str, bool) -> Option<Sought>,
        back: bool,
        times: u32,
    ) -> Found {
        let stood = screen.vi_mode_cursor.point;
        let Some((start, word)) = words::under(screen, stood) else {
            return Found::Wordless;
        };
        let Some(sought) = sought(&word, back) else {
            return Found::Unread(word);
        };
        self.kept = Some(sought);
        self.on(screen, start, false, times)
    }

    /// Seeks what's selected as Vim's `*` does while it selects, or
    /// its `#` when `back`: `times` matches on from the cursor, or
    /// back from the selection's `first` square, so what's selected
    /// is never the match it lands on, and the text is kept as the
    /// pattern. Whole lines are selected with their end, which is no
    /// part of what's sought. With nothing selected, or more than one
    /// line, the pattern kept before stays and the cursor where it
    /// stood.
    pub fn picked<T: EventListener>(
        &mut self,
        screen: &mut Term<T>,
        (text, first): (&str, Point),
        back: bool,
        times: u32,
    ) -> Found {
        let text = text.strip_suffix('\n').unwrap_or(text);
        if text.is_empty() {
            return Found::Wordless;
        }
        if text.contains('\n') {
            return Found::Lines;
        }
        let Some(sought) = Sought::picked(text, back) else {
            return Found::Unread(text.to_owned());
        };
        self.kept = Some(sought);
        let from = if back {
            first
        } else {
            screen.vi_mode_cursor.point
        };
        self.on(screen, from, false, times)
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::index::{Column, Line, Point};

    use super::super::{End, Place};
    use super::*;
    use crate::modes::Span;
    use crate::select;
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
    fn a_word_as_star_writes_it_is_sought_whole_from_the_search_line_too() {
        let screen = screen("gates gate Gate agate");
        let lands = |said: &str, times| {
            let mut sought = Sought::new(said, false).expect("a pattern");
            let found = super::super::next(&screen, &mut sought, at(0, 0), false, times);
            found.expect("a match").0.start().column.0
        };
        // As `*` writes the word it sought and the line recalls it.
        let whole = r"\<gate\>";
        assert_eq!(Sought::new(whole, false).expect("a pattern").said, whole);
        assert_eq!(
            [lands(whole, 1), lands(whole, 2), lands(whole, 3)],
            [6, 11, 6]
        );
        // With a capital it's matched by its case, as one he typed.
        let capital = r"\<Gate\>";
        assert_eq!([lands(capital, 1), lands(capital, 2)], [11, 11]);
        // The marks about nothing are no pattern, nor is one alone.
        for said in [r"\<\>", r"\<gate", r"gate\>"] {
            assert!(Sought::new(said, false).is_none(), "{said} was read");
        }
    }

    #[test]
    fn what_star_writes_of_a_selection_is_sought_letter_for_letter_from_the_search_line() {
        let screen = screen("xzy x.y c\\d a/b x.y\r\nGate gate");
        let lands = |said: &str, times| {
            let mut sought = Sought::new(said, false).expect("a pattern");
            let found = super::super::next(&screen, &mut sought, at(0, 0), false, times);
            let start = *found.expect("a match").0.start();
            (start.line.0, start.column.0)
        };
        // As Neovim 0.12.6 keeps what `*` sought while he selected:
        // a dot is a dot, so xzy is passed, and a slash is bare.
        assert_eq!([lands(r"\Vx.y", 1), lands(r"\Vx.y", 2)], [(0, 4), (0, 16)]);
        assert_eq!(lands(r"\Va/b", 1), (0, 12));
        // A backslash selected is written twice and sought once.
        let slashed = Sought::picked(r"c\d", false).expect("a pattern").said;
        assert_eq!(slashed, r"\Vc\\d");
        assert_eq!(lands(&slashed, 1), (0, 8));
        // Whatever its case until it holds a capital, the mark's
        // own letter aside.
        assert_eq!([lands(r"\Vgate", 1), lands(r"\Vgate", 2)], [(1, 0), (1, 5)]);
        assert_eq!([lands(r"\VGate", 1), lands(r"\VGate", 2)], [(1, 0), (1, 0)]);
        // Vim's other forms after the mark aren't the screen's
        // search's to read, nor is the mark before nothing.
        for said in [r"\V", r"\Vx\.y", r"\V\<gate\>", r"\Vgate\"] {
            assert!(Sought::new(said, false).is_none(), "{said} was read");
        }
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

    /// Where the same Neovim's `g*` and `g#` left its cursor over
    /// that buffer, and the pattern it kept: the key, the count before
    /// it, the line and column it was pressed on, the two it came to
    /// and the pattern, lines and columns from none.
    const PARTS: &str = include_str!("word.neovim.txt");

    #[test]
    fn g_star_and_g_hash_go_to_the_word_wherever_it_is_as_neovim_s_do() {
        let differs = |ask: &&str| {
            let said: Vec<&str> = ask.split(' ').collect();
            let number = |at: usize| said[at].parse::<usize>().expect("a number");
            let mut screen = screen(ASKED);
            let line = i32::try_from(number(2)).expect("a line");
            screen.vi_mode_cursor.point = at(line, number(3));
            let mut seeking = Seeking::default();
            let times = u32::try_from(number(1)).expect("a count");
            seeking.part(&mut screen, said[0] == "g#", times);
            let stands = screen.vi_mode_cursor.point;
            let came = (usize::try_from(stands.line.0).ok(), stands.column.0);
            let kept = seeking.kept.map(|kept| kept.said).unwrap_or_default();
            (came, kept.as_str()) != ((Some(number(4)), number(5)), said[6])
        };
        let differ: Vec<&str> = PARTS.lines().filter(differs).collect();
        assert!(differ.is_empty(), "Neovim's went elsewhere: {differ:?}");
        assert_eq!(PARTS.lines().count(), 136, "asks are missing");
    }

    #[test]
    fn a_word_sought_wherever_it_is_is_kept_so_for_n_and_for_another_screen() {
        let mut first = screen("gate gates");
        first.vi_mode_cursor.point = at(0, 0);
        let mut seeking = Seeking::default();
        assert_eq!(seeking.part(&mut first, false, 1), Found::At(None));
        assert_eq!(first.vi_mode_cursor.point, at(0, 5));
        // Each part of a longer word is lit, and n goes on to them.
        assert_eq!(seeking.lights(&first, 0).len(), 2, "a part wasn't lit");
        let round = Found::At(Some(End::Bottom));
        assert_eq!(seeking.again(&mut first, false, 1), round);
        // Another cell's screen takes the pattern up as it was
        // sought, where the whole word's passes every part.
        let mut parts = screen("x\r\ngates agate");
        let mut carried = seeking.carried();
        assert_eq!(carried.again(&mut parts, false, 1), Found::At(None));
        assert_eq!(parts.vi_mode_cursor.point, at(1, 0));
        assert_eq!(carried.again(&mut parts, false, 1), Found::At(None));
        assert_eq!(parts.vi_mode_cursor.point, at(1, 7));
        // With no word to seek it says so, as the whole word's does.
        let mut blank = screen("a\r\n\r\n");
        blank.vi_mode_cursor.point = at(1, 0);
        assert_eq!(seeking.part(&mut blank, true, 1), Found::Wordless);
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

    /// What Neovim's buffer held when it was asked where `*` and `#`
    /// go from a selection, with `ignorecase` and `smartcase` set.
    const SELECTED: &str = "foo bar foo.bar Foo\r\n  --foo food foo_bar\r\n... ---\r\nx foo\r\n\
                            aaaa b\\c b\\c\r\nx foo";

    /// How `*` came out for a cursor that selected from one square to
    /// another, or `#` when `back`: what was found, where the cursor
    /// was left, and the pattern kept as it's said.
    fn picked(
        span: Span,
        ends: ((i32, usize), (i32, usize)),
        back: bool,
        times: u32,
    ) -> (Found, (i32, usize), String) {
        picked_on(SELECTED, span, ends, (back, times))
    }

    /// The same on a screen that was written `said`.
    fn picked_on(
        said: &str,
        span: Span,
        (from, to): ((i32, usize), (i32, usize)),
        (back, times): (bool, u32),
    ) -> (Found, (i32, usize), String) {
        let mut screen = screen(said);
        screen.vi_mode_cursor.point = at(from.0, from.1);
        select::begin(&mut screen, span);
        screen.vi_mode_cursor.point = at(to.0, to.1);
        select::follow(&mut screen);
        let text = screen.selection_to_string().unwrap_or_default();
        let first = select::first(&screen).expect("something is selected");
        let mut seeking = Seeking::default();
        let found = seeking.picked(&mut screen, (&text, first), back, times);
        let stands = screen.vi_mode_cursor.point;
        let said = seeking.kept.map(|kept| kept.said).unwrap_or_default();
        (found, (stands.line.0, stands.column.0), said)
    }

    /// A match the cursor was left on, the end gone round to reach it,
    /// and the pattern kept.
    fn left(round: Option<End>, on: (i32, usize), said: &str) -> (Found, (i32, usize), String) {
        (Found::At(round), on, said.to_owned())
    }

    #[test]
    fn star_over_a_selection_seeks_what_it_holds_on_from_the_cursor_as_neovim_s_does() {
        let on = |ends, times| picked(Span::Letters, ends, false, times);
        // From either end of it, the next that isn't it; a count goes
        // that many on, to a capital and into a longer word.
        assert_eq!(on(((0, 0), (0, 2)), 1), left(None, (0, 8), r"\Vfoo"));
        assert_eq!(on(((0, 2), (0, 0)), 1), left(None, (0, 8), r"\Vfoo"));
        assert_eq!(on(((0, 0), (0, 2)), 2), left(None, (0, 16), r"\Vfoo"));
        assert_eq!(on(((0, 0), (0, 2)), 4), left(None, (1, 8), r"\Vfoo"));
        // With a capital it's sought as written, and round to itself.
        let round = Some(End::Bottom);
        assert_eq!(on(((0, 16), (0, 18)), 1), left(round, (0, 16), r"\VFoo"));
        // A mark is sought as itself, a backslash written twice.
        assert_eq!(on(((0, 8), (0, 14)), 1), left(round, (0, 8), r"\Vfoo.bar"));
        assert_eq!(on(((2, 0), (2, 2)), 1), left(round, (2, 0), r"\V..."));
        assert_eq!(on(((4, 5), (4, 7)), 1), left(None, (4, 9), r"\Vb\\c"));
        // Blanks are sought with the rest.
        assert_eq!(on(((0, 3), (0, 3)), 1), left(None, (0, 7), r"\V "));
        assert_eq!(on(((0, 3), (0, 4)), 1), left(None, (4, 4), r"\V b"));
        assert_eq!(on(((0, 0), (0, 6)), 1), left(round, (0, 0), r"\Vfoo bar"));
        assert_eq!(on(((4, 0), (4, 1)), 1), left(None, (4, 2), r"\Vaa"));
        // It's on from the cursor and not from where what's selected
        // starts: a match the cursor's square begins is passed.
        let within = |ends| picked_on("baaaa\r\nx", Span::Letters, ends, (false, 1));
        assert_eq!(within(((0, 2), (0, 3))), left(round, (0, 1), r"\Vaa"));
        assert_eq!(within(((0, 3), (0, 2))), left(None, (0, 3), r"\Vaa"));
        // To the row's last square it's the line's text without its
        // end.
        assert_eq!(
            on(((0, 0), (0, 19)), 1),
            left(round, (0, 0), r"\Vfoo bar foo.bar Foo")
        );
    }

    #[test]
    fn hash_over_a_selection_seeks_back_from_its_start_as_neovim_s_does() {
        let back = |ends, times| picked(Span::Letters, ends, true, times);
        // From either end of it, the one before it.
        assert_eq!(back(((0, 8), (0, 10)), 1), left(None, (0, 0), r"\Vfoo"));
        assert_eq!(back(((0, 10), (0, 8)), 1), left(None, (0, 0), r"\Vfoo"));
        let round = Some(End::Top);
        assert_eq!(back(((0, 8), (0, 10)), 2), left(round, (5, 2), r"\Vfoo"));
        assert_eq!(back(((0, 0), (0, 2)), 1), left(round, (5, 2), r"\Vfoo"));
        assert_eq!(back(((0, 16), (0, 18)), 1), left(round, (0, 16), r"\VFoo"));
        assert_eq!(back(((2, 4), (2, 6)), 1), left(round, (2, 4), r"\V---"));
    }

    #[test]
    fn a_line_selected_whole_is_sought_as_its_text_and_more_than_one_line_isn_t() {
        let lines = |ends, back| picked(Span::Lines, ends, back, 1);
        assert_eq!(
            lines(((3, 0), (3, 0)), false),
            left(None, (5, 0), r"\Vx foo")
        );
        assert_eq!(
            lines(((3, 2), (3, 2)), false),
            left(None, (5, 0), r"\Vx foo")
        );
        assert_eq!(
            lines(((3, 2), (3, 2)), true),
            left(Some(End::Top), (5, 0), r"\Vx foo")
        );
        assert_eq!(
            lines(((5, 2), (5, 2)), true),
            left(None, (3, 0), r"\Vx foo")
        );
        // The screen's search stops at a line's end: nothing is
        // sought, and the cursor stays.
        let none = String::new();
        assert_eq!(
            lines(((0, 0), (1, 0)), false),
            (Found::Lines, (1, 0), none.clone())
        );
        assert_eq!(
            picked(Span::Letters, ((0, 4), (1, 3)), true, 1),
            (Found::Lines, (1, 3), none)
        );
    }

    #[test]
    fn with_nothing_selected_nothing_is_sought_and_what_was_is_carried_as_it_was_sought() {
        let mut first = screen("foo.bar fooxbar\r\n\r\nfoo.bar");
        let mut seeking = Seeking::default();
        // An empty line, by letters or whole, holds nothing to seek.
        for text in ["", "\n"] {
            let found = seeking.picked(&mut first, (text, at(1, 0)), false, 1);
            assert_eq!(found, Found::Wordless, "{text:?}");
        }
        assert_eq!(seeking.again(&mut first, false, 1), Found::Unsought);
        first.vi_mode_cursor.point = at(0, 6);
        let found = seeking.picked(&mut first, ("foo.bar", at(0, 0)), false, 1);
        assert_eq!(found, Found::At(None));
        assert_eq!(first.vi_mode_cursor.point, at(2, 0));
        assert_eq!(seeking.place(&first), Some(Place { nth: 2, of: 2 }));
        // Another cell's screen takes it up with its marks sought as
        // themselves still.
        let mut other = screen("x fooxbar\r\nfoo.bar");
        let mut carried = seeking.carried();
        assert_eq!(carried.again(&mut other, false, 1), Found::At(None));
        assert_eq!(other.vi_mode_cursor.point, at(1, 0));
    }
}
