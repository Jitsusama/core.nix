//! The keys that move Normal's cursor, each Vim's own for it, apart
//! from the rest of Normal's keys since that file is long.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The letters that move Normal's cursor, each Vim's own for it.
const MOVES: &str = "hjklwbeWBE0^$}{%+-_|";

/// The letter of a key that moves Normal's cursor: one of `MOVES`,
/// or an arrow, which is its letter's motion wherever the letter
/// moves, as Vim's is: Left is `h`, Down `j`, Up `k` and Right `l`,
/// after a count, while he selects and after `y` alike. Joel types
/// Colemak Mod-DH, where those four letters sit on no row of their
/// own (2026-12-10: "hjkl really don't work for me"). An arrow held
/// with any other key is none of them, as Vim's Shift and Ctrl with
/// one go by words, and one typed where a letter is waited for, as
/// after `f` or `m`, is no letter. The keys beside the arrows are
/// their letters so too, as his editor's are: Backspace is `h`,
/// Home `0` and End `$` (his portal's journal of 11 December 2026
/// holds Backspace twice said not to be here).
pub(super) fn moving(key: &KeyEvent) -> Option<char> {
    let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
    let alone = key.modifiers.is_empty();
    match key.code {
        KeyCode::Char(letter) if plain && MOVES.contains(letter) => Some(letter),
        KeyCode::Left | KeyCode::Backspace if alone => Some('h'),
        KeyCode::Down if alone => Some('j'),
        KeyCode::Up if alone => Some('k'),
        KeyCode::Right if alone => Some('l'),
        KeyCode::Home if alone => Some('0'),
        KeyCode::End if alone => Some('$'),
        _ => None,
    }
}
