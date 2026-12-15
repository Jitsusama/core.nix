//! A selection the screen ended with no key of his: the cell drew
//! over it or the window changed its size, and the line says so.
//! Until his terminal has shown him that, a key he presses was
//! pressed for the selection he still believes stands, and one
//! that types or puts with none would reach a session, where a
//! key meant for the window is not his to take back (his journal
//! of 2026-12-14: `o` for a selection's other end, typed into the
//! cell a second after the line said the text can't be changed).
//!
//! So what he hasn't seen go is kept by itself from the moment it
//! went ([`Went`]), and no key of his ends that but `v` or `V`,
//! which begins one he then sees: only a frame drawn since, taken
//! by his terminal and left to stand a moment. `g v` asks for
//! the last one again and ends it only where the window says
//! that one stands (`stands_again`), and it is forgotten as
//! another cell is shown (`keep`), whose screen it never was.
//! While it stands, each key that does one thing over a
//! selection and with none types to the cell or puts into it is
//! spent, named on the line beside why, as `o once more`: `o`,
//! `O`, `i`, `a`, Return and Insert, `g` then `i` or `I`, `p`,
//! `P` and Ctrl+V. None waits for a second key: the one after a
//! spent `i` is a key of its own, but a put, which is spent
//! however late it comes, since the `p` of `ip` was pressed for
//! the selection as its `i` was. `I` and `A` type over a
//! selection too, so they type. A key spent is the key that
//! asked (`still_held`): held down, its repeats are nobody's for
//! as long as it is held. Ctrl+V is the one chord among them,
//! and the key that asked is kept by its letter alone, so the
//! chord is kept here: it is spent again as a repeat of itself,
//! or heard as soon after it was last spent as a held key
//! repeats, and a plain `v` after it is his. A terminal that
//! names no repeat says the first of a held key later than
//! that, so there the chord held past the half second puts.

use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use super::super::{Modes, Pressed, REPEATS, Span, named, parts};

/// What the line says of a selection the screen ended.
const CHANGED: &str = "the screen changed under what was selected";

/// How long a frame drawn since it went has stood on his terminal
/// before he can have seen it: chosen, not measured.
const UNSEEN: Duration = Duration::from_millis(500);

/// What a key spent for a selection he hasn't seen go says, by
/// its name: the way is the key again. "Not here" is kept for a
/// key that does nothing here however often it is pressed.
fn once_more(key: &str) -> Vec<String> {
    vec![format!("{key} once more")]
}

/// How far a frame that draws a selection gone is from him.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Frame {
    /// None has been drawn since it went.
    Undrawn,
    /// One has, which his terminal hasn't taken yet.
    Drawn,
    /// His terminal took one drawn since, then.
    Shown(Instant),
}

/// A selection the screen ended, as far as he has seen it go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::modes) struct Went {
    /// How far a frame that draws it gone is from him.
    frame: Frame,
    /// When the chord was last spent for it, while no other key
    /// has been pressed since.
    chord: Option<Instant>,
    /// Whether the key last pressed was `i` or `a` spent for it,
    /// which over a selection begins an object: the put after it
    /// is the `p` of `ip`, pressed for the selection too.
    object: bool,
}

impl Went {
    /// Whether he can have seen it go by `now`, as far as `key`
    /// says: not while `key` is the chord spent for it and held
    /// still, which is a repeat of it, or the chord heard inside
    /// [`REPEATS`] of when it was last spent, as a terminal that
    /// names no repeat says each after a held key's first.
    fn seen(self, key: &KeyEvent, now: Instant) -> bool {
        let since = |then: Instant| now.saturating_duration_since(then);
        let again = |last| key.kind == KeyEventKind::Repeat || since(last) <= REPEATS;
        let held = is_the_chord(key) && self.chord.is_some_and(again);
        !held && matches!(self.frame, Frame::Shown(at) if since(at) > UNSEEN)
    }
}

/// Whether a key is Ctrl+V, which puts what he copied: the one
/// chord among the keys spent.
fn is_the_chord(key: &KeyEvent) -> bool {
    key.code == KeyCode::Char('v') && key.modifiers == KeyModifiers::CONTROL
}

