//! A key by the name a note says it in, where one that means
//! nothing there was pressed: the name the key map spells it by.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// A key by the name a note says it in, which is the name the key
/// map spells it by: what's held with it, then the key. A letter
/// says its own Shift, and a terminal says Shift+Tab as one key. A
/// note said "that key" of every key but a letter, alone or with
/// Ctrl (his journal of 2026-12-11 holds it ten times), which told
/// nobody what he had pressed; it says so now only of a key no key
/// map spells.
pub(crate) fn named(key: &KeyEvent) -> String {
    let name = match key.code {
        KeyCode::Char(' ') => "Space".to_owned(),
        KeyCode::Char(letter) => letter.to_string(),
        KeyCode::F(number) => format!("F{number}"),
        code => match spelled(code) {
            Some(name) => name.to_owned(),
            None => return "that key".to_owned(),
        },
    };
    let letter = matches!(key.code, KeyCode::Char(_));
    let shifted = key.code == KeyCode::BackTab || key.modifiers.contains(KeyModifiers::SHIFT);
    let held = [
        (key.modifiers.contains(KeyModifiers::CONTROL), "Ctrl+"),
        (key.modifiers.contains(KeyModifiers::ALT), "Alt+"),
        (key.modifiers.contains(KeyModifiers::SUPER), "Super+"),
        (shifted && !letter, "Shift+"),
    ];
    let held: String = held
        .iter()
        .filter_map(|(is, word)| is.then_some(*word))
        .collect();
    format!("{held}{name}")
}

/// A key that types no letter, by the name the key map spells.
fn spelled(code: KeyCode) -> Option<&'static str> {
    Some(match code {
        KeyCode::Enter => "Return",
        KeyCode::Esc => "Escape",
        KeyCode::Backspace => "Backspace",
        KeyCode::Tab | KeyCode::BackTab => "Tab",
        KeyCode::Delete => "Delete",
        KeyCode::Insert => "Insert",
        KeyCode::Home => "Home",
        KeyCode::End => "End",
        KeyCode::PageUp => "Page_Up",
        KeyCode::PageDown => "Page_Down",
        KeyCode::Up => "Up",
        KeyCode::Down => "Down",
        KeyCode::Left => "Left",
        KeyCode::Right => "Right",
        _ => return None,
    })
}
