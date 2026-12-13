//! Where the caret stands in a line he types, and the keys that
//! move it and edit there: a command after its colon, a place asked
//! for, a pattern sought. Until now the caret stood at the line's
//! end and nowhere else, so a letter wrong at the start of a long
//! sprout was mended by erasing all that followed it. His editor's
//! command line moves through what's typed, and so does this one, by
//! that line's own keys (`:help cmdline-editing`), each held to what
//! Neovim 0.12 does with it:
//!
//! - Left and Right go a letter; with Shift or Ctrl held, a word:
//!   left to where a word begins, right to where one ends.
//! - Home and Ctrl+B go to the line's start, End and Ctrl+E to its
//!   end.
//! - A letter is typed at the caret, and what follows it stays.
//! - Backspace and Ctrl+H erase the letter before the caret, Ctrl+W
//!   the word before it and Ctrl+U all before it; none takes what
//!   follows the caret, and at the line's start each does nothing.
//! - Delete erases the letter under the caret, or at the line's end
//!   the one before it.
//!
//! On a line with nothing typed Backspace, Ctrl+H and Delete leave
//! it, as there ([`leaves`]); the modes do that, since what leaving
//! means is each line's own.
//!
//! The caret is kept as how many letters stand after it, so a line
//! written whole in its place, by Tab or by Up, has it at its end
//! once the count is nought, and one shorter than the count has it
//! at its start.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// How far into what's typed its last word begins, the spaces after
/// it its own: what Ctrl+W erases back to, as in his shell.
fn word_start(typed: &str) -> usize {
    typed.trim_end().rfind(' ').map_or(0, |space| space + 1)
}

/// Takes the last word off what's typed.
pub(super) fn word_back(typed: &mut String) {
    typed.truncate(word_start(typed));
}

/// Where the caret stands in what's typed: before this many of its
/// last letters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Caret(usize);

/// Whether a key erases a letter: on a line with nothing typed it
/// leaves the line instead, as his editor's does.
pub(super) fn leaves(key: &KeyEvent) -> bool {
    let control = key.modifiers == KeyModifiers::CONTROL;
    matches!(key.code, KeyCode::Backspace | KeyCode::Delete)
        || (control && key.code == KeyCode::Char('h'))
}

/// How far into `typed` a word's key to the left goes from its end:
/// a letter at least, and on until a space is behind it.
fn word_left(typed: &str) -> usize {
    let mut before = typed.char_indices().rev();
    let mut at = before.next().map_or(0, |(at, _)| at);
    for (next, letter) in before {
        if letter == ' ' {
            break;
        }
        at = next;
    }
    at
}

/// How far into `typed` a word's key to the right goes from its
/// start: a letter at least, and on until a space is under it.
fn word_right(typed: &str) -> usize {
    let mut letters = typed.char_indices().skip(1);
    letters
        .find(|(_, letter)| *letter == ' ')
        .map_or(typed.len(), |(at, _)| at)
}

impl Caret {
    /// How many letters of what's typed stand after the caret.
    pub fn behind(self) -> usize {
        self.0
    }

    /// Puts the caret at the line's end, where a line just opened
    /// or written whole has it.
    pub(super) fn ends(&mut self) {
        self.0 = 0;
    }

    /// How far into `typed` the caret stands.
    pub(super) fn at(self, typed: &str) -> usize {
        let after = typed.char_indices().rev().take(self.0);
        after.last().map_or(typed.len(), |(at, _)| at)
    }

