//! Selecting on the cell's screen, as Vim's visual mode selects in a
//! buffer: `v` from the cursor by letters and `V` by whole lines, the
//! keys that move Normal's cursor then moving the selection's end, the
//! same key again or Escape ending it, the other changing its kind,
//! `o` taking the cursor to its other end, which the keys then move,
//! and `y` copying what it holds to his clipboard, lit a moment longer
//! as his editor lights what it yanked, `Y` the lines it holds, whole,
//! whatever its kind. A selection is Normal's: it's
//! gone once the keys go anywhere else, a search of the screen aside,
//! which takes its end to what's found as Vim's does. `*` and `#` end
//! it and seek what it held, as his editor's two do there. And `iw`
//! and `aw` take the word under the cursor, `iW` and `aW` the one
//! between blanks, a count before them that many, as Vim's objects
//! do while it selects (objects.rs); `i(` and `a(` and their kin
//! take the brackets round it, and `i"` and `a"` and theirs the
//! quotes.

use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Mode, Modes, Seek, named, not_here, parts};
use crate::keys;
use crate::language;
use crate::words::Word;

/// What the line says of a selection the screen ended.
const CHANGED: &str = "the screen changed under what was selected";

/// How long that word has stood, from the frame that first drew
/// it, before he can have seen it: chosen, not measured.
const UNSEEN: Duration = Duration::from_millis(500);

/// What a selection takes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    /// Every square from where it began to the cursor: `v`.
    Letters,
    /// Every line from where it began to the cursor's, whole: `V`.
    Lines,
}

/// One of Vim's objects, taken into a selection: what's under the
/// cursor as `i` takes it, or as `a` does `around` it, a word with
/// the blanks beside it and a block with its brackets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Object {
    pub around: bool,
    pub of: Of,
}

/// What an object is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// A word, `W`'s after a capital.
    Word(Word),
    /// What stands between a bracket that opens and the one that
    /// closes it.
    Block(char, char),
    /// What one line holds between two of a quote.
    Quote(char),
    /// The lines that hold something between two that hold nothing.
    Paragraph,
}

impl Of {
    /// What the key after an `i` or an `a` names, as Vim names it:
    /// a block by either of its brackets, `b` a round one and `B` a
    /// curly. None for a key that names no object here.
    pub(crate) fn named(key: char) -> Option<Self> {
        Some(match key {
            'w' => Self::Word(Word::Small),
            'W' => Self::Word(Word::Big),
            '(' | ')' | 'b' => Self::Block('(', ')'),
            '[' | ']' => Self::Block('[', ']'),
            '{' | '}' | 'B' => Self::Block('{', '}'),
            '<' | '>' => Self::Block('<', '>'),
            '"' | '\'' | '`' => Self::Quote(key),
            'p' => Self::Paragraph,
            _ => return None,
        })
    }
}

/// The keys an object begins with, which wait for the one that names
/// it.
const OBJECT: [char; 2] = ['i', 'a'];

impl Span {
    /// The kind a key begins, where it's one of the two that do.
    pub(super) fn begun_by(key: &KeyEvent) -> Option<Self> {
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        match key.code {
            KeyCode::Char('v') if plain => Some(Self::Letters),
            KeyCode::Char('V') if plain => Some(Self::Lines),
            _ => None,
        }
    }
}

impl Modes {
    /// The kind of selection standing, while one does.
    pub fn selects(&self) -> Option<Span> {
        self.selects
    }

    /// Whether what was just copied is lit still, as his editor lights
    /// what it yanked for a moment after.
    pub fn flashes(&self) -> bool {
        self.flash.is_some()
    }

    /// Hears that the screen holds the selection no more: the cell
    /// drew over it or the window changed size, so nothing stands to copy, and the
    /// line says why the selection went with no key of his.
    pub fn unselected(&mut self) {
        if self.selects.take().is_some() {
            self.note = Some(parts(&[CHANGED]));
        }
    }

