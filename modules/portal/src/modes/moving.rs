//! The keys that move Normal's cursor, each Vim's own for it, apart
//! from the rest of Normal's keys since that file is long. An arrow
//! is its letter, and one held with Shift or Ctrl is the letter his
//! editor takes it as (held.neovim.txt, what Neovim 0.12.6 with no
//! configuration did by each): by words with Left or Right, and with
//! Ctrl by lines as the bare arrow with Down or Up. Here each said it
//! wasn't here, where his hands go by the arrows and not the letters.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The letters that move Normal's cursor, each Vim's own for it.
const MOVES: &str = "hjklwbeWBE0^$}{%+-_|";

/// The letter of a key that moves Normal's cursor: one of `MOVES`,
/// or an arrow, which is its letter's motion wherever the letter
/// moves, as Vim's is: Left is `h`, Down `j`, Up `k` and Right `l`,
/// after a count, while he selects and after `y` alike. Joel types
/// Colemak Mod-DH, where those four letters sit on no row of their
/// own (2026-12-10: "hjkl really don't work for me"). Held with
/// Shift, Left is `b` and Right `w`; held with Ctrl they are `B` and
/// `W`, and Down and Up are `j` and `k` still. Shift with Down or Up
/// pages (scrolled.rs), an arrow held with anything more is none of
/// them, and one typed where a letter is waited for, as after `f`
/// or `m`, is no letter. The keys beside the arrows are their
/// letters so too, as his editor's are: Backspace is `h`, Home `0`
/// and End `$` (his portal's journal of 11 December 2026 holds
/// Backspace twice said not to be here).
pub(super) fn moving(key: &KeyEvent) -> Option<char> {
    let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
    let alone = key.modifiers.is_empty();
    let shift = key.modifiers == KeyModifiers::SHIFT;
    let control = key.modifiers == KeyModifiers::CONTROL;
    match key.code {
        KeyCode::Char(letter) if plain && MOVES.contains(letter) => Some(letter),
        KeyCode::Left | KeyCode::Backspace if alone => Some('h'),
        KeyCode::Down if alone || control => Some('j'),
        KeyCode::Up if alone || control => Some('k'),
        KeyCode::Right if alone => Some('l'),
        KeyCode::Left if shift => Some('b'),
        KeyCode::Right if shift => Some('w'),
        KeyCode::Left if control => Some('B'),
        KeyCode::Right if control => Some('W'),
        KeyCode::Home if alone => Some('0'),
        KeyCode::End if alone => Some('$'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // His editor takes some of these by words too. Here one stays no
    // key, said not to be here, until he is seen to press it.
    #[test]
    fn an_arrow_held_with_two_keys_is_no_letter() {
        let both = KeyModifiers::SHIFT | KeyModifiers::CONTROL;
        let shifted = KeyModifiers::SHIFT | KeyModifiers::ALT;
        let controlled = KeyModifiers::CONTROL | KeyModifiers::ALT;
        for held in [both, shifted, controlled] {
            for code in [KeyCode::Left, KeyCode::Right, KeyCode::Down, KeyCode::Up] {
                let letter = moving(&KeyEvent::new(code, held));
                assert_eq!(letter, None, "{code:?} held with {held:?}");
            }
        }
    }
}