    /// Takes a key that moves the caret or edits the line at it:
    /// whether it changed what's typed, and none where it's no key
    /// of the line's.
    pub(super) fn edits(&mut self, typed: &mut String, key: &KeyEvent) -> Option<bool> {
        let control = key.modifiers == KeyModifiers::CONTROL;
        let by_word = control || key.modifiers == KeyModifiers::SHIFT;
        let bare = key.modifiers.is_empty();
        let at = self.at(typed);
        let (before, after) = typed.split_at(at);
        let letter_before = before.char_indices().next_back().map_or(0, |(at, _)| at);
        let letter_after = at + after.chars().next().map_or(0, char::len_utf8);
        let goes = match key.code {
            KeyCode::Left if by_word => Some(word_left(before)),
            KeyCode::Right if by_word => Some(at + word_right(after)),
            KeyCode::Left if bare => Some(letter_before),
            KeyCode::Right if bare => Some(letter_after),
            KeyCode::Home if bare => Some(0),
            KeyCode::End if bare => Some(typed.len()),
            KeyCode::Char('b') if control => Some(0),
            KeyCode::Char('e') if control => Some(typed.len()),
            _ => None,
        };
        if let Some(to) = goes {
            self.0 = typed[to..].chars().count();
            return Some(false);
        }
        let erased = match key.code {
            KeyCode::Delete if !after.is_empty() => {
                self.0 -= 1;
                at..letter_after
            }
            _ if leaves(key) => letter_before..at,
            KeyCode::Char('w') if control => word_start(before)..at,
            KeyCode::Char('u') if control => 0..at,
            // A letter is typed held with nothing but Shift: held
            // with more it's a key the line doesn't list.
            KeyCode::Char(letter) if key.modifiers.difference(KeyModifiers::SHIFT).is_empty() => {
                typed.insert(at, letter);
                return Some(true);
            }
            _ => return None,
        };
        let changed = !erased.is_empty();
        typed.replace_range(erased, "");
        Some(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pressed::{CONTROL, NONE, SHIFT};

    /// A line as `typed`, the caret at its end, after `keys`: how it
    /// reads, with `|` where the caret stands.
    fn after(typed: &str, keys: &[KeyEvent]) -> String {
        let (mut typed, mut caret) = (typed.to_owned(), Caret::default());
        for key in keys {
            caret.edits(&mut typed, key);
        }
        let at = caret.at(&typed);
        format!("{}|{}", &typed[..at], &typed[at..])
    }

    fn control(letter: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(letter), CONTROL)
    }

    const LEFT: KeyEvent = KeyEvent::new(KeyCode::Left, NONE);
    const RIGHT: KeyEvent = KeyEvent::new(KeyCode::Right, NONE);

    #[test]
    fn the_arrows_go_a_letter_and_home_and_end_to_the_line_s_ends() {
        assert_eq!(after("ab cd", &[]), "ab cd|", "a line opens at its end");
        assert_eq!(after("ab cd", &[LEFT, LEFT]), "ab |cd");
        assert_eq!(after("ab cd", &[LEFT, LEFT, RIGHT]), "ab c|d");
        // Neither goes past an end of the line.
        assert_eq!(after("ab", &[LEFT, LEFT, LEFT]), "|ab");
        assert_eq!(after("ab", &[RIGHT]), "ab|");
        let home = KeyEvent::new(KeyCode::Home, NONE);
        let end = KeyEvent::new(KeyCode::End, NONE);
        assert_eq!(after("ab cd", &[home]), "|ab cd");
        assert_eq!(after("ab cd", &[home, end]), "ab cd|");
        assert_eq!(after("ab cd", &[control('b')]), "|ab cd");
        assert_eq!(
            after("ab cd", &[LEFT, control('b'), control('e')]),
            "ab cd|"
        );
        // A letter of more bytes than one is one letter.
        assert_eq!(
            after("h\u{e9}llo", &[LEFT, LEFT, LEFT, LEFT]),
            "h|\u{e9}llo"
        );
        assert_eq!(
            after("h\u{e9}llo", &[control('b'), RIGHT, RIGHT]),
            "h\u{e9}|llo"
        );
        // An arrow held with what means nothing here moves nothing.
        let alt = KeyEvent::new(KeyCode::Left, KeyModifiers::ALT);
        let (mut typed, mut caret) = ("ab".to_owned(), Caret::default());
        assert_eq!(
            caret.edits(&mut typed, &alt),
            None,
            "Alt+Left was the line's"
        );
        assert_eq!(caret.behind(), 0, "Alt+Left moved the caret");
    }

    #[test]
    fn shift_or_ctrl_with_an_arrow_goes_a_word_as_his_editor_s_line_does() {
        // Neovim 0.12 on `:ab  cd ef`, by getcmdpos(): Shift+Left
        // from the end stands at 8, 5, 4 and 1, and Shift+Right from
        // there at 3, 4, 7 and 10.
        let line = "ab  cd ef";
        let left = KeyEvent::new(KeyCode::Left, SHIFT);
        let right = KeyEvent::new(KeyCode::Right, SHIFT);
        let lefts = ["ab  cd |ef", "ab  |cd ef", "ab | cd ef", "|ab  cd ef"];
        for (many, stands) in lefts.iter().enumerate() {
            assert_eq!(after(line, &vec![left; many + 1]), *stands, "{many} left");
        }
        let rights = ["ab|  cd ef", "ab | cd ef", "ab  cd| ef", "ab  cd ef|"];
        for (many, stands) in rights.iter().enumerate() {
            let keys = [vec![control('b')], vec![right; many + 1]].concat();
            assert_eq!(after(line, &keys), *stands, "{many} right");
        }
        // Ctrl goes as Shift does, and neither past an end.
        let keys = [
            KeyEvent::new(KeyCode::Left, CONTROL),
            KeyEvent::new(KeyCode::Right, CONTROL),
        ];
        assert_eq!(after(line, &keys[..1]), "ab  cd |ef");
        assert_eq!(after(line, &keys), "ab  cd ef|");
        assert_eq!(after("ab", &[left, left]), "|ab");
        assert_eq!(after("ab", &[right]), "ab|");
    }

    #[test]
    fn a_letter_is_typed_at_the_caret_and_the_erasing_keys_take_what_s_before_it() {
        let x = KeyEvent::new(KeyCode::Char('X'), SHIFT);
        assert_eq!(after("ab", &[LEFT, x]), "aX|b");
        assert_eq!(after("ab", &[control('b'), x]), "X|ab");
        let backspace = KeyEvent::new(KeyCode::Backspace, NONE);
        assert_eq!(after("ab cd", &[LEFT, backspace]), "ab |d");
        assert_eq!(after("ab cd", &[LEFT, control('h')]), "ab |d");
        // Neovim 0.12: Ctrl+W before ` ef` of `:ab cd ef` leaves
        // `ab  ef`, and before `cd ef` leaves `cd ef`; Ctrl+U takes
        // all before the caret.
        let three = [LEFT; 3];
        assert_eq!(
            after("ab cd ef", &[&three[..], &[control('w')]].concat()),
            "ab | ef"
        );
        let five = [LEFT; 5];
        assert_eq!(
            after("ab cd ef", &[&five[..], &[control('w')]].concat()),
            "|cd ef"
        );
        assert_eq!(
            after("ab cd ef", &[&three[..], &[control('u')]].concat()),
            "| ef"
        );
        // At the line's start none erases anything, and each is the
        // line's key all the same.
        for erases in [backspace, control('h'), control('w'), control('u')] {
            let (mut typed, mut caret) = ("ab".to_owned(), Caret::default());
            caret.edits(&mut typed, &control('b'));
            assert_eq!(caret.edits(&mut typed, &erases), Some(false), "{erases:?}");
            assert_eq!((typed.as_str(), caret.behind()), ("ab", 2), "{erases:?}");
        }
        // What changes the line says so, and what moves in it doesn't.
        let (mut typed, mut caret) = ("ab".to_owned(), Caret::default());
        assert_eq!(caret.edits(&mut typed, &LEFT), Some(false), "a move");
        assert_eq!(caret.edits(&mut typed, &x), Some(true), "a letter");
        assert_eq!(
            caret.edits(&mut typed, &backspace),
            Some(true),
            "an erasing"
        );
        assert_eq!(
            caret.edits(&mut typed, &control('x')),
            None,
            "no key of its"
        );
        assert_eq!(
            caret.edits(&mut typed, &KeyEvent::new(KeyCode::Tab, NONE)),
            None,
            "Tab"
        );
    }

    #[test]
    fn delete_takes_the_letter_under_the_caret_or_the_one_before_at_the_line_s_end() {
        // Neovim 0.12 on `:ab cd`, two to the left: `ab d`, `ab `,
        // then at the end `ab` and `a`.
        let delete = KeyEvent::new(KeyCode::Delete, NONE);
        let mut keys = vec![LEFT, LEFT];
        for reads in ["ab |d", "ab |", "ab|", "a|"] {
            keys.push(delete);
            assert_eq!(after("ab cd", &keys), reads);
        }
        assert_eq!(after("w\u{f6}rld", &[control('b'), RIGHT, delete]), "w|rld");
    }

    #[test]
    fn a_line_written_shorter_than_the_caret_was_far_has_it_at_its_start() {
        let (mut typed, mut caret) = ("ab cd ef".to_owned(), Caret::default());
        caret.edits(&mut typed, &control('b'));
        assert_eq!(caret.at("q"), 0, "past the start of a shorter line");
        assert_eq!(caret.at(""), 0, "in a line with nothing typed");
        caret.ends();
        assert_eq!(caret.at("quit"), 4, "not at the end once put there");
        // The keys that erase leave a line with nothing typed.
        let left = [
            KeyEvent::new(KeyCode::Backspace, NONE),
            KeyEvent::new(KeyCode::Delete, NONE),
            control('h'),
        ];
        assert!(left.iter().all(leaves), "one of {left:?} erased nothing");
        assert!(!leaves(&control('w')), "Ctrl+W left a line");
        assert!(
            !leaves(&KeyEvent::new(KeyCode::Char('h'), NONE)),
            "h left a line"
        );
    }
}