/// Whether a key puts what he copied where nothing is selected:
/// `p`, `P` and the chord.
fn is_a_put(key: &KeyEvent) -> bool {
    let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
    is_the_chord(key) || (plain && matches!(key.code, KeyCode::Char('p' | 'P')))
}

/// Whether a key, after the `first` of a pair where one waits,
/// does one thing over a selection and with none types to the
/// cell or puts into it.
fn is_a_selection_s(first: Option<char>, key: &KeyEvent) -> bool {
    let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
    match (first, key.code) {
        (None, KeyCode::Char('o' | 'O' | 'i' | 'a' | 'p' | 'P') | KeyCode::Enter)
        | (Some('g'), KeyCode::Char('i' | 'I')) => plain,
        (None, KeyCode::Insert) => key.modifiers.is_empty(),
        (None, _) => is_the_chord(key),
        _ => false,
    }
}

impl Modes {
    /// Hears that the screen holds the selection no more: the cell
    /// drew over it or the window changed size, so nothing stands
    /// to copy, the line says why it went with no key of his, and
    /// he hasn't seen it go.
    pub fn unselected(&mut self) {
        if self.selects.take().is_some() {
            self.note = Some(parts(&[CHANGED]));
            let (frame, chord, object) = (Frame::Undrawn, None, false);
            self.went = Some(Went {
                frame,
                chord,
                object,
            });
        }
    }

    /// Hears that a selection stands again by no key that begins
    /// one, as the window makes the last again for `g v`: none
    /// that went is believed to stand, and the word of why one
    /// went goes with it.
    pub(in crate::modes) fn stands_again(&mut self) {
        if self.went.take().is_some() && self.note == Some(parts(&[CHANGED])) {
            self.note = None;
        }
    }

    /// How far the frame that draws what went gone is from him,
    /// where one went.
    fn frame_of_what_went(&mut self) -> Option<&mut Frame> {
        self.went.as_mut().map(|went| &mut went.frame)
    }

    /// Hears that a frame was drawn with the note as it stands now:
    /// one the frame before didn't show is first read from `now`.
    /// A selection that went is drawn as gone from here, in a
    /// frame his terminal has yet to take.
    pub fn drawn(&mut self, now: Instant) {
        let same = |(drawn, _): &(Vec<String>, Instant)| self.note.as_ref() == Some(drawn);
        if !self.read.as_ref().is_some_and(same) {
            self.read = self.note.clone().map(|note| (note, now));
        }
        if let Some(frame @ Frame::Undrawn) = self.frame_of_what_went() {
            *frame = Frame::Drawn;
        }
    }

    /// Hears at `now` that his terminal took the frame last drawn:
    /// a selection that frame drew as gone is before him from
    /// then. One that went after the frame was drawn isn't in it.
    pub fn took(&mut self, now: Instant) {
        if let Some(frame @ Frame::Drawn) = self.frame_of_what_went() {
            *frame = Frame::Shown(now);
        }
    }

