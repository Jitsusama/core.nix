//! Selecting on the cell's screen, as Vim's visual mode selects in a
//! buffer: `v` from the cursor by letters and `V` by whole lines, the
//! keys that move Normal's cursor then moving the selection's end, the
//! same key again or Escape ending it, the other changing its kind,
//! `o` taking the cursor to its other end, which the keys then move,
//! and `y` copying what it holds to his clipboard, lit a moment longer
//! as his editor lights what it yanked. A selection is Normal's: it's
//! gone once the keys go anywhere else, a search of the screen aside,
//! which takes its end to what's found as Vim's does. `*` and `#` end
//! it and seek what it held, as his editor's two do there.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Mode, Modes, Seek, named, parts};
use crate::language;

/// What a selection takes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    /// Every square from where it began to the cursor: `v`.
    Letters,
    /// Every line from where it began to the cursor's, whole: `V`.
    Lines,
}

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
            self.note = Some(parts(&["the screen changed under what was selected"]));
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
    /// its kind, go to its other end or copy it are its own; a key
    /// that would type into the
    /// cell is refused, since `viw` is in his hand and its `i` must not
    /// hand the `w` to the cell; and every other key is normal's, the
    /// cursor it moves taking the selection's end with it.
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
            // Vim's own takes no count either: one typed is spent.
            KeyCode::Char('o') if plain => vec![Does::OtherEnd],
            // What's selected is sought and no word, and the
            // selection ends, as his editor's two do while it selects.
            KeyCode::Char(way @ ('*' | '#')) if plain => {
                self.selects = None;
                let (back, times) = (way == '#', self.count.unwrap_or(1));
                vec![Does::Seek(Seek::Picked { back, times })]
            }
            KeyCode::Char('i' | 'a') | KeyCode::Enter if plain => {
                self.note = Some(self.not_here(&named(key.code, control, plain)));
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

    use crossterm::event::Event;

    use super::super::tests::{letter, normal, noted, pi};
    use super::super::{Motion, Seek, Step};
    use super::*;
    use crate::pressed::{CONTROL, NONE, key, pressed};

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
    fn o_takes_the_cursor_to_the_selection_s_other_end_and_only_while_selecting() {
        for begins in ['v', 'V'] {
            let mut modes = normal();
            pressed(&mut modes, &[letter(begins), letter('x')]);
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

    #[test]
    fn a_key_that_would_type_into_the_cell_is_refused_while_selecting() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        for (refused, said) in [
            (letter('i'), "i"),
            (letter('a'), "a"),
            (key(KeyCode::Enter, NONE), "that key"),
        ] {
            assert_eq!(pressed(&mut modes, &[letter('2'), refused]), [], "{said}");
            assert_eq!(
                noted(&modes),
                [&format!("{said} not here"), "y yanks", "Esc ends"]
            );
            assert_eq!(modes.mode, Mode::Normal, "{said} left normal");
            assert_eq!(modes.selects(), Some(Span::Letters), "{said} ended it");
        }
        // The count typed before one was spent with it.
        assert_eq!(
            pressed(&mut modes, &[letter('j')]),
            [Does::Go(Motion::Down, 1)]
        );
        // A key normal doesn't know says what selecting takes instead.
        pressed(&mut modes, &[letter('x')]);
        assert_eq!(noted(&modes), ["x not here", "y yanks", "Esc ends"]);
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
        // The window standing him on a cell, or giving it the keys,
        // ends one too, and says nothing of it.
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        modes.stand(&["no cell before this one"]);
        assert_eq!(modes.selects(), None, "it stood on another cell");
        pressed(&mut modes, &[letter('v')]);
        modes.give_back(None);
        assert_eq!(modes.selects(), None, "it went on under the cell's keys");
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
