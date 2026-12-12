//! Vim's keys through the places Normal's cursor jumped from: Ctrl+O
//! back through them and Ctrl+I on again, a count before either that
//! many places, and `''` to the line the last jump was made from, at
//! its first letter, or two backticks to the square itself. Tab is
//! Ctrl+I, as it is to Vim: a terminal that tells the two apart says
//! either. Which keys leave a place, and how the places are kept, is
//! Vim's own rule (jumps.rs).
//!
//! A mark of his own is here by a small letter: `m` and the letter
//! names the square the cursor is on, a `'` and the letter goes to
//! its line's first letter and a backtick and the letter to the
//! square, and `m` before either of those two keys leaves where he
//! stands as a jump would. A mark by a capital, which in his editor
//! names a place in any file, a figure or a stop isn't here: after
//! `m`, a `'` or a backtick any other key is spent with it and said
//! not to be here, as a key that makes no pair with the one waiting
//! is. A count before any of them is spent, as Vim's is. While he
//! selects, each takes the selection's end with it, as any key that
//! moves the cursor does.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Modes, named};
use crate::keys;

/// A way through the places the cursor jumped from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jump {
    /// As many places back through them, or on.
    Walk { back: bool, times: u32 },
    /// To the place the last jump was made from: its `square`, or
    /// the first letter of its line.
    Before { square: bool },
    /// To the place he named by a letter, likewise.
    Named { letter: char, square: bool },
}

impl Jump {
    /// Whether it goes to a place's line, at its first letter, and
    /// not to its square.
    pub fn by_line(self) -> bool {
        let (Jump::Before { square } | Jump::Named { square, .. }) = self else {
            return false;
        };
        !square
    }

    /// Where a key pressed after one of the two that go to a mark
    /// goes: to the place of the last jump by the same key again, to
    /// his own by a small letter, and nowhere by any other.
    pub(super) fn after(mark: char, code: KeyCode) -> Option<Self> {
        let square = mark == '`';
        match code {
            KeyCode::Char(again) if again == mark => Some(Jump::Before { square }),
            KeyCode::Char(letter) if letter.is_ascii_lowercase() => {
                Some(Jump::Named { letter, square })
            }
            _ => None,
        }
    }
}

/// The two keys that go to a mark: the last jump's by the same key
/// again, or his own by its letter.
const MARKS: [char; 2] = ['\'', '`'];

/// The key that names a mark of his own.
const NAMES: char = 'm';