    /// Lets the line's note go at a key of his in Normal, and says
    /// whether it was the word that the screen ended his selection
    /// which no frame has shown him for [`UNSEEN`] by `now`: the
    /// key was pressed for the selection, not for what it does
    /// with none.
    pub(super) fn lets_the_note_go(&mut self, now: Instant) -> bool {
        let note = self.note.take();
        let seen = |(drawn, first): &(Vec<String>, Instant)| {
            note.as_ref() == Some(drawn) && now.saturating_duration_since(*first) > UNSEEN
        };
        let went = note.as_deref().is_some_and(|note| note == [CHANGED]);
        went && !self.read.as_ref().is_some_and(seen)
    }

    /// Spends a key that begins typing, pressed for a selection he
    /// hasn't seen go: `o` for its other end, `i` for an object,
    /// Return. What it would type into is a session, where a key
    /// meant for the window is not his to take back. The line
    /// says again why the selection went.
    pub(super) fn spent_on_what_went(&mut self) -> Vec<Does> {
        self.note = Some(parts(&[CHANGED]));
        vec![]
    }

    /// Hears that the screen holds again what was last selected, and
    /// the kind it is: a selection stands from then, as his editor's
    /// does after `gv`, whether one stood or none.
    pub fn selected_again(&mut self, span: Span) {
        self.selects = Some(span);
    }

    /// Hears that the screen took an object into the selection, and
    /// the kind it then is: by letters whatever it was, as Vim's is,
    /// or by lines for a paragraph. One the screen held nothing of
    /// leaves it the kind it was.
    pub fn took_an_object(&mut self, span: Span) {
        if self.selects.is_some() {
            self.selects = Some(span);
        }
    }

    /// Ends the selection as a mode it can't outlive begins, and puts
    /// out what a copy left lit once its moment has passed by `now`.
    pub(super) fn selected_on(&mut self, now: Option<Instant>) {
        if !matches!(self.mode, Mode::Normal | Mode::Search { .. }) {
            self.selects = None;
        }
        if let Some(now) = now {
            self.flash = self.flash.filter(|until| now < *until);
        }
    }

    /// A key while a selection stands. The keys that end it, change
    /// its kind, go to its other end or copy it are its own; `i` and
    /// `a` begin an object as they do in Vim's visual mode and never
    /// hand the cell the keys, a count typed before one kept for it;
    /// Return, which would give the cell the keys too, is refused;
    /// and every other key is normal's, the cursor it moves taking
    /// the selection's end with it. `I` and `A` are normal's so, and
    /// give the cell the keys, which ends the selection, as his
    /// editor's end one and type (Neovim 0.12.6, `vlIX` and `VAX`).
    pub(super) fn selecting(&mut self, key: &KeyEvent, now: Instant, span: Span) -> Vec<Does> {
        // A key waiting for its second, the leader among them, is
        // finished as normal finishes it.
        if self.pair.is_some() {
            return self.normal(key, now);
        }
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let control = key.modifiers == KeyModifiers::CONTROL;
        let begun = Span::begun_by(key);
        let ends = key.code == KeyCode::Esc || begun == Some(span);
        let does = match key.code {
            _ if ends => {
                self.selects = None;
                vec![]
            }
            _ if begun.is_some() => {
                self.selects = begun;
                begun.map(Does::Select).into_iter().collect()
            }
            KeyCode::Char('y') if plain => self.yanks(now),
            KeyCode::Char('c') if control => self.yanks(now),
            // His editor's Y copies the lines it selects, whole.
            KeyCode::Char('Y') if plain => {
                let lines = Does::Select(Span::Lines);
                [vec![lines], self.yanks(now)].concat()
            }
            // Vim's own takes no count either: one typed is spent.
            KeyCode::Char('o') if plain => vec![Does::OtherEnd],
            // What's selected is sought and no word, and the
            // selection ends, as his editor's two do while it selects.
            KeyCode::Char(way @ ('*' | '#')) if plain => {
                self.selects = None;
                let (back, times) = (way == '#', self.count.unwrap_or(1));
                vec![Does::Seek(Seek::Picked { back, times })]
            }
            KeyCode::Char(way) if plain && OBJECT.contains(&way) => {
                let count = self.count.take();
                self.waits_on(way, count, now);
                return vec![];
            }
            KeyCode::Enter if plain => {
                self.note = Some(not_here(&named(key)));
                // A count typed before it is spent with it.
                self.count = None;
                return vec![];
            }
            _ => return self.normal(key, now),
        };
        self.note = None;
        self.count = None;
        does
    }

