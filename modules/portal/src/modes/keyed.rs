//! A key by the name a note says it in, where one that means
//! nothing there was pressed: the name the key map spells it by.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// A key by the name a note says it in, which is the name the key
/// map spells it by: what's held with it, then the key. A letter
/// says its own Shift, and a terminal says Shift+Tab as one key. A
/// note said "that key" of every key but a letter, alone or with
/// Ctrl (his journal of 2026-12-11 holds it ten times), which told
/// nobody what he had pressed; it says so now only of a key no key
/// map spells. Every key a terminal says is held is named, Hyper
/// and Meta among them: an arrow held with one of those two is no
/// motion, and a note that named the arrow alone said a key isn't
/// here that is (his journal of 2026-12-12 holds "Right not here").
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
        (key.modifiers.contains(KeyModifiers::HYPER), "Hyper+"),
        (key.modifiers.contains(KeyModifiers::META), "Meta+"),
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

#[cfg(test)]
mod tests {
    use super::super::tests::{normal, noted};
    use super::*;
    use crate::pressed::{key, pressed};

    #[test]
    fn a_key_held_with_hyper_or_meta_is_said_with_what_was_held() {
        let (hyper, meta) = (KeyModifiers::HYPER, KeyModifiers::META);
        let all = KeyModifiers::all();
        for (code, held, name) in [
            (KeyCode::Right, hyper, "Hyper+Right"),
            (KeyCode::Right, meta, "Meta+Right"),
            (KeyCode::Up, hyper | meta, "Hyper+Meta+Up"),
            (KeyCode::Char('x'), meta, "Meta+x"),
            (KeyCode::End, all, "Ctrl+Alt+Super+Hyper+Meta+Shift+End"),
        ] {
            // The arrow alone is its letter's motion, and held with
            // one of these it is no motion: the note says which.
            let mut modes = normal();
            let did = pressed(&mut modes, &[key(code, held)]);
            assert_eq!(did, [], "{name} did something");
            let said = format!("{name} not here");
            assert_eq!(noted(&modes)[0], said, "what {name} is said as");
        }
    }
}
