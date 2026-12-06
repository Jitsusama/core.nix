//! Keys as a terminal says them pressed, for the tests: one made from
//! its code and what's held with it, and several pressed in turn on the
//! portal's modes, so every test that presses a key presses it one way.

use std::time::Instant;

use alacritty_terminal::term::TermMode;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

use crate::modes::{Does, Modes};

pub const NONE: KeyModifiers = KeyModifiers::NONE;
pub const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
pub const CONTROL: KeyModifiers = KeyModifiers::CONTROL;
pub const ALT: KeyModifiers = KeyModifiers::ALT;

pub fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
    Event::Key(KeyEvent::new(code, modifiers))
}

/// Presses each key in turn, all at one instant, on a cell that asked
/// its terminal for nothing, and gives what they did.
pub fn pressed(modes: &mut Modes, keys: &[Event]) -> Vec<Does> {
    let now = Instant::now();
    keys.iter()
        .flat_map(|key| modes.take(key, TermMode::empty(), now))
        .collect()
}