    /// Spends a key of Normal's pressed for a selection he hasn't
    /// seen go by `now`, and says whether it did. A key not spent
    /// lets the line's note go, as any key of his in Normal does,
    /// but the word of why the selection went while that is
    /// unseen. A key spent types and puts nothing, and a count
    /// typed before it is spent with it: the line names it beside
    /// why, as the journal then does. The chord spent is kept
    /// with what went until another key is pressed, and any other
    /// key spent as the key that asked. The put straight after a
    /// spent `i` or `a` is spent however late it comes, seen or
    /// not, as the object's second key it was pressed to be.
    pub(in crate::modes) fn spent_on_what_went(&mut self, key: &KeyEvent, now: Instant) -> bool {
        let first = self.pair.map(|(first, _)| first);
        // `v` or `V` alone begins one, which he then sees stand.
        let begins = first.is_none() && Span::begun_by(key).is_some();
        let unseen = !begins && self.went.is_some_and(|went| !went.seen(key, now));
        let after = self.went.is_some_and(|went| went.object);
        let spent = (unseen || (after && is_a_put(key))) && is_a_selection_s(first, key);
        let chord = (spent && is_the_chord(key)).then_some(now);
        let object = spent && first.is_none() && matches!(key.code, KeyCode::Char('i' | 'a'));
        let went = self.went.filter(|_| !begins);
        self.went = went.map(|went| Went {
            chord,
            object,
            ..went
        });
        let why = if unseen || spent {
            parts(&[CHANGED])
        } else {
            vec![]
        };
        if !spent {
            self.note = Some(why).filter(|why| !why.is_empty());
            return false;
        }
        (self.pair, self.counts, self.count) = (None, false, None);
        let said = match first {
            Some(first) => once_more(&format!("{first} {}", named(key))),
            None => once_more(&named(key)),
        };
        self.note = Some([said, why].concat());
        if chord.is_none() {
            self.asked = Some((key.code, now, Pressed::Once));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::term::TermMode;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    use super::*;
    use crate::modes::tests::{letter, normal, noted};
    use crate::modes::{Does, Mode, Motion, Move};
    use crate::pressed::{ALT, CONTROL, NONE, heard, key, pressed};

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
            (letter('o'), "o once more"),
            (letter('O'), "O once more"),
            (key(KeyCode::Enter, NONE), "Return once more"),
            (key(KeyCode::Insert, NONE), "Insert once more"),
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
            (letter('p'), "p once more"),
            (letter('P'), "P once more"),
            (key(KeyCode::Char('v'), CONTROL), "Ctrl+v once more"),
        ] {
            let (mut modes, took) = shown();
            // Pressed anew later than a held key repeats.
            let soon = took + Duration::from_millis(300);
            assert_eq!(modes.take(&put, quiet, soon), [], "{said} was put");
            assert_eq!(noted(&modes), [said, WHY], "what {said} says");
            let seen = took + Duration::from_millis(501);
            let did = modes.take(&put, quiet, seen);
            assert_eq!(did, [Does::Puts(1)], "{said} once he has seen it go");
        }
    }

    /// `i` and `a` begin an object over a selection and with none
    /// type to the cell, so one spent is named as any key spent
    /// is and waits for no second: pressed once more it is spent
    /// by its own name, never as a pair with itself, and the `p`
    /// of `ip` for a paragraph is spent as the put it would be.
    #[test]
    fn an_object_s_key_spent_is_named_and_waits_for_no_second() {
        let quiet = TermMode::empty();
        for (way, said) in [('i', "i once more"), ('a', "a once more")] {
            let (mut modes, took) = shown();
            let soon = took + Duration::from_millis(100);
            for press in 1..=2 {
                let did = modes.take(&letter(way), quiet, soon);
                assert_eq!(did, [], "{way} typed, press {press}");
                assert_eq!(modes.mode, Mode::Normal, "{way} got the keys");
                assert_eq!(noted(&modes), [said, WHY], "{way}, press {press}");
            }
            let did = modes.take(&letter('p'), quiet, soon);
            assert_eq!(did, [], "the p after {way} was put");
            assert_eq!(noted(&modes), ["p once more", WHY], "p after {way}");
        }
        // After `g` it is `gi`, which a selection doesn't take.
        let (mut modes, took) = shown();
        let soon = took + Duration::from_millis(100);
        let typed = [letter('g'), letter('i')].map(|key| modes.take(&key, quiet, soon));
        assert_eq!(typed, [vec![], vec![]], "g i typed");
        assert_eq!(modes.mode, Mode::Normal, "g i got the keys");
        assert_eq!(noted(&modes), ["g i once more", WHY], "what g i says");
    }

