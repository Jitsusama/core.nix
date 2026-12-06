//! The portal's own keys as the key map lists them: said once, in
//! `keys.toml` beside the crate, which the account's key map reads
//! (home.nix) and the portal reads as it builds. The float names the
//! leader's verbs by what the file says of them, and the tests here
//! press every chord it lists and every key it doesn't, so the list the
//! launcher shows and the keys the modes take can't part.

use std::sync::OnceLock;

/// The portal's keys, as the portal is built with them.
const KEYS: &str = include_str!("../keys.toml");

/// A key the leader takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verb {
    /// The letter pressed after the leader.
    pub key: char,
    /// The verb it's named by.
    pub verb: String,
    /// What the float says the verb does.
    pub says: String,
}

/// One key of the file, and a field of it by name where it says one.
fn said<'a>(key: &'a toml::Value, field: &str) -> Option<&'a str> {
    key.get(field).and_then(toml::Value::as_str)
}

/// Every key the file lists.
fn listed(keys: &str) -> Vec<toml::Value> {
    let keys: toml::Table = keys.parse().expect("the portal's keys are TOML");
    keys.get("key")
        .and_then(toml::Value::as_array)
        .cloned()
        .expect("the portal's keys list each as a key")
}

/// The keys the leader takes, in the file's order. A verb whose chord
/// isn't the leader and one letter, or that doesn't say what it does,
/// is a fault of the build, which the tests find before it ships.
fn read(keys: &str) -> Vec<Verb> {
    listed(keys)
        .iter()
        .filter_map(|key| {
            let verb = said(key, "verb")?;
            let chord = said(key, "chord").unwrap_or_default();
            let mut led = chord.strip_prefix("Space ").unwrap_or_default().chars();
            let (Some(letter), None) = (led.next(), led.next()) else {
                panic!("the verb {verb} isn't the leader and a letter: {chord}");
            };
            let says = said(key, "says")
                .unwrap_or_else(|| panic!("the verb {verb} doesn't say what it does"));
            Some(Verb {
                key: letter,
                verb: verb.to_owned(),
                says: says.to_owned(),
            })
        })
        .collect()
}

