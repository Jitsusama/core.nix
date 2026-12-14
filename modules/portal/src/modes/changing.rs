//! Keys that would change the text, over a cell's screen, which
//! nothing here can change: each says what his editor says of one
//! in a buffer it can't change, a terminal's among them, and does
//! nothing (Joel, 2026-12-12: "various edge cases of invalid inputs
//! and shit look way different … from what my neovim config looks
//! like"). It was said not to be here, with two keys to press in
//! its place, which his editor says of no key.
//!
//! A key that changes by itself says it at once: `x`, `D`, `J`,
//! `u` and their like, and Delete, alone or with Ctrl, which is
//! his editor's `x` (after a count it's the count's: modes.rs).
//! `r` waits for its letter first, and an
//! operator, `d`, `c`, `<`, `>` or `=`, for what it would work on,
//! by the keys `y` waits for (yanking.rs), so `dw` moves no cursor
//! and `cc` types nothing. Over a selection an operator has what
//! to work on already: it says it at once and the selection ends,
//! as his editor's does. Escape lets a key that waits go and says
//! nothing.
//!
//! `o` and `O` are apart: his editor says they change nothing in
//! a terminal's buffer, and here they begin typing, as each of
//! its keys that begins typing on a line does (modes.rs). Over a
//! selection `O` still says it changes nothing, where his
//! editor's goes to the selection's other end.
//!
//! `p` and `P` are apart: over a terminal his editor's put changes
//! no text, it types the register into what runs there, a count
//! before it that often. Here the register is the clipboard where
//! he is, as his editor is set, so what he copied goes into the
//! cell and Normal is never left (puts.neovim.txt, read by
//! chords.rs). Over a selection his editor says it can't change
//! what is selected, and so does this, which then puts nothing
//! and ends the selection as every other change asked over one
//! does; his editor puts all the same and leaves it standing.
//!
//! Ctrl+V is `p` here, which his editor's is not: there it
//! begins a selection by columns, and here it is the chord he
//! pastes by with the keys the cell's. Pressed with the keys the
//! window's it said it wasn't here, so a paste went or was
//! refused by who had the keys (Joel, 2026-12-12: "ctrl-v does
//! nothing. we need this to work regardless of where the cell
//! is"). Over a selection it says what `p` says there, and
//! ends it.
//!
//! The words and the keys are held to Neovim's own
//! (changes.neovim.txt, read by chords.rs): a terminal buffer of
//! Neovim 0.12.6 with no configuration, the keys fed as typed.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Modes};

/// What his editor says of a change to a buffer that takes none.
const UNCHANGED: &str = "E21: Cannot make changes, 'modifiable' is off";

/// Vim's keys that change the text with no key after them.
const ALONE: &str = "xXDCsSOJu~RU&";

/// Vim's operators that change what they work on.
const OPERATORS: &str = "dc<>=";

impl Modes {
    /// Says that the change asked for can't be made, in his
    /// editor's words, and ends a selection, as asking one of his
    /// editor ends it.
    pub(crate) fn changes_nothing(&mut self) {
        self.selects = None;
        self.note = Some(vec![UNCHANGED.to_owned()]);
    }

    /// Whether a key begins an operator that waits for what to
    /// work on: `y`, and one that would change it where nothing is
    /// selected for it to work on at once.
    pub(super) fn operates(&self, key: char) -> bool {
        key == 'y' || (self.selects.is_none() && OPERATORS.contains(key))
    }

    /// What a key that would change the text does, which is
    /// nothing: it's said, once the key has all it waits for. A
    /// put is asked of the window, `count` times over, but over a
    /// selection, where it's said as any change is. None where
    /// the key is none of them.
    pub(super) fn changing(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        count: Option<u32>,
        now: Instant,
    ) -> Option<Vec<Does>> {
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let control = key.modifiers == KeyModifiers::CONTROL;
        match (first, key.code) {
            // Escape lets an `r` that waits go, and says nothing.
            (Some('r'), KeyCode::Esc) => {}
            (Some('r'), _) => self.changes_nothing(),
            (None, KeyCode::Char('r')) if plain => self.waits_on('r', None, now),
            (None, KeyCode::Char(alone)) if plain && ALONE.contains(alone) => {
                self.changes_nothing();
            }
            (None, KeyCode::Char('v')) if control && self.selects.is_none() => {
                return Some(vec![Does::Puts(count.unwrap_or(1))]);
            }
            (None, KeyCode::Char('r' | 'a' | 'x' | 'v')) if control => self.changes_nothing(),
            (None, KeyCode::Char('p' | 'P')) if plain && self.selects.is_none() => {
                return Some(vec![Does::Puts(count.unwrap_or(1))]);
            }
            (None, KeyCode::Char('p' | 'P')) if plain => self.changes_nothing(),
            (None, KeyCode::Delete) if control || key.modifiers.is_empty() => {
                self.changes_nothing();
            }
            // Only over a selection: with none an operator waits,
            // and is `y`'s to hear before it comes here.
            (None, KeyCode::Char(works)) if plain && OPERATORS.contains(works) => {
                self.changes_nothing();
            }
            _ => return None,
        }
        Some(vec![])
    }
}