    /// A spent `i` or `a` was an object's first key, so the put
    /// after it was pressed for the selection too, however late
    /// it comes: the `p` of `ip` typed across the half second
    /// puts nothing. Another key after it ends that, and so does
    /// the put spent, after which a put is his.
    #[test]
    fn the_put_after_an_object_s_key_spent_is_spent_however_late() {
        let chord = key(KeyCode::Char('v'), CONTROL);
        let (spent, puts) = (Some(vec![]), Some(vec![Does::Puts(1)]));
        for (way, put, said) in [
            ('i', letter('p'), "p once more"),
            ('a', letter('P'), "P once more"),
            ('i', chord, "Ctrl+v once more"),
        ] {
            let (mut modes, took) = shown();
            let at = |after| took + Duration::from_millis(after);
            let first = heard(&mut modes, &letter(way), at(480));
            assert_eq!(first, spent, "{way} typed");
            let second = heard(&mut modes, &put, at(520));
            assert_eq!(second, spent, "{said}: it was put after {way}");
            assert_eq!(noted(&modes), [said, WHY], "the put after {way}");
            let anew = heard(&mut modes, &put, at(1100));
            assert_eq!(anew, puts, "{said}: anew, once he has seen it go");
            let (mut modes, took) = shown();
            let at = |after| took + Duration::from_millis(after);
            heard(&mut modes, &letter(way), at(480));
            heard(&mut modes, &letter('j'), at(490));
            let after = heard(&mut modes, &put, at(520));
            assert_eq!(after, puts, "{said}: after {way} and then j");
        }
        // After `g`, a spent `i` is no object's key: the put past
        // the half second is his.
        let (mut modes, took) = shown();
        let at = |after| took + Duration::from_millis(after);
        heard(&mut modes, &letter('g'), at(470));
        heard(&mut modes, &letter('i'), at(480));
        assert_eq!(noted(&modes), ["g i once more", WHY], "g i was spent");
        let after = heard(&mut modes, &letter('p'), at(520));
        assert_eq!(after, puts, "p after g i");
        // No other key waits on it: `i` pressed anew types.
        let (mut modes, took) = shown();
        let at = |after| took + Duration::from_millis(after);
        heard(&mut modes, &letter('i'), at(480));
        let anew = heard(&mut modes, &letter('i'), at(1100));
        assert_eq!(anew, Some(vec![Does::Scroll(Move::Bottom)]), "i anew");
        assert_eq!(modes.mode, Mode::Cell, "i anew kept the keys");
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

    /// A frame drawn before it went shows nothing of its going,
    /// though his terminal takes that frame after.
    #[test]
    fn a_frame_drawn_before_it_went_and_taken_after_shows_him_nothing() {
        let mut modes = normal();
        let (quiet, drawn) = (TermMode::empty(), Instant::now());
        pressed(&mut modes, &[letter('v')]);
        modes.drawn(drawn);
        modes.unselected();
        modes.took(drawn + Duration::from_millis(5));
        let later = drawn + Duration::from_secs(5);
        assert_eq!(modes.take(&letter('o'), quiet, later), [], "o typed");
        assert_eq!(modes.mode, Mode::Normal, "o got the keys");
    }

    /// Ctrl+V spent is a chord, no plain `v`: a `v` pressed at
    /// once after it begins a selection, as it was pressed to.
    /// Held, its repeats put nothing however long it is held,
    /// nor does the chord heard again as soon as a held key
    /// repeats, which is how a terminal that names no repeat
    /// says one; pressed anew later than that, it puts.
    #[test]
    fn a_chord_spent_is_no_plain_key_and_held_puts_nothing() {
        let quiet = TermMode::empty();
        let chord = |kind| {
            let mut held = KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL);
            held.kind = kind;
            Event::Key(held)
        };
        // As the window hears a key: one still held is nobody's.
        let heard = |modes: &mut Modes, key: &Event, at: Instant| {
            (!modes.still_held(key, at)).then(|| modes.take(key, quiet, at))
        };
        let (pressed, said) = (chord(KeyEventKind::Press), ["Ctrl+v once more", WHY]);
        let (mut modes, took) = shown();
        let soon = took + Duration::from_millis(100);
        assert_eq!(heard(&mut modes, &pressed, soon), Some(vec![]), "it put");
        let began = heard(&mut modes, &letter('v'), soon);
        let selects = vec![Does::Select(Span::Letters)];
        assert_eq!(began, Some(selects), "v after the chord began nothing");
        let (mut modes, took) = shown();
        let soon = took + Duration::from_millis(100);
        assert_eq!(heard(&mut modes, &pressed, soon), Some(vec![]), "it put");
        let long = took + Duration::from_secs(3);
        let repeat = chord(KeyEventKind::Repeat);
        let did = heard(&mut modes, &repeat, long);
        assert_eq!(did, Some(vec![]), "held, it put");
        assert_eq!(noted(&modes), said, "what the chord held says");
        let again = long + Duration::from_millis(150);
        let did = heard(&mut modes, &pressed, again);
        assert_eq!(did, Some(vec![]), "heard again as a press, it put");
        let anew = again + Duration::from_millis(151);
        let did = heard(&mut modes, &pressed, anew);
        assert_eq!(did, Some(vec![Does::Puts(1)]), "pressed anew, seen");
    }