/// The keys the leader takes, each with its verb and what the float
/// says the verb does, in the order the float lists them.
pub fn verbs() -> &'static [Verb] {
    static VERBS: OnceLock<Vec<Verb>> = OnceLock::new();
    VERBS.get_or_init(|| read(KEYS))
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use alacritty_terminal::term::TermMode;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

    use super::*;
    use crate::modes::{Does, Mode, Modes};

    const NONE: KeyModifiers = KeyModifiers::NONE;
    const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
    const CONTROL: KeyModifiers = KeyModifiers::CONTROL;

    /// Where a key works, as the file says it.
    const CELL: &str = "while the cell has the keys";
    const FINDER: &str = "in the finder";
    const COMMAND: &str = "on the command line";
    const LINES: &str = "in the finder or on the command line";

    fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
        Event::Key(KeyEvent::new(code, modifiers))
    }

    /// One key of a chord as the key map spells it, as a terminal says
    /// it pressed: a capital alone is its letter with Shift, and a
    /// letter under Ctrl is said small.
    fn one(spelled: &str) -> Event {
        let mut parts: Vec<&str> = spelled.split('+').collect();
        let named = parts.pop().expect("a chord names a key");
        let held = parts.iter().fold(NONE, |held, modifier| {
            held | match *modifier {
                "Shift" => SHIFT,
                "Ctrl" => CONTROL,
                other => panic!("{spelled} holds {other}, which no key here does"),
            }
        });
        let mut letters = named.chars();
        match (named, letters.next(), letters.next()) {
            ("Escape", ..) => key(KeyCode::Esc, held),
            ("Return", ..) => key(KeyCode::Enter, held),
            ("Space", ..) => key(KeyCode::Char(' '), held),
            ("Backspace", ..) => key(KeyCode::Backspace, held),
            ("Page_Up", ..) => key(KeyCode::PageUp, held),
            ("Page_Down", ..) => key(KeyCode::PageDown, held),
            ("Up", ..) => key(KeyCode::Up, held),
            ("Down", ..) => key(KeyCode::Down, held),
            (_, Some(letter), None) if held.contains(CONTROL) => {
                key(KeyCode::Char(letter.to_ascii_lowercase()), held)
            }
            (_, Some(letter), None) if letter.is_uppercase() => {
                key(KeyCode::Char(letter), held | SHIFT)
            }
            (_, Some(letter), None) => key(KeyCode::Char(letter), held),
            _ => panic!("{spelled} names a key the tests can't press"),
        }
    }

    /// Each chord the file lists, as the keys pressed, and where it
    /// says the chord works.
    fn chords() -> Vec<(String, Vec<Event>, String)> {
        listed(KEYS)
            .iter()
            .map(|key| {
                let chord = said(key, "chord").expect("a key says its chord");
                assert!(
                    said(key, "does").is_some_and(|does| !does.is_empty()),
                    "{chord} doesn't say what it does"
                );
                (
                    chord.to_owned(),
                    chord.split(' ').map(one).collect(),
                    said(key, "when").unwrap_or_default().to_owned(),
                )
            })
            .collect()
    }

    fn press(modes: &mut Modes, keys: &[Event]) -> Vec<Does> {
        let now = Instant::now();
        keys.iter()
            .flat_map(|key| modes.take(key, TermMode::empty(), now))
            .collect()
    }

    /// The keys taken from the cell, with nothing waiting.
    fn normal() -> Modes {
        let mut modes = Modes::default();
        press(&mut modes, &[one("Shift+Escape")]);
        assert_eq!(modes.mode, Mode::Normal);
        modes
    }

    /// The finder open with two words typed, or the command line with
    /// its one command typed.
    fn on_a_line(opens: &str, typed: &str) -> Modes {
        let mut modes = normal();
        let keys: Vec<Event> = opens.split(' ').map(one).collect();
        press(&mut modes, &keys);
        let typed: Vec<Event> = typed
            .chars()
            .map(|letter| key(KeyCode::Char(letter), NONE))
            .collect();
        press(&mut modes, &typed);
        modes
    }

    /// Whether the note says a key isn't the portal's.
    fn refused(modes: &Modes) -> bool {
        modes.note.iter().flatten().any(|part| {
            part.ends_with("not here")
                || part.ends_with("does nothing")
                || part.starts_with("no command")
        })
    }

    /// Whether the keys did anything where they were pressed: something
    /// asked of the window, the mode changed, or what's typed on a line
    /// changed.
    fn took(mut modes: Modes, keys: &[Event]) -> bool {
        let before = modes.mode.clone();
        let did = press(&mut modes, keys);
        !refused(&modes) && (!did.is_empty() || modes.mode != before)
    }

    #[test]
    fn every_chord_the_key_map_lists_is_one_the_portal_takes_where_it_says() {
        let chords = chords();
        assert!(chords.len() > 30, "the file lists few keys: {chords:?}");
        for (chord, keys, when) in &chords {
            let takes = match when.as_str() {
                // Taken from the cell, a chord reaches it as nothing.
                CELL => {
                    let mut modes = Modes::default();
                    press(&mut modes, keys).is_empty() && modes.mode == Mode::Normal
                }
                FINDER => took(on_a_line("Space f", "gate room"), keys),
                COMMAND => took(on_a_line(":", "q"), keys),
                LINES => {
                    took(on_a_line("Space f", "gate room"), keys) && took(on_a_line(":", "q"), keys)
                }
                // Escape's work in Normal is that nothing more happens,
                // which the modes' own tests hold; here it cancels both
                // lines, and Normal doesn't say it isn't its key.
                "" if chord == "Escape" => {
                    let mut modes = normal();
                    press(&mut modes, keys);
                    !refused(&modes)
                        && took(on_a_line("Space f", ""), keys)
                        && took(on_a_line(":", ""), keys)
                }
                "" => took(normal(), keys),
                other => panic!("{chord} works {other}, which is nowhere the tests know"),
            };
            assert!(takes, "{chord} is listed {when:?} and isn't taken there");
        }
    }

    /// Every key a keyboard has that Normal could be asked to take: each
    /// character it types, each letter under Ctrl, and the keys with
    /// names.
    fn every_key() -> Vec<Event> {
        let typed = (' '..='~').map(|letter| {
            let held = if letter.is_uppercase() { SHIFT } else { NONE };
            key(KeyCode::Char(letter), held)
        });
        let controlled = ('a'..='z')
            .chain([' ', '\\'])
            .map(|letter| key(KeyCode::Char(letter), CONTROL));
        let named = [
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Tab,
            KeyCode::Backspace,
            KeyCode::Delete,
            KeyCode::Insert,
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::Home,
            KeyCode::End,
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::F(1),
        ]
        .map(|code| key(code, NONE));
        typed.chain(controlled).chain(named).collect()
    }

    #[test]
    fn normal_says_a_key_isn_t_here_exactly_where_the_key_map_lists_none_that_starts_so() {
        let chords = chords();
        let starts: Vec<&Event> = chords
            .iter()
            .filter(|(_, _, when)| when.is_empty())
            .map(|(_, keys, _)| &keys[0])
            .collect();
        for pressed in every_key() {
            let mut modes = normal();
            let did = press(&mut modes, std::slice::from_ref(&pressed));
            let listed = starts.contains(&&pressed);
            assert_eq!(
                refused(&modes),
                !listed,
                "{pressed:?}: listed {listed}, and Normal said {:?}",
                modes.note
            );
            assert!(
                listed || (did.is_empty() && modes.mode == Mode::Normal),
                "{pressed:?} is in no list and did {did:?}"
            );
        }
    }

    #[test]
    fn the_leader_takes_exactly_the_letters_the_key_map_lists_after_it() {
        let led: Vec<char> = verbs().iter().map(|verb| verb.key).collect();
        assert!(!led.is_empty(), "the leader has no verbs");
        for letter in 'a'..='z' {
            let mut modes = normal();
            let did = press(
                &mut modes,
                &[one("Space"), key(KeyCode::Char(letter), NONE)],
            );
            let listed = led.contains(&letter);
            assert_eq!(refused(&modes), !listed, "Space {letter}: {:?}", modes.note);
            assert_eq!(
                !did.is_empty() || modes.mode != Mode::Normal,
                listed,
                "Space {letter} did {did:?}"
            );
        }
    }

    #[test]
    fn a_verb_is_read_with_its_letter_and_what_the_float_says_of_it() {
        let read = read(
            "[[key]]\nchord = \"Space x\"\ndoes = \"Try it\"\nverb = \"try\"\nsays = \"it\"\n\
             [[key]]\nchord = \"x\"\ndoes = \"No verb\"\n",
        );
        let tried = Verb {
            key: 'x',
            verb: "try".to_owned(),
            says: "it".to_owned(),
        };
        assert_eq!(read, [tried]);
    }

    #[test]
    #[should_panic(expected = "the verb try isn't the leader and a letter: g x")]
    fn a_verb_the_leader_doesn_t_take_is_a_fault_of_the_build() {
        read("[[key]]\nchord = \"g x\"\ndoes = \"Try it\"\nverb = \"try\"\nsays = \"it\"\n");
    }
}
