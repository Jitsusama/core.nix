//! The keys to a letter of the cursor's line, as Vim's go to one: `f`
//! and `F` wait for the letter and go onto the next of it on the line
//! or the one before, `t` and `T` up to it, and `;` and `,` go again
//! to the letter last typed, the same way and the other. A count is
//! that many of the letter on, and nothing is said of it or of the
//! key while it waits, as his editor says nothing with its `showcmd`
//! off. The letter is kept for as long
//! as the window stands, whatever cell or line the cursor is on by
//! then, as Vim keeps one for every buffer.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Letter, Modes, Motion};

/// The keys that wait for a letter.
const WAIT: [char; 4] = ['f', 'F', 't', 'T'];

impl Modes {
    /// The letter a key that waited for one goes to, kept from then
    /// to go to again.
    pub(super) fn letter_after(&mut self, way: char, letter: char) -> Letter {
        let to = Letter {
            letter,
            back: way.is_uppercase(),
            till: way.eq_ignore_ascii_case(&'t'),
            again: false,
        };
        self.letter = Some(to);
        to
    }

    /// The letter kept, to go to again the way it was gone to at `;`
    /// and the other at `,`; none with none typed yet.
    pub(super) fn letter_again(&self, way: char) -> Option<Letter> {
        self.letter.map(|kept| Letter {
            back: kept.back != (way == ','),
            again: true,
            ..kept
        })
    }

    /// What a key does where normal hands it on before its own keys:
    /// one a `y` waits for (yanking.rs) or that names a register
    /// before one (registered.rs), one of those from one buffer
    /// to another, one to a letter of the line, one through the
    /// places jumped from (jumping.rs), or the one that names an
    /// object while he selects (selecting.rs); none where it's none
    /// of them.
    pub(super) fn aside(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        count: Option<u32>,
        now: Instant,
    ) -> Option<Vec<Does>> {
        // The letter an `r` waits for is its own, whatever key.
        if first == Some('r') {
            return self.changing(first, key, count, now);
        }
        let yanking = self.yanking(first, key, count, now);
        let yanking = yanking.or_else(|| self.registered(first, key, count, now));
        if yanking.is_some() {
            return yanking;
        }
        let between = self.between(first, key, count, now);
        let between = between.map(|does| vec![does]);
        let between = between.or_else(|| self.lettered(first, key, count, now));
        let between = between.or_else(|| self.jumping(first, key, count, now));
        between.or_else(|| self.object(first, key, count))
    }

    /// A key to a letter of the line. The letter after one that waits
    /// is any he can type, a figure and the key itself among them, and
    /// any other key gives the wait up and says nothing, as Escape
    /// does in Vim; going again with no letter typed yet does nothing.
    fn lettered(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        count: Option<u32>,
        now: Instant,
    ) -> Option<Vec<Does>> {
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let to = match (first, key.code) {
            (Some(way), KeyCode::Char(letter)) if plain && WAIT.contains(&way) => {
                Some(self.letter_after(way, letter))
            }
            (Some(way), _) if WAIT.contains(&way) => None,
            (None, KeyCode::Char(way)) if plain && WAIT.contains(&way) => {
                self.waits_on(way, count, now);
                None
            }
            (None, KeyCode::Char(way @ (';' | ','))) if plain => self.letter_again(way),
            _ => return None,
        };
        let went = |to| Does::Go(Motion::Letter(to), count.unwrap_or(1));
        Some(to.map(went).into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::Event;

    use super::super::tests::{letter, normal, noted};
    use super::super::{Mode, Span};
    use super::*;
    use crate::pressed::{CONTROL, NONE, key, pressed};

    /// The keys that type each letter of a word.
    fn typed(word: &str) -> Vec<Event> {
        word.chars().map(letter).collect()
    }

    /// What going to a letter asks of the window.
    fn went(way: char, letter: char, again: bool, times: u32) -> Does {
        let to = Letter {
            letter,
            back: way.is_uppercase(),
            till: way.eq_ignore_ascii_case(&'t'),
            again,
        };
        Does::Go(Motion::Letter(to), times)
    }

    #[test]
    fn each_key_waits_for_its_letter_and_goes_to_it_its_own_way() {
        for way in WAIT {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &[letter(way)]), [], "{way} alone");
            // Nothing is said of the key waiting, as his editor
            // says nothing of one.
            assert_eq!(noted(&modes), [""; 0], "{way} was said while it waits");
            assert_eq!(
                pressed(&mut modes, &[letter('o')]),
                [went(way, 'o', false, 1)],
                "{way} and its letter"
            );
            assert_eq!(noted(&modes), [""; 0], "{way} still said");
            // A count goes with it, and neither is said.
            assert_eq!(pressed(&mut modes, &typed(&format!("3{way}"))), []);
            assert_eq!(noted(&modes), [""; 0], "3{way} was said while it waits");
            assert_eq!(
                pressed(&mut modes, &[letter('X')]),
                [went(way, 'X', false, 3)],
                "{way} after a count"
            );
            // The count was spent with it.
            assert_eq!(
                pressed(&mut modes, &[letter('j')]),
                [Does::Go(Motion::Down, 1)],
                "a line down after {way}"
            );
        }
    }