    /// The key after an object's `i` or `a`, which only a selection
    /// takes: `w` or `W` takes Vim's word under the cursor, that many
    /// with a count, a bracket the block round it, a quote what its
    /// line holds between two and `p` the paragraph it's in. Any
    /// other key is spent with the
    /// first and said not to be here, Escape aside, and so is an
    /// object's once the screen changed under what was selected.
    /// None where no object waits, or the key is the chord to the
    /// next cell that needs him, which goes there from a pair half
    /// pressed too.
    pub(super) fn object(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        count: Option<u32>,
    ) -> Option<Vec<Does>> {
        let way = first.filter(|way| OBJECT.contains(way) && !keys::asks_next(key))?;
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let of = match key.code {
            KeyCode::Char(names) => Of::named(names),
            _ => None,
        };
        let Some(of) = of.filter(|_| plain && self.selects.is_some()) else {
            self.spends(way, key.code, &named(key));
            return Some(vec![]);
        };
        let around = way == 'a';
        let object = Object { around, of };
        Some(vec![Does::Object(object, count.unwrap_or(1))])
    }

    /// Copies what's selected and ends the selection, which stays lit
    /// for as long as his editor lights what it yanked.
    fn yanks(&mut self, now: Instant) -> Vec<Does> {
        self.selects = None;
        self.flash = Some(now + language::yank_flash());
        vec![Does::Yank]
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use alacritty_terminal::term::TermMode;
    use crossterm::event::Event;

    use super::super::tests::{letter, normal, noted, pi};
    use super::super::{Motion, Move, Seek, Step};
    use super::*;
    use crate::pressed::{ALT, CONTROL, NONE, key, pressed};

    #[test]
    fn v_and_capital_v_begin_a_selection_the_same_key_ends_and_the_other_changes() {
        let mut modes = normal();
        assert_eq!(modes.selects(), None);
        assert_eq!(
            pressed(&mut modes, &[letter('v')]),
            [Does::Select(Span::Letters)]
        );
        assert_eq!(modes.selects(), Some(Span::Letters));
        assert_eq!(modes.mode, Mode::Normal);
        // The other key makes it the other kind, and back.
        assert_eq!(
            pressed(&mut modes, &[letter('V')]),
            [Does::Select(Span::Lines)]
        );
        assert_eq!(modes.selects(), Some(Span::Lines));
        assert_eq!(
            pressed(&mut modes, &[letter('v')]),
            [Does::Select(Span::Letters)]
        );
        // The same key ends it, and so does Escape, each asking the
        // screen nothing: the window puts out what no mode holds.
        assert_eq!(pressed(&mut modes, &[letter('v')]), []);
        assert_eq!(modes.selects(), None);
        pressed(&mut modes, &[letter('V')]);
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
        assert_eq!(modes.selects(), None);
        assert_eq!(modes.mode, Mode::Normal, "Escape left normal");
        assert_eq!(modes.note, None);
    }

    #[test]
    fn the_keys_that_move_normal_s_cursor_move_it_under_a_selection_too() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        let moved = pressed(&mut modes, &[letter('3'), letter('j'), letter('w')]);
        assert_eq!(
            moved,
            [Does::Go(Motion::Down, 3), Does::Go(Motion::WordOn, 1)]
        );
        assert_eq!(modes.selects(), Some(Span::Letters), "a motion ended it");
        // A pair's second key is normal's to finish, Escape included.
        pressed(&mut modes, &[letter('g')]);
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
        assert_eq!(modes.selects(), Some(Span::Letters), "Escape ended both");
        pressed(&mut modes, &[letter('g'), letter('g')]);
        assert_eq!(modes.selects(), Some(Span::Letters));
        // A search of the screen goes on with it, kept or given up.
        for ends in [KeyCode::Enter, KeyCode::Esc] {
            let sought = [letter('/'), letter('a'), key(ends, NONE)];
            let did = pressed(&mut modes, &sought);
            assert!(
                matches!(
                    did.last(),
                    Some(Does::Seek(Seek::Keeps { .. } | Seek::Drops))
                ),
                "{did:?}"
            );
            assert_eq!(modes.selects(), Some(Span::Letters), "{ends:?}");
        }
    }