    /// Another key pressed ends the chord's hold: heard after it
    /// as soon as a held key repeats, the chord is pressed anew.
    #[test]
    fn another_key_pressed_ends_the_chord_s_hold() {
        let quiet = TermMode::empty();
        let chord = key(KeyCode::Char('v'), CONTROL);
        let (mut modes, took) = shown();
        let at = |after| took + Duration::from_millis(after);
        assert_eq!(modes.take(&chord, quiet, at(450)), [], "it put, unseen");
        modes.take(&letter('j'), quiet, at(480));
        let did = modes.take(&chord, quiet, at(560));
        assert_eq!(did, [Does::Puts(1)], "anew after j, once seen");
    }

    /// The chord is Ctrl+V alone: another letter under Ctrl, and
    /// `v` under Alt, are keys of their own, and neither is named
    /// as spent.
    #[test]
    fn no_other_chord_is_spent_for_what_went() {
        let (scrolls, other) = (KeyCode::Char('e'), KeyCode::Char('v'));
        for other in [key(scrolls, CONTROL), key(other, ALT)] {
            let (mut modes, went) = gone();
            modes.take(&other, TermMode::empty(), went);
            let said = noted(&modes);
            let spent = said.iter().any(|part| part.ends_with("once more"));
            assert!(!spent, "{other:?} was spent: {said:?}");
        }
    }

    /// One he begins, or the window makes again, can end by no
    /// key of his, as a note that stands on the cell ends it:
    /// nothing that went before it is believed to stand after.
    #[test]
    fn one_begun_or_made_again_that_ends_by_no_key_leaves_nothing_unseen() {
        let (quiet, gave) = (TermMode::empty(), [Does::Scroll(Move::Bottom)]);
        let (mut modes, went) = gone();
        modes.take(&letter('v'), quiet, went);
        modes.stand(&[]);
        let did = modes.take(&letter('o'), quiet, went);
        assert_eq!(did, gave, "o after one he began, ended by a note");
        let (mut modes, went) = gone();
        modes.selected_again(Span::Letters);
        modes.stand(&[]);
        let did = modes.take(&letter('o'), quiet, went);
        assert_eq!(did, gave, "o after one made again, ended by a note");
        // A note that isn't the word of why one went stays as one
        // is made again.
        let (mut modes, _) = gone();
        modes.stand(&["2 need you"]);
        modes.selected_again(Span::Letters);
        assert_eq!(noted(&modes), ["2 need you"], "another note went");
    }

    /// `g v` asks for the last selection again, which the screen
    /// may hold no more, and `g V` is no pair: neither is one
    /// standing, so a key pressed for the one that went is spent
    /// after either. Where the window says one stands again, the
    /// word of the one that went goes, and his keys are his.
    #[test]
    fn a_selection_asked_for_again_ends_nothing_until_one_stands() {
        let (quiet, gave) = (TermMode::empty(), [Does::Scroll(Move::Bottom)]);
        for second in ['v', 'V'] {
            let (mut modes, went) = gone();
            modes.take(&letter('g'), quiet, went);
            modes.take(&letter(second), quiet, went);
            assert_eq!(modes.selects(), None, "g {second} selected by itself");
            let did = modes.take(&letter('o'), quiet, went);
            assert_eq!(did, [], "o typed after a g {second} that selected nothing");
            assert_eq!(modes.mode, Mode::Normal, "o after g {second} got the keys");
            assert_eq!(noted(&modes), ["o once more", WHY], "o after g {second}");
        }
        let (mut modes, went) = gone();
        let again = [letter('g'), letter('v')].map(|key| modes.take(&key, quiet, went));
        assert_eq!(again, [vec![], vec![Does::Reselect]], "g v");
        assert_eq!(noted(&modes), [WHY], "g v took the word with none standing");
        modes.selected_again(Span::Letters);
        assert_eq!(noted(&modes), [] as [&str; 0], "one stands, the word too");
        modes.take(&key(KeyCode::Esc, NONE), quiet, went);
        let did = modes.take(&letter('o'), quiet, went);
        assert_eq!(did, gave, "o after one made again and ended by him");
    }

