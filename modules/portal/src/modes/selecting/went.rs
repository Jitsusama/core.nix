//! A selection the screen ended with no key of his: the cell drew
//! over it or the window changed its size, and the line says so.
//! Until a frame has shown him that, a key he presses was pressed
//! for the selection he still believes stands, and one that types
//! with none would type into a session, where a key meant for the
//! window is not his to take back (his journal of 2026-12-14: `o`
//! for a selection's other end, typed into the cell a second after
//! the line said the text can't be changed).

use std::time::{Duration, Instant};

use super::super::{Does, Modes, parts};

/// What the line says of a selection the screen ended.
const CHANGED: &str = "the screen changed under what was selected";

/// How long that word has stood, from the frame that first drew
/// it, before he can have seen it: chosen, not measured.
const UNSEEN: Duration = Duration::from_millis(500);

impl Modes {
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
    pub(in crate::modes) fn lets_the_note_go(&mut self, now: Instant) -> bool {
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
    pub(in crate::modes) fn spent_on_what_went(&mut self) -> Vec<Does> {
        self.note = Some(parts(&[CHANGED]));
        vec![]
    }

    /// Hears that a frame was drawn with the note as it stands now:
    /// one the frame before didn't show is first read from `now`.
    pub fn drawn(&mut self, now: Instant) {
        let same = |(drawn, _): &(Vec<String>, Instant)| self.note.as_ref() == Some(drawn);
        if !self.read.as_ref().is_some_and(same) {
            self.read = self.note.clone().map(|note| (note, now));
        }
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::term::TermMode;
    use crossterm::event::KeyCode;

    use super::*;
    use crate::modes::tests::{letter, normal, noted};
    use crate::modes::{Mode, Move};
    use crate::pressed::{NONE, key, pressed};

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
}
