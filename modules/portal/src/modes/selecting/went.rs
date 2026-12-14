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

    /// Hears at `now` that his terminal took the frame last drawn.
    /// Nothing is made of it yet.
    pub fn took(&mut self, _now: Instant) {}
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::term::TermMode;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    use super::*;
    use crate::modes::tests::{letter, normal, noted};
    use crate::modes::{Mode, Motion, Move};
    use crate::pressed::{CONTROL, NONE, key, pressed};

    /// What the line says of a selection the screen ended.
    const WHY: &str = "the screen changed under what was selected";

    /// The modes with a selection the screen has just ended, and
    /// the moment it went.
    fn gone() -> (Modes, Instant) {
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        modes.unselected();
        (modes, Instant::now())
    }

    /// The same once his terminal took a frame drawn since, and
    /// the moment it took it.
    fn shown() -> (Modes, Instant) {
        let (mut modes, went) = gone();
        modes.drawn(went);
        let took = went + Duration::from_millis(40);
        modes.took(took);
        (modes, took)
    }

    /// A key that types with no selection, pressed before his
    /// terminal has shown him that the screen ended his, was
    /// pressed for the selection: `o` for its other end, Return.
    /// It types nothing, and the line names it beside why. Half
    /// a second after his terminal took a frame drawn since, it
    /// types.
    #[test]
    fn a_key_pressed_for_a_selection_he_has_not_seen_go_types_nothing() {
        let (quiet, gave) = (TermMode::empty(), [Does::Scroll(Move::Bottom)]);
        for (typed, said) in [
            (letter('o'), "o not here"),
            (letter('O'), "O not here"),
            (key(KeyCode::Enter, NONE), "Return not here"),
            (key(KeyCode::Insert, NONE), "Insert not here"),
        ] {
            let (mut modes, went) = gone();
            // No frame has been drawn since it went.
            let did = modes.take(&typed, quiet, went);
            assert_eq!(did, [], "{said}, no frame drawn");
            assert_eq!(modes.mode, Mode::Normal, "{said} got the keys");
            assert_eq!(noted(&modes), [said, WHY], "{said}, no frame drawn");
            // One drawn that his terminal hasn't taken shows him
            // nothing, however long ago it was drawn.
            modes.drawn(went);
            let later = went + Duration::from_secs(9);
            assert_eq!(modes.take(&typed, quiet, later), [], "{said}, untaken");
            assert_eq!(noted(&modes), [said, WHY], "{said}, untaken");
            // Nor has he read it in the half second after it took
            // one.
            modes.took(later);
            let soon = later + Duration::from_millis(500);
            assert_eq!(modes.take(&typed, quiet, soon), [], "{said} soon");
            assert_eq!(modes.mode, Mode::Normal, "{said} soon got the keys");
            // Past that the key is pressed for what it does.
            let seen = later + Duration::from_millis(501);
            assert_eq!(modes.take(&typed, quiet, seen), gave, "{said} seen");
            assert_eq!(modes.mode, Mode::Cell, "{said} kept the keys");
        }
    }

    /// `p`, `P` and Ctrl+V say the text can't be changed over a
    /// selection, and with none put what he copied into the
    /// session.
    #[test]
    fn a_put_pressed_for_a_selection_he_has_not_seen_go_puts_nothing() {
        let quiet = TermMode::empty();
        for (put, said) in [
            (letter('p'), "p not here"),
            (letter('P'), "P not here"),
            (key(KeyCode::Char('v'), CONTROL), "Ctrl+v not here"),
        ] {
            let (mut modes, took) = shown();
            let soon = took + Duration::from_millis(400);
            assert_eq!(modes.take(&put, quiet, soon), [], "{said} was put");
            assert_eq!(noted(&modes), [said, WHY], "what {said} says");
            let seen = took + Duration::from_millis(501);
            let did = modes.take(&put, quiet, seen);
            assert_eq!(did, [Does::Puts(1)], "{said} once he has seen it go");
        }
    }

    /// `i` and `a` begin an object over a selection, so one spent
    /// waits for the key after it as it would have: `ip` for a
    /// paragraph puts nothing, and both keys are said not here,
    /// as they are of an object where nothing is selected.
    #[test]
    fn an_object_s_key_spent_waits_for_its_second_which_is_spent_with_it() {
        let quiet = TermMode::empty();
        for (way, said) in [('i', "i p not here"), ('a', "a p not here")] {
            let (mut modes, took) = shown();
            let soon = took + Duration::from_millis(100);
            assert_eq!(modes.take(&letter(way), quiet, soon), [], "{way} typed");
            assert_eq!(modes.mode, Mode::Normal, "{way} got the keys");
            assert_eq!(noted(&modes), [WHY], "what {way} says alone");
            let did = modes.take(&letter('p'), quiet, soon);
            assert_eq!(did, [], "the p after {way} was put");
            assert_eq!(noted(&modes), [said], "what the pair says");
        }
        // After `g` it is `gi`, which a selection doesn't take.
        let (mut modes, took) = shown();
        let soon = took + Duration::from_millis(100);
        let typed = [letter('g'), letter('i')].map(|key| modes.take(&key, quiet, soon));
        assert_eq!(typed, [vec![], vec![]], "g i typed");
        assert_eq!(modes.mode, Mode::Normal, "g i got the keys");
        assert_eq!(noted(&modes), ["g i not here", WHY], "what g i says");
    }

    /// No key of his ends it: one that moves the cursor moves it,
    /// the line still says why the selection went, and the key
    /// after it that would type is spent as the first would be.
    #[test]
    fn a_key_that_types_is_spent_after_other_keys_too_until_he_has_seen_it_go() {
        let (mut modes, took) = shown();
        let (quiet, soon) = (TermMode::empty(), took + Duration::from_millis(100));
        let moved = modes.take(&letter('j'), quiet, soon);
        assert_eq!(moved, [Does::Go(Motion::Down, 1)], "j moved nothing");
        assert_eq!(noted(&modes), [WHY], "j took the word unseen");
        assert_eq!(modes.take(&letter('o'), quiet, soon), [], "o after j typed");
        assert_eq!(modes.mode, Mode::Normal, "o after j got the keys");
        // Seen, the word goes at his next key as any note does.
        let seen = took + Duration::from_millis(501);
        modes.take(&letter('j'), quiet, seen);
        assert_eq!(noted(&modes), [] as [&str; 0], "the word stood past a key");
    }

    /// A selection that goes a second time is unseen from its own
    /// going, whatever was shown of the first.
    #[test]
    fn a_second_going_is_unseen_though_the_first_was_seen() {
        let (mut modes, took) = shown();
        let (quiet, later) = (TermMode::empty(), took + Duration::from_secs(2));
        modes.take(&letter('v'), quiet, later);
        modes.unselected();
        let did = modes.take(&letter('o'), quiet, later + Duration::from_secs(1));
        assert_eq!(did, [], "o typed for a selection just gone again");
        assert_eq!(modes.mode, Mode::Normal, "o got the keys");
    }

    /// `I` and `A` end a selection and type, so pressed for one
    /// that went they type as they were meant to.
    #[test]
    fn the_keys_that_type_over_a_selection_type_though_it_went_unseen() {
        for types in ['I', 'A'] {
            let (mut modes, went) = gone();
            let did = modes.take(&letter(types), TermMode::empty(), went);
            assert_eq!(did, [Does::Scroll(Move::Bottom)], "{types}");
            assert_eq!(modes.mode, Mode::Cell, "{types} kept the keys");
        }
    }

    /// A key spent is held as the key that asked: its repeats are
    /// nobody's for as long as it is held, past the half second
    /// too, and pressed anew once he has seen it go it types.
    #[test]
    fn a_key_spent_and_held_types_nothing_however_long_it_is_held() {
        let (mut modes, took) = shown();
        let (quiet, soon) = (TermMode::empty(), took + Duration::from_millis(100));
        assert_eq!(modes.take(&letter('o'), quiet, soon), [], "o typed");
        let kind = |kind| {
            let mut held = KeyEvent::new(KeyCode::Char('o'), KeyModifiers::NONE);
            held.kind = kind;
            Event::Key(held)
        };
        let long = took + Duration::from_secs(3);
        let repeat = kind(KeyEventKind::Repeat);
        assert!(modes.still_held(&repeat, long), "a repeat of it typed");
        let let_go = kind(KeyEventKind::Release);
        assert!(modes.still_held(&let_go, long), "its release was a key");
        let anew = kind(KeyEventKind::Press);
        assert!(!modes.still_held(&anew, long), "pressed anew it's held");
        let gave = [Does::Scroll(Move::Bottom)];
        assert_eq!(modes.take(&anew, quiet, long), gave, "o anew, seen");
    }
}