impl Modes {
    /// What a key does among the places jumped from, where it's one
    /// of theirs. None where it's none, or the chord to the next
    /// cell that needs him, which goes there from a pair half pressed
    /// too.
    pub(super) fn jumping(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        count: Option<u32>,
        now: Instant,
    ) -> Option<Vec<Does>> {
        if keys::asks_next(key) {
            return None;
        }
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let control = key.modifiers == KeyModifiers::CONTROL;
        let times = count.unwrap_or(1);
        let mark = first.filter(|first| MARKS.contains(first));
        let names = first == Some(NAMES);
        let small = |letter: &char| plain && letter.is_ascii_lowercase();
        let goes = |key: &char| plain && MARKS.contains(key);
        let jump = match (mark, key.code) {
            (Some(mark), code) => {
                let Some(to) = Jump::after(mark, code).filter(|_| plain) else {
                    self.spends(mark, code, &named(key));
                    return Some(vec![]);
                };
                to
            }
            (None, KeyCode::Char(by)) if names && (small(&by) || goes(&by)) => {
                return Some(vec![Does::Mark(Some(by).filter(small))]);
            }
            (None, code) if names => {
                self.spends(NAMES, code, &named(key));
                return Some(vec![]);
            }
            _ if first.is_some() => return None,
            (None, KeyCode::Char(waits)) if goes(&waits) || (plain && waits == NAMES) => {
                self.waits_on(waits, None, now);
                return Some(vec![]);
            }
            (None, KeyCode::Char('o')) if control => Jump::Walk { back: true, times },
            (None, KeyCode::Char('i')) if control => Jump::Walk { back: false, times },
            (None, KeyCode::Tab) if key.modifiers.is_empty() => Jump::Walk { back: false, times },
            _ => return None,
        };
        Some(vec![Does::Jump(jump)])
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::Event;

    use super::super::tests::{letter, normal, noted};
    use super::super::{Motion, Span};
    use super::*;
    use crate::pressed::{ALT, CONTROL, NONE, key, pressed};

    fn held(letter: char) -> Event {
        key(KeyCode::Char(letter), CONTROL)
    }

    const BACK: Does = Does::Jump(Jump::Walk {
        back: true,
        times: 1,
    });
    const ON: Does = Does::Jump(Jump::Walk {
        back: false,
        times: 1,
    });

    #[test]
    fn control_o_and_control_i_walk_the_places_jumped_from_a_count_that_many() {
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[held('o')]), [BACK]);
        assert_eq!(pressed(&mut modes, &[held('i')]), [ON]);
        // Tab is Ctrl+I where the terminal says it so.
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Tab, NONE)]), [ON]);
        let counted = [letter('3'), held('o')];
        let thrice = Jump::Walk {
            back: true,
            times: 3,
        };
        assert_eq!(pressed(&mut modes, &counted), [Does::Jump(thrice)]);
        let counted = [letter('1'), letter('2'), held('i')];
        let twelve = Jump::Walk {
            back: false,
            times: 12,
        };
        assert_eq!(pressed(&mut modes, &counted), [Does::Jump(twelve)]);
        // The count was that key's alone.
        assert_eq!(pressed(&mut modes, &[held('o')]), [BACK]);
        assert_eq!(noted(&modes), [""; 0], "a walk said something");
        // With Shift held a Tab is no Ctrl+I, nor is O with Alt.
        let other = [key(KeyCode::Tab, KeyModifiers::SHIFT)];
        assert_eq!(pressed(&mut modes, &other), [], "Shift+Tab");
        assert_eq!(
            pressed(&mut modes, &[key(KeyCode::Char('o'), ALT)]),
            [],
            "Alt+O"
        );
    }

    #[test]
    fn a_mark_s_key_twice_goes_to_the_place_the_last_jump_was_made_from() {
        let mut modes = normal();
        for (mark, square) in [('\'', false), ('`', true)] {
            assert_eq!(pressed(&mut modes, &[letter(mark)]), [], "{mark} alone");
            // Nothing is said of the key waiting, as his editor
            // says nothing of it.
            assert_eq!(noted(&modes), [""; 0], "{mark} was said while it waits");
            assert_eq!(
                pressed(&mut modes, &[letter(mark)]),
                [Does::Jump(Jump::Before { square })],
                "{mark} twice"
            );
            assert_eq!(noted(&modes), [""; 0], "{mark} twice said something");
            // Nothing waits after it, and a count before it is spent.
            let counted = [letter('4'), letter(mark), letter(mark), letter('j')];
            assert_eq!(
                pressed(&mut modes, &counted),
                [
                    Does::Jump(Jump::Before { square }),
                    Does::Go(Motion::Down, 1)
                ],
                "4 {mark} {mark} j"
            );
        }
    }

    #[test]
    fn any_other_key_after_a_mark_s_is_spent_with_it_and_escape_says_nothing() {
        let mut modes = normal();
        for (mark, other) in [
            ('\'', 'A'),
            ('`', 'Z'),
            ('\'', '`'),
            ('`', '\''),
            ('\'', '.'),
            ('m', 'A'),
            ('m', '['),
            ('m', '.'),
        ] {
            assert_eq!(pressed(&mut modes, &[letter(mark), letter(other)]), []);
            let said = format!("{mark} {other} not here");
            assert_eq!(noted(&modes), [said.as_str(), "i types", ":q closes"]);
            // Both are spent: the next key is its own.
            assert_eq!(
                pressed(&mut modes, &[letter('j')]),
                [Does::Go(Motion::Down, 1)]
            );
        }
        let ctrl = [letter('\''), held('o')];
        assert_eq!(pressed(&mut modes, &ctrl), [], "Ctrl+O after a mark's key");
        assert_eq!(noted(&modes), ["' Ctrl+o not here", "i types", ":q closes"]);
        let escaped = [letter('`'), key(KeyCode::Esc, NONE)];
        assert_eq!(
            pressed(&mut modes, &escaped),
            [],
            "Escape after a mark's key"
        );
        assert_eq!(noted(&modes), [""; 0], "Escape said something");
        // The chord to the next cell that needs him goes there from a
        // mark half pressed, and says nothing of it.
        let next = key(KeyCode::Char('n'), ALT);
        assert_eq!(pressed(&mut modes, &[letter('\''), next]), [Does::Next]);
        assert_eq!(noted(&modes), [""; 0], "it was said not to be here");
        // And a key of the walk makes no pair with another's first.
        assert_eq!(
            pressed(&mut modes, &[letter('g'), held('o')]),
            [],
            "g Ctrl+O"
        );
        assert_eq!(noted(&modes), ["g Ctrl+o not here", "i types", ":q closes"]);
    }

    #[test]
    fn m_and_a_small_letter_names_a_mark_and_a_mark_s_key_and_the_letter_goes_to_it() {
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[letter('m')]), [], "m alone");
        assert_eq!(noted(&modes), [""; 0], "m was said while it waits");
        assert_eq!(pressed(&mut modes, &[letter('a')]), [Does::Mark(Some('a'))]);
        assert_eq!(noted(&modes), [""; 0], "a mark named said something");
        for (mark, square) in [('\'', false), ('`', true)] {
            let named = Does::Jump(Jump::Named {
                letter: 'z',
                square,
            });
            assert_eq!(pressed(&mut modes, &[letter(mark), letter('z')]), [named]);
            // After `m` the key keeps where he stands as a jump's.
            let kept = [letter('m'), letter(mark)];
            assert_eq!(pressed(&mut modes, &kept), [Does::Mark(None)]);
            // A count before either is spent, and nothing waits after.
            let counted = [letter('3'), letter(mark), letter('a'), letter('j')];
            let to = Does::Jump(Jump::Named {
                letter: 'a',
                square,
            });
            assert_eq!(
                pressed(&mut modes, &counted),
                [to, Does::Go(Motion::Down, 1)]
            );
        }
        let counted = [letter('3'), letter('m'), letter('b'), letter('j')];
        assert_eq!(
            pressed(&mut modes, &counted),
            [Does::Mark(Some('b')), Does::Go(Motion::Down, 1)]
        );
        // A letter with Ctrl held is no letter of a mark.
        assert_eq!(pressed(&mut modes, &[letter('m'), held('a')]), []);
        assert_eq!(noted(&modes), ["m Ctrl+a not here", "i types", ":q closes"]);
        assert_eq!(pressed(&mut modes, &[letter('`'), held('a')]), []);
        assert_eq!(noted(&modes), ["` Ctrl+a not here", "i types", ":q closes"]);
        let escaped = [letter('m'), key(KeyCode::Esc, NONE)];
        assert_eq!(pressed(&mut modes, &escaped), [], "Escape after m");
        assert_eq!(noted(&modes), [""; 0], "Escape said something");
    }

    #[test]
    fn y_and_a_mark_s_key_copy_up_to_the_place_a_letter_or_the_key_again_names() {
        let mut modes = normal();
        let down = [Does::Go(Motion::Down, 1)];
        for (mark, square) in [('\'', false), ('`', true)] {
            let waits = [letter('y'), letter(mark)];
            assert_eq!(pressed(&mut modes, &waits), [], "y {mark} alone");
            assert_eq!(noted(&modes), [""; 0], "y {mark} was said while it waits");
            assert!(!modes.flashes(), "y {mark} that waits lit something");
            let before = Does::YanksTo(Jump::Before { square });
            assert_eq!(pressed(&mut modes, &[letter(mark)]), [before]);
            assert_eq!(noted(&modes), [""; 0], "y {mark} twice still said");
            assert!(modes.flashes(), "what y {mark} twice copied isn't lit");
            // A count on either side of the y is spent, as one before
            // a mark's key is, and nothing waits after.
            let counted = "2y3".chars().chain([mark, 'q', 'j']).map(letter);
            let named = Does::YanksTo(Jump::Named {
                letter: 'q',
                square,
            });
            let counted: Vec<Event> = counted.collect();
            assert_eq!(pressed(&mut modes, &counted), [named, down[0].clone()]);
            // Any other key after the two is spent with them and said.
            let other = if square { '\'' } else { '`' };
            for (after, said) in [
                (letter('A'), "A".to_owned()),
                (letter(other), other.to_string()),
                (held('a'), "Ctrl+a".to_owned()),
            ] {
                assert_eq!(
                    pressed(&mut modes, &[waits[0].clone(), waits[1].clone(), after]),
                    []
                );
                assert_eq!(noted(&modes)[0], format!("y {mark} {said} not here"));
                assert_eq!(pressed(&mut modes, &[letter('j')]), down);
            }
            // Escape lets them go and says nothing.
            let escaped = [letter('y'), letter(mark), key(KeyCode::Esc, NONE)];
            assert_eq!(pressed(&mut modes, &escaped), [], "Escape after y {mark}");
            assert_eq!(noted(&modes), [""; 0], "Escape said something");
            assert_eq!(pressed(&mut modes, &[letter('j')]), down);
        }
    }

    #[test]
    fn a_selection_s_end_goes_with_each_of_them() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        assert_eq!(
            pressed(&mut modes, &[letter('m'), letter('a')]),
            [Does::Mark(Some('a'))]
        );
        let named = Does::Jump(Jump::Named {
            letter: 'a',
            square: true,
        });
        assert_eq!(pressed(&mut modes, &[letter('`'), letter('a')]), [named]);
        assert_eq!(pressed(&mut modes, &[held('o')]), [BACK]);
        assert_eq!(
            pressed(&mut modes, &[letter('2'), held('i')]).len(),
            1,
            "2 Ctrl+I"
        );
        let before = Does::Jump(Jump::Before { square: false });
        assert_eq!(pressed(&mut modes, &[letter('\''), letter('\'')]), [before]);
        assert_eq!(modes.selects(), Some(Span::Letters), "the selection ended");
        // A key that makes no pair is said with what ends a selection.
        assert_eq!(pressed(&mut modes, &[letter('`'), letter('X')]), []);
        assert_eq!(noted(&modes), ["` X not here", "y yanks", "Esc ends"]);
    }
}