    /// What went was of the screen he stood on: once the window
    /// shows another cell with the keys its own, a key is pressed
    /// for what it does there, and the line says nothing of a
    /// selection that was never that cell's.
    #[test]
    fn what_went_is_forgotten_as_another_cell_is_shown() {
        let (mut modes, went) = gone();
        modes.keep();
        let did = modes.take(&letter('o'), TermMode::empty(), went);
        assert_eq!(did, [Does::Scroll(Move::Bottom)], "o in the cell shown");
        assert_eq!(modes.mode, Mode::Cell, "o kept the keys there");
        assert_eq!(noted(&modes), [] as [&str; 0], "the word came with him");
    }

    /// A selection begun again is one he sees: the word of the one
    /// that went goes at the `v` that begins it, and nothing is
    /// spent once his own key has ended it, or ended one the
    /// window made again.
    #[test]
    fn a_selection_begun_again_ends_what_he_had_not_seen_go() {
        let (quiet, gave) = (TermMode::empty(), [Does::Scroll(Move::Bottom)]);
        let escape = key(KeyCode::Esc, NONE);
        let (mut modes, went) = gone();
        modes.take(&letter('v'), quiet, went);
        assert_eq!(noted(&modes), [] as [&str; 0], "v kept the word");
        modes.take(&escape, quiet, went);
        let did = modes.take(&letter('o'), quiet, went);
        assert_eq!(did, gave, "o after v and his own Escape");
        let (mut modes, went) = gone();
        modes.selected_again(Span::Letters);
        modes.take(&escape, quiet, went);
        let did = modes.take(&letter('o'), quiet, went);
        assert_eq!(did, gave, "o after one made again and ended");
    }

    /// One the window made again with no key of his, which the
    /// screen then ended, is unseen from its own going.
    #[test]
    fn one_made_again_that_the_screen_ends_is_unseen_from_its_own_going() {
        let (mut modes, took) = shown();
        modes.selected_again(Span::Letters);
        modes.unselected();
        let later = took + Duration::from_secs(5);
        let did = modes.take(&letter('o'), TermMode::empty(), later);
        assert_eq!(did, [], "o typed for one just gone again");
        assert_eq!(modes.mode, Mode::Normal, "o got the keys");
    }

    /// A count typed before a key spent is spent with it, and so
    /// is a pair's first key; the line's note is the key's own
    /// from then, and no word of the counts.
    #[test]
    fn a_count_and_a_pair_s_first_key_are_spent_with_the_key() {
        let (mut modes, went) = gone();
        let quiet = TermMode::empty();
        modes.take(&letter('3'), quiet, went);
        modes.take(&letter('o'), quiet, went);
        let moved = modes.take(&letter('j'), quiet, went);
        assert_eq!(moved, [Does::Go(Motion::Down, 1)], "the count outlived o");
        for typed in ['g', 'I', 'o'] {
            let did = modes.take(&letter(typed), quiet, went);
            assert_eq!(did, [], "{typed} of g I o");
        }
        assert_eq!(modes.mode, Mode::Normal, "g I got the keys");
        assert_eq!(noted(&modes), ["o once more", WHY], "g outlived its I");
        modes.stand_on_the_counts(&["2 need you"]);
        modes.take(&letter('o'), quiet, went);
        modes.counted();
        assert_eq!(noted(&modes), ["o once more", WHY], "it went as a count");
    }
}