    #[test]
    fn the_letter_is_any_he_can_type_the_keys_of_normal_among_them() {
        // Each would do something else were no key waiting.
        for typed in ['f', ';', ',', '5', '0', ' ', 'g', 'v', ':', '/', 'i', 'G'] {
            let mut modes = normal();
            assert_eq!(
                pressed(&mut modes, &[letter('f'), letter(typed)]),
                [went('f', typed, false, 1)],
                "f and {typed:?}"
            );
            assert_eq!(modes.mode, Mode::Normal, "f and {typed:?} left normal");
        }
    }

    #[test]
    fn semicolon_and_comma_go_again_to_the_letter_kept_and_keep_it_as_it_was() {
        let mut modes = normal();
        // With no letter typed yet the two do nothing and say nothing.
        assert_eq!(pressed(&mut modes, &typed(";,3;")), []);
        assert_eq!(noted(&modes), [""; 0]);
        pressed(&mut modes, &typed("2fo"));
        assert_eq!(pressed(&mut modes, &typed(";")), [went('f', 'o', true, 1)]);
        // The other way, which doesn't turn the letter kept round.
        assert_eq!(pressed(&mut modes, &typed(",")), [went('F', 'o', true, 1)]);
        assert_eq!(pressed(&mut modes, &typed(",")), [went('F', 'o', true, 1)]);
        assert_eq!(pressed(&mut modes, &typed("4;")), [went('f', 'o', true, 4)]);
        pressed(&mut modes, &typed("Tx"));
        assert_eq!(pressed(&mut modes, &typed(";")), [went('T', 'x', true, 1)]);
        assert_eq!(pressed(&mut modes, &typed("2,")), [went('t', 'x', true, 2)]);
    }

    #[test]
    fn a_key_that_types_no_letter_gives_the_wait_up_and_keeps_the_letter_before() {
        let mut modes = normal();
        pressed(&mut modes, &typed("fo"));
        let given_up = [
            key(KeyCode::Esc, NONE),
            key(KeyCode::Enter, NONE),
            key(KeyCode::Left, NONE),
            key(KeyCode::Char('d'), CONTROL),
        ];
        for other in given_up {
            assert_eq!(
                pressed(&mut modes, &[letter('3'), letter('t'), other.clone()]),
                [],
                "t and {other:?}"
            );
            assert_eq!(noted(&modes), [""; 0], "t and {other:?} said something");
            assert_eq!(modes.mode, Mode::Normal, "t and {other:?} left normal");
            // The count went with the wait.
            assert_eq!(
                pressed(&mut modes, &typed(";")),
                [went('f', 'o', true, 1)],
                "; after t and {other:?}"
            );
        }
    }

    #[test]
    fn while_selecting_the_keys_are_the_same_and_the_selection_stands() {
        let mut modes = normal();
        pressed(&mut modes, &typed("v"));
        // The letter may be one that would end or copy the selection.
        assert_eq!(
            pressed(&mut modes, &typed("fy")),
            [went('f', 'y', false, 1)]
        );
        assert_eq!(
            pressed(&mut modes, &typed("2tv")),
            [went('t', 'v', false, 2)]
        );
        assert_eq!(pressed(&mut modes, &typed(";")), [went('t', 'v', true, 1)]);
        assert_eq!(pressed(&mut modes, &typed(",")), [went('T', 'v', true, 1)]);
        assert_eq!(
            pressed(&mut modes, &[letter('F'), key(KeyCode::Esc, NONE)]),
            []
        );
        assert_eq!(modes.selects(), Some(Span::Letters), "the selection ended");
    }

    #[test]
    fn after_the_leader_or_another_pair_s_first_key_they_are_not_these() {
        let mut modes = normal();
        // Space f is the finder's.
        pressed(&mut modes, &[letter(' '), letter('f')]);
        assert_eq!(modes.mode, Mode::Find(String::new()));
        let mut modes = normal();
        pressed(&mut modes, &typed("fo"));
        for pair in ["gf", "zT", "]F", "g;", "z,"] {
            let did = pressed(&mut modes, &typed(pair));
            assert!(
                !did.iter().any(|does| matches!(does, Does::Go(..))),
                "{pair} went somewhere: {did:?}"
            );
        }
        assert_eq!(pressed(&mut modes, &typed(";")), [went('f', 'o', true, 1)]);
    }
}