    #[test]
    fn capital_y_copies_the_lines_selected_whole_whatever_the_selection_s_kind() {
        for begins in ['v', 'V'] {
            let mut modes = normal();
            pressed(&mut modes, &[letter(begins), letter('l')]);
            assert_eq!(
                pressed(&mut modes, &[letter('Y')]),
                [Does::Select(Span::Lines), Does::Yank],
                "Y after {begins}"
            );
            assert_eq!(modes.selects(), None, "the selection outlived its copy");
            assert!(modes.flashes(), "what Y copied isn't lit");
        }
    }

    #[test]
    fn y_and_ctrl_c_copy_what_s_selected_which_stays_lit_for_the_language_s_moment() {
        for copies in [letter('y'), key(KeyCode::Char('c'), CONTROL)] {
            let mut modes = normal();
            pressed(&mut modes, &[letter('V'), letter('j')]);
            let now = Instant::now();
            assert_eq!(modes.take(&copies, pi(), now), [Does::Yank]);
            assert_eq!(modes.selects(), None, "the selection outlived its copy");
            assert!(modes.flashes(), "what was copied went dark at once");
            let until = now + language::yank_flash();
            assert_eq!(modes.wakes(), Some(until));
            let short = language::yank_flash().saturating_sub(Duration::from_millis(1));
            modes.woke(now + short);
            assert!(modes.flashes(), "it went dark early");
            modes.woke(until);
            assert!(!modes.flashes(), "it stayed lit past its moment");
            assert_eq!(modes.wakes(), None);
        }
        // Any key puts it out sooner, and does what it does.
        let mut modes = normal();
        pressed(&mut modes, &[letter('v'), letter('y')]);
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Go(Motion::Down, 1)]
        );
        assert!(!modes.flashes(), "a key left it lit");
    }

    #[test]
    fn g_v_asks_for_the_last_selection_again_with_one_standing_or_none() {
        let again = [letter('g'), letter('v')];
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &again), [Does::Reselect]);
        assert_eq!(noted(&modes), [] as [&str; 0], "a note over g v");
        // A selection stands once the screen says it holds one again,
        // of the kind that one is.
        assert_eq!(modes.selects(), None, "before the screen held one");
        modes.selected_again(Span::Lines);
        assert_eq!(modes.selects(), Some(Span::Lines));
        // Over one standing the pair asks the same, and the kind is
        // the one the screen then says.
        assert_eq!(pressed(&mut modes, &again), [Does::Reselect]);
        modes.selected_again(Span::Letters);
        assert_eq!(modes.selects(), Some(Span::Letters));
        // A count before the pair is spent with it, as Vim's takes none.
        let counted = [letter('3'), letter('g'), letter('v'), letter('j')];
        assert_eq!(
            pressed(&mut modes, &counted),
            [Does::Reselect, Does::Go(Motion::Down, 1)]
        );
        // Only the plain letter makes the pair.
        let other = [letter('g'), key(KeyCode::Char('v'), CONTROL)];
        assert_eq!(pressed(&mut modes, &other), []);
        assert_eq!(noted(&modes)[0], "g Ctrl+v not here");
    }

    #[test]
    fn o_takes_the_cursor_to_the_selection_s_other_end_and_only_while_selecting() {
        for begins in ['v', 'V'] {
            let mut modes = normal();
            pressed(&mut modes, &[letter(begins), letter('K')]);
            assert_eq!(
                pressed(&mut modes, &[letter('o')]),
                [Does::OtherEnd],
                "{begins}"
            );
            assert_eq!(noted(&modes), [] as [&str; 0], "a note stayed over o");
            assert!(modes.selects().is_some(), "o ended what {begins} began");
            // A count before it is spent with it, as Vim's takes none.
            assert_eq!(
                pressed(&mut modes, &[letter('3'), letter('o'), letter('j')]),
                [Does::OtherEnd, Does::Go(Motion::Down, 1)],
                "{begins} counted"
            );
        }
        // With nothing selected the key is normal's own, as it was.
        let mut modes = normal();
        let plain = pressed(&mut modes, &[letter('o')]);
        assert!(!plain.contains(&Does::OtherEnd), "o with no selection");
    }

    /// What taking a word into the selection asks of the window.
    fn took(around: bool, word: Word, times: u32) -> Does {
        let of = Of::Word(word);
        Does::Object(Object { around, of }, times)
    }

    #[test]
    fn a_bracket_or_a_quote_after_i_or_a_names_its_object_by_either_end() {
        let round = Of::Block('(', ')');
        let curly = Of::Block('{', '}');
        let named = [
            ("()b", round),
            ("[]", Of::Block('[', ']')),
            ("{}B", curly),
            ("<>", Of::Block('<', '>')),
            ("\"", Of::Quote('"')),
            ("'", Of::Quote('\'')),
            ("`", Of::Quote('`')),
        ];
        for (way, around) in [('i', false), ('a', true)] {
            for (keys, of) in named {
                for names in keys.chars() {
                    let mut modes = normal();
                    pressed(&mut modes, &[letter('V'), letter('2')]);
                    assert_eq!(
                        pressed(&mut modes, &[letter(way), letter(names)]),
                        [Does::Object(Object { around, of }, 2)],
                        "{way}{names}"
                    );
                    assert_eq!(modes.note, None, "{way}{names} is said still");
                    // It's by lines until the screen says it took one.
                    assert_eq!(modes.selects(), Some(Span::Lines), "{way}{names}");
                    modes.took_an_object(Span::Letters);
                    assert_eq!(modes.selects(), Some(Span::Letters), "{way}{names}");
                }
            }
        }
        // With nothing selected none is taken, and nothing begins.
        let mut modes = normal();
        modes.took_an_object(Span::Letters);
        assert_eq!(modes.selects(), None, "an object began a selection");
    }

    #[test]
    fn p_after_i_or_a_names_a_paragraph_and_the_selection_is_by_lines_once_one_is_taken() {
        for (way, around) in [('i', false), ('a', true)] {
            let mut modes = normal();
            pressed(&mut modes, &[letter('v'), letter('3')]);
            let of = Of::Paragraph;
            assert_eq!(
                pressed(&mut modes, &[letter(way), letter('p')]),
                [Does::Object(Object { around, of }, 3)],
                "{way}p"
            );
            assert_eq!(modes.note, None, "{way}p is said still");
            // It's by letters until the screen says what it took.
            assert_eq!(modes.selects(), Some(Span::Letters), "{way}p");
            modes.took_an_object(Span::Lines);
            assert_eq!(modes.selects(), Some(Span::Lines), "{way}p");
        }
    }

    #[test]
    fn i_and_a_wait_for_an_object_s_key_and_take_a_word_into_the_selection() {
        for (way, around) in [('i', false), ('a', true)] {
            for (names, word) in [('w', Word::Small), ('W', Word::Big)] {
                let mut modes = normal();
                pressed(&mut modes, &[letter('v')]);
                assert_eq!(pressed(&mut modes, &[letter(way)]), [], "{way} alone");
                // Nothing is said of the key waiting, as his editor
                // says nothing of one, and the keys are the window's
                // still: it types nothing.
                assert_eq!(noted(&modes), [""; 0], "{way} was said while it waits");
                assert_eq!(modes.mode, Mode::Normal, "{way} gave the keys up");
                assert_eq!(
                    pressed(&mut modes, &[letter(names)]),
                    [took(around, word, 1)],
                    "{way}{names}"
                );
                assert_eq!(modes.selects(), Some(Span::Letters), "{way}{names}");
                assert_eq!(modes.note, None, "{way}{names} is said still");
            }
        }
    }

    #[test]
    fn a_count_before_an_object_takes_that_many_and_by_lines_it_becomes_by_letters() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('V')]);
        assert_eq!(pressed(&mut modes, &[letter('3'), letter('a')]), []);
        assert_eq!(noted(&modes), [""; 0], "3 a was said while it waits");
        assert_eq!(
            pressed(&mut modes, &[letter('w')]),
            [took(true, Word::Small, 3)]
        );
        // It's by letters once the screen says it took the words.
        assert_eq!(modes.selects(), Some(Span::Lines), "it changed unasked");
        modes.took_an_object(Span::Letters);
        assert_eq!(modes.selects(), Some(Span::Letters), "it's by lines still");
        // The count went with the object.
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Go(Motion::Down, 1)]
        );
    }

    #[test]
    fn a_key_that_names_no_object_is_spent_with_the_first_and_the_selection_stands() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        // A figure there is no count either: Vim's `vi3w` takes
        // nothing, since a count goes before the i.
        for (second, said) in [
            (letter('s'), "i s"),
            (letter('3'), "i 3"),
            (letter('i'), "i i"),
            (key(KeyCode::Char('w'), CONTROL), "i Ctrl+w"),
            (key(KeyCode::Enter, NONE), "i Return"),
        ] {
            let typed = [letter('2'), letter('i'), second];
            assert_eq!(pressed(&mut modes, &typed), [], "{said}");
            assert_eq!(noted(&modes), [&format!("{said} not here")], "{said}");
            assert_eq!(modes.mode, Mode::Normal, "{said} left normal");
            assert_eq!(modes.selects(), Some(Span::Letters), "{said} ended it");
        }
        // The count typed before it was spent with it.
        assert_eq!(
            pressed(&mut modes, &[letter('w')]),
            [Does::Go(Motion::WordOn, 1)]
        );
        // Escape gives the wait up and says nothing, the selection
        // left standing as Vim leaves its own.
        let escape = key(KeyCode::Esc, NONE);
        assert_eq!(pressed(&mut modes, &[letter('a'), escape]), []);
        assert_eq!(modes.note, None, "Escape after a is said not to be here");
        assert_eq!(modes.selects(), Some(Span::Letters), "Escape after a");
        // And once the screen changed under what was selected there's
        // nothing to take a word into, and the cell is typed nothing.
        pressed(&mut modes, &[letter('i')]);
        modes.unselected();
        assert_eq!(pressed(&mut modes, &[letter('w')]), []);
        assert_eq!(noted(&modes), ["i w not here"], "with nothing selected");
        assert_eq!(modes.mode, Mode::Normal, "the w went to the cell");
    }

    /// `o` and `O` open a line and type on it in his editor, and
    /// the one line a cell has to type on is its prompt: he went
    /// to type by `o`, was told the text can't be changed, and
    /// typed a second later (his journal of 2026-12-14).
    #[test]
    fn the_keys_that_open_a_line_to_type_on_give_the_cell_the_keys() {
        let gave = [Does::Scroll(Move::Bottom)];
        for opens in ["o", "O", "3o"] {
            let mut modes = normal();
            let keys: Vec<Event> = opens.chars().map(letter).collect();
            assert_eq!(pressed(&mut modes, &keys), gave, "{opens} from Normal");
            assert_eq!(modes.mode, Mode::Cell, "{opens} kept the keys");
            assert_eq!(modes.note, None, "{opens} said something");
            let sent = pressed(&mut modes, &[letter('x')]);
            assert_eq!(sent, [Does::Send(b"x".to_vec())], "after {opens}");
        }
        // Over a selection neither types: `O` says what it said.
        let mut modes = normal();
        pressed(&mut modes, &[letter('v'), letter('O')]);
        assert_eq!(modes.mode, Mode::Normal, "O typed over a selection");
        // After a key that waits for what to work on, it is that
        // key's to answer, and after `g` it is no pair.
        for waits in ['d', 'c', 'y', 'g'] {
            let mut modes = normal();
            pressed(&mut modes, &[letter(waits), letter('o')]);
            assert_eq!(modes.mode, Mode::Normal, "o typed after {waits}");
        }
    }

    /// A key that begins typing, pressed before he can have seen
    /// the line say that the screen ended his selection, was
    /// pressed for the selection: `o` for its other end, `i` for
    /// an object. It types nothing and the line says again why;
    /// half a second after a frame first drew that, it types.
    #[test]
    fn a_key_pressed_for_a_selection_he_has_not_seen_go_types_nothing() {
        let changed = ["the screen changed under what was selected"];
        let (quiet, gave) = (TermMode::empty(), [Does::Scroll(Move::Bottom)]);
        for typed in [
            letter('o'),
            letter('O'),
            letter('i'),
            key(KeyCode::Enter, NONE),
        ] {
            let (mut modes, old) = (normal(), Instant::now());
            // Another word of the line's was read long before.
            modes.note = Some(vec!["Gate on a Room ended".to_owned()]);
            modes.drawn(old);
            let now = old + Duration::from_secs(9);
            pressed(&mut modes, &[letter('v')]);
            modes.unselected();
            // No frame has drawn the line's word of this yet.
            let did = modes.take(&typed, quiet, now);
            assert_eq!(did, [], "{typed:?} with the word undrawn");
            assert_eq!(modes.mode, Mode::Normal, "{typed:?} got the keys");
            assert_eq!(noted(&modes), changed, "{typed:?}, word undrawn");
            // Nor has he read it in the half second after one has.
            modes.drawn(now);
            let (drawn, soon) = (now, now + Duration::from_millis(500));
            assert_eq!(modes.take(&typed, quiet, soon), [], "{typed:?} soon");
            assert_eq!(noted(&modes), changed, "{typed:?} soon after");
            // Past that the key is pressed for what it does.
            let seen = drawn + Duration::from_millis(501);
            assert_eq!(modes.take(&typed, quiet, seen), gave, "{typed:?} seen");
            assert_eq!(modes.mode, Mode::Cell, "{typed:?} kept the keys");
        }
    }

    #[test]
    fn every_key_of_vim_s_that_begins_typing_gives_the_cell_the_keys() {
        let gave = [Does::Scroll(Move::Bottom)];
        for types in ["I", "A", "gi", "gI"] {
            let mut modes = normal();
            let keys: Vec<Event> = types.chars().map(letter).collect();
            assert_eq!(pressed(&mut modes, &keys), gave, "{types} from Normal");
            assert_eq!(modes.mode, Mode::Cell, "{types} kept the keys");
            assert_eq!(modes.note, None, "{types} was said not to be here");
            // What he types next is the cell's, the key's letting
            // go never said to it.
            let sent = pressed(&mut modes, &[letter('x')]);
            assert_eq!(sent, [Does::Send(b"x".to_vec())], "after {types}");
        }
        // While he selects, I and A end the selection and type, as
        // his editor's do, by letters and by lines alike.
        for (begins, types) in [('v', 'I'), ('v', 'A'), ('V', 'I'), ('V', 'A')] {
            let mut modes = normal();
            pressed(&mut modes, &[letter(begins)]);
            assert_eq!(
                pressed(&mut modes, &[letter(types)]),
                gave,
                "{begins}{types}"
            );
            assert_eq!(modes.selects(), None, "{begins}{types} left it standing");
            assert_eq!(modes.mode, Mode::Cell, "{begins}{types} kept the keys");
        }
        // Neither pair types anything there, as his editor's doesn't.
        for second in ['i', 'I'] {
            let mut modes = normal();
            let did = pressed(&mut modes, &[letter('v'), letter('g'), letter(second)]);
            assert_eq!(
                did,
                [Does::Select(Span::Letters)],
                "g {second} did something"
            );
            let said = format!("g {second} not here");
            assert_eq!(noted(&modes), [said.as_str()], "what g {second} says");
            assert_eq!(
                modes.mode,
                Mode::Normal,
                "g {second} typed over a selection"
            );
            assert_eq!(modes.selects(), Some(Span::Letters), "g {second} ended it");
        }
    }

    #[test]
    fn the_chord_to_the_next_cell_goes_there_from_an_object_half_typed() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        let next = key(KeyCode::Char('n'), ALT);
        assert_eq!(pressed(&mut modes, &[letter('i'), next]), [Does::Next]);
        assert_eq!(modes.note, None, "it's said not to be here, and went");
    }

    #[test]
    fn return_which_would_give_the_cell_the_keys_is_refused_while_selecting() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        let enter = key(KeyCode::Enter, NONE);
        assert_eq!(pressed(&mut modes, &[letter('2'), enter]), []);
        assert_eq!(noted(&modes), ["Return not here"], "what Return says");
        assert_eq!(modes.mode, Mode::Normal, "Return left normal");
        assert_eq!(modes.selects(), Some(Span::Letters), "Return ended it");
        // The count typed before it was spent with it.
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Go(Motion::Down, 1)]
        );
        // A key normal doesn't know says so while selecting as it
        // does with nothing selected.
        pressed(&mut modes, &[letter('K')]);
        assert_eq!(noted(&modes), ["K not here"], "what K says, selecting");
    }

    #[test]
    fn star_and_hash_end_the_selection_and_seek_what_it_held() {
        for begins in ['v', 'V'] {
            let mut modes = normal();
            pressed(&mut modes, &[letter(begins)]);
            let picked = |back, times| [Does::Seek(Seek::Picked { back, times })];
            assert_eq!(pressed(&mut modes, &[letter('*')]), picked(false, 1));
            assert_eq!(modes.selects(), None, "* after {begins} kept it");
            // As a terminal says it, with Shift held, after a count.
            pressed(&mut modes, &[letter(begins)]);
            let hash = key(KeyCode::Char('#'), KeyModifiers::SHIFT);
            assert_eq!(pressed(&mut modes, &[letter('3'), hash]), picked(true, 3));
            assert_eq!(modes.selects(), None, "# after {begins} kept it");
            // The count was spent with it.
            assert_eq!(
                pressed(&mut modes, &[letter('j')]),
                [Does::Go(Motion::Down, 1)]
            );
        }
    }

    #[test]
    fn a_selection_is_gone_once_the_keys_go_anywhere_but_a_search() {
        let leaves: [(&[Event], Mode); 3] = [
            (&[letter(':')], Mode::Command(String::new())),
            (&[letter(' '), letter('f')], Mode::Find(String::new())),
            (&[key(KeyCode::Esc, NONE)], Mode::Normal),
        ];
        for (keys, mode) in leaves {
            let mut modes = normal();
            pressed(&mut modes, &[letter('V')]);
            let did = pressed(&mut modes, keys);
            assert_eq!(modes.mode, mode);
            assert_eq!(modes.selects(), None, "{keys:?} kept it");
            let floats = did == [Does::Choose(Step::First)];
            assert!(did.is_empty() || floats, "{did:?}");
        }
        // The window standing him on a cell ends one too, and says
        // nothing of it.
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        modes.stand(&["no cell before this one"]);
        assert_eq!(modes.selects(), None, "it stood on another cell");
        // One the cell drew over is gone with a word of why.
        let mut modes = normal();
        modes.unselected();
        assert_eq!(modes.note, None, "nothing was selected");
        pressed(&mut modes, &[letter('v')]);
        modes.unselected();
        assert_eq!(modes.selects(), None);
        assert_eq!(
            noted(&modes),
            ["the screen changed under what was selected"]
        );
    }
}
