//! The keys that move Normal's view, each Vim's own for it, apart
//! from the rest of Normal's keys since that file is long. His
//! editor pages by Shift+Down and Shift+Up as it does by Page Down
//! and Page Up (paged.neovim.txt, what Neovim 0.12.6 with no
//! configuration did by each), and here both said they weren't
//! here: he pressed the two in turn over a session, to move through
//! it, and nothing moved.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Move, Put};

/// Where a key that moves normal's view moves it, as Vim's own do,
/// or takes the cursor to in the view as it stands: to a row a count
/// names from its first or its last. A count before `G` names a line
/// of the screen's, as one before `g g` does, and one before Ctrl+E
/// or Ctrl+Y is that many lines. One before Ctrl+F or Ctrl+B is
/// that many screens, as before Page Down or Page Up and before
/// Shift+Down or Shift+Up, and one before Ctrl+D or Ctrl+U the
/// lines half a screen is, then and after. An arrow held with Shift
/// and anything more is no page.
pub(super) fn scrolls(key: &KeyEvent, count: Option<u32>) -> Option<Move> {
    let lines = i32::try_from(count.unwrap_or(1)).unwrap_or(i32::MAX);
    let control = key.modifiers == KeyModifiers::CONTROL;
    let shift = key.modifiers == KeyModifiers::SHIFT;
    let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
    match key.code {
        KeyCode::Char('G') if plain => Some(count.map_or(Move::Bottom, Move::Line)),
        KeyCode::Char('e') if control => Some(Move::Lines(-lines)),
        KeyCode::Char('y') if control => Some(Move::Lines(lines)),
        KeyCode::Char('d') if control => Some(count.map_or(HALF_ON, |_| Move::Along(-lines))),
        KeyCode::Char('u') if control => Some(count.map_or(HALF_BACK, |_| Move::Along(lines))),
        KeyCode::Char('f') if control => Some(Move::Screens(-lines)),
        KeyCode::Char('b') if control => Some(Move::Screens(lines)),
        KeyCode::PageDown => Some(Move::Screens(-lines)),
        KeyCode::PageUp => Some(Move::Screens(lines)),
        KeyCode::Down if shift => Some(Move::Screens(-lines)),
        KeyCode::Up if shift => Some(Move::Screens(lines)),
        // His editor's Ctrl+Home is its `g g`.
        KeyCode::Home if control => Some(Move::first(count)),
        KeyCode::Char(row) if plain => Put::of(row).map(|row| Move::Onto(row, count.unwrap_or(1))),
        _ => None,
    }
}

/// Half a screen on, and back, where no count says how many lines.
pub(super) const HALF_ON: Move = Move::Half { back: false };
const HALF_BACK: Move = Move::Half { back: true };

#[cfg(test)]
mod tests {
    use super::super::Does;
    use super::super::tests::{letter, normal, noted};
    use super::*;
    use crate::pressed::{key, pressed};

    /// What Neovim 0.12.6 with no configuration did by each key, a
    /// count before it or none, from one place in a window of ten
    /// rows: the window's first line and the cursor's before, and
    /// where each came to. The last rows are pressed while a
    /// selection is made, and say the mode each left him in.
    const PAGED: &str = include_str!("paged.neovim.txt");

    #[test]
    fn his_editor_pages_by_shift_and_an_arrow_as_by_its_own_keys_for_a_screen() {
        let came = |keys: String| {
            let keys = format!("{keys} ");
            PAGED.lines().find_map(|line| line.strip_prefix(&keys))
        };
        for (shifted, paged) in [("<S-Down>", "<C-f>"), ("<S-Up>", "<C-b>")] {
            for [before, after] in [["", " -"], ["", " 3"], ["v ", ""]] {
                let by = |key: &str| came(format!("{before}{key}{after}"));
                let asked = format!("{before}{shifted}{after}");
                assert!(by(shifted).is_some(), "his editor wasn't asked {asked}");
                assert_eq!(by(shifted), by(paged), "{asked} is no {paged} there");
            }
        }
    }

    #[test]
    fn shift_with_down_or_up_pages_a_screen_and_after_a_count_that_many() {
        let shift = KeyModifiers::SHIFT;
        let (down, up) = (key(KeyCode::Down, shift), key(KeyCode::Up, shift));
        let mut modes = normal();
        let keys = [
            down.clone(),
            up.clone(),
            letter('3'),
            down.clone(),
            letter('2'),
            up,
        ];
        let did = pressed(&mut modes, &keys);
        let screens = [-1, 1, -3, 2].map(Move::Screens);
        assert_eq!(did, screens.map(Does::Scroll), "no page by each");
        assert!(noted(&modes).is_empty(), "a page was said not to be here");
        // While he selects too, as his editor's stay in Visual.
        let did = pressed(&mut modes, &[letter('v'), down]);
        let paged = Does::Scroll(Move::Screens(-1));
        assert_eq!(did.last(), Some(&paged), "no page while he selects");
        assert!(modes.selects().is_some(), "a page ended his selection");
    }

    #[test]
    fn an_arrow_held_with_shift_and_more_is_no_page() {
        let more = KeyModifiers::SHIFT | KeyModifiers::CONTROL;
        for (code, name) in [(KeyCode::Down, "Down"), (KeyCode::Up, "Up")] {
            let mut modes = normal();
            let did = pressed(&mut modes, &[key(code, more)]);
            assert_eq!(did, [], "Ctrl+Shift+{name} paged");
            let said = format!("Ctrl+Shift+{name} not here");
            assert_eq!(noted(&modes), [said], "what Ctrl+Shift+{name} is said as");
        }
    }
}
