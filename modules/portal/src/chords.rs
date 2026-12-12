//! The portal's own keys as the key map lists them: said once, in
//! `keys.toml` beside the crate, which the account's key map reads
//! (home.nix) and the portal reads as it builds. The float names the
//! leader's verbs by what the file says of them, and the tests here
//! press every chord it lists and every key it doesn't, in each place
//! a key can be pressed, so the list the launcher shows and the keys
//! the modes take can't part.
//!
//! Long because those tests sit here beside the list they read, a
//! place a key can be pressed at a time.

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

/// Every key the file lists, in its order: its chord, what it does
/// and where it works, which the file leaves unsaid of Normal.
pub fn every() -> Vec<[String; 3]> {
    let owned = |key: &toml::Value, field| said(key, field).unwrap_or_default().to_owned();
    listed(KEYS)
        .iter()
        .map(|key| ["chord", "does", "when"].map(|field| owned(key, field)))
        .collect()
}

/// Where a key works that is taken from the cell, as the file says it.
const CELL: &str = "while the cell has the keys";

/// The first chord the file lists that takes the keys from the cell
/// and does nothing more, and that the terminal can be heard to press,
/// with Escape said as its key's cap says it. Escape itself is the
/// window's only where the terminal tells Shift+Escape from it, the
/// cell's own Escape then; elsewhere it stays the cell's and is not
/// the chord named.
fn taking(keys: &str, shift_escape: bool) -> Option<String> {
    listed(keys).iter().find_map(|key| {
        let chord = said(key, "chord")?;
        let takes = said(key, "when") == Some(CELL) && said(key, "goes").is_none();
        let heard = shift_escape || chord != "Escape";
        (takes && heard).then(|| chord.replace("Escape", "Esc"))
    })
}

/// The chord that gives Normal from inside a cell, as the portal's
/// line names it in Insert: the first listed that the window's terminal
/// delivers, which `shift_escape` says of Shift+Escape.
pub fn leaving(shift_escape: bool) -> Option<String> {
    taking(KEYS, shift_escape)
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use alacritty_terminal::term::TermMode;
    use crossterm::event::{Event, KeyCode};

    use super::*;
    use crate::modes::{
        Does, Fold, Jump, Letter, Mode, Modes, Motion, Move, Object, Of, Put, Seek, Span, Step,
        Taken,
    };
    use crate::pressed::{ALT, CONTROL, NONE, SHIFT, key, pressed};
    use crate::words::Word;

    /// Where a key works, as the file says it.
    const FINDER: &str = "in the finder";
    const COMMAND: &str = "on the command line";
    const SEARCH: &str = "on the search line";
    const LIST: &str = "in the finder's list";
    const LINES: &str = "typing in the finder, or on the command or search line";
    const TYPED: &str = "on the command or search line";
    const SELECTING: &str = "while selecting";
    /// The acts of the key language that begin typing.
    const TYPES: [&str; 4] = ["insert", "append", "insert-at-start", "append-at-end"];
    const ROWS: &str = "while selecting rows";
    const ASKING: &str = "while the line asks whether to close";
    const MENU: &str = "in the command line's menu";

    /// What's typed where a key is tried on a line: two words in the
    /// finder and on the search line, and on the command line its one command as Vim takes it
    /// too, after a space and before a bang, so each key that deletes
    /// leaves another line behind it and Return still runs the command.
    const SOUGHT: &str = "gate room";
    const ASKED: &str = " q!";

    /// What's typed where the command line's menu is tried: a letter
    /// more than one command starts with, so the menu's first and its
    /// last are two names and neither is what was typed.
    const BEGUN: &str = "b";
    const FIRST: &str = "buffer";
    const LAST: &str = "buffers";

    /// One key of a chord as the key map spells it, as a terminal says
    /// it pressed: a capital alone is its letter with Shift, and a
    /// letter under Ctrl is said small. A `+` alone is the key itself,
    /// as the launcher reads one, where any other joins a key to what
    /// is held with it.
    fn one(spelled: &str) -> Event {
        if spelled == "+" {
            return key(KeyCode::Char('+'), NONE);
        }
        let mut parts: Vec<&str> = spelled.split('+').collect();
        let named = parts.pop().expect("a chord names a key");
        let held = parts.iter().fold(NONE, |held, modifier| {
            held | match *modifier {
                "Shift" => SHIFT,
                "Ctrl" => CONTROL,
                "Alt" => ALT,
                other => panic!("{spelled} holds {other}, which no key here does"),
            }
        });
        let mut letters = named.chars();
        match (named, letters.next(), letters.next()) {
            ("Escape", ..) => key(KeyCode::Esc, held),
            ("Return", ..) => key(KeyCode::Enter, held),
            ("Space", ..) => key(KeyCode::Char(' '), held),
            ("Backspace", ..) => key(KeyCode::Backspace, held),
            // A terminal says Shift+Tab as a key of its own.
            ("Tab", ..) if held.contains(SHIFT) => key(KeyCode::BackTab, held),
            ("Tab", ..) => key(KeyCode::Tab, held),
            ("Page_Up", ..) => key(KeyCode::PageUp, held),
            ("Page_Down", ..) => key(KeyCode::PageDown, held),
            ("Up", ..) => key(KeyCode::Up, held),
            ("Down", ..) => key(KeyCode::Down, held),
            ("Left", ..) => key(KeyCode::Left, held),
            ("Right", ..) => key(KeyCode::Right, held),
            ("Home", ..) => key(KeyCode::Home, held),
            ("End", ..) => key(KeyCode::End, held),
            ("Delete", ..) => key(KeyCode::Delete, held),
            ("Insert", ..) => key(KeyCode::Insert, held),
            ("F1", ..) => key(KeyCode::F(1), held),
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

    /// The one chord the file lists that the cell hears, as Escape.
    const ITS_ESCAPE: &str = "Shift+Escape";

    /// The chord the file lists that pastes into the cell: the
    /// keys stay the cell's, and the window says which key it was.
    const ITS_PASTE: &str = "Ctrl+V";

    /// The chord the file lists that is sent to no cell and does
    /// nothing but say so: the keys stay the cell's.
    const ITS_STOP: &str = "Ctrl+Z";

    /// A chord the file lists, as the tests press and judge it.
    #[derive(Debug)]
    struct Listed {
        chord: String,
        keys: Vec<Event>,
        when: String,
        does: String,
        act: Option<String>,
        verb: Option<String>,
        /// The leader's verb it does outright, where it does one.
        goes: Option<String>,
    }

    impl Listed {
        /// What the chord asks of the window besides where the keys go:
        /// the verb it does outright, or nothing.
        fn asks(&self) -> Vec<Does> {
            self.goes.as_deref().map_or(vec![], |verb| led(verb).0)
        }
    }

    fn chords() -> Vec<Listed> {
        let owned = |key: &toml::Value, field: &str| said(key, field).map(str::to_owned);
        listed(KEYS)
            .iter()
            .map(|key| {
                let chord = said(key, "chord").expect("a key says its chord");
                let does = owned(key, "does").unwrap_or_default();
                assert!(!does.is_empty(), "{chord} doesn't say what it does");
                let when = owned(key, "when").unwrap_or_default();
                Listed {
                    chord: chord.to_owned(),
                    keys: pressing(chord, &when),
                    when,
                    does,
                    act: owned(key, "act"),
                    verb: owned(key, "verb"),
                    goes: owned(key, "goes"),
                }
            })
            .collect()
    }

    /// The letter typed after a key that waits for one, and the one
    /// Normal has gone to before any key is tried in it.
    const LETTER: &str = "x";

    /// The keys that press a chord: its own, and after one of Normal's
    /// that waits for a letter of the line (modes/lettered.rs), alone
    /// or after a `y`, a letter, since the key alone does nothing yet.
    fn pressing(chord: &str, when: &str) -> Vec<Event> {
        let to = chord.strip_prefix("y ").unwrap_or(chord);
        let waits = when.is_empty() && matches!(to, "f" | "F" | "t" | "T" | "m" | "'" | "`");
        let after = waits.then_some(LETTER);
        chord.split(' ').chain(after).map(one).collect()
    }

    /// The keys taken from the cell, with nothing waiting, and a
    /// letter of a line gone to, so the keys that go to one again
    /// have one to go to.
    fn normal() -> Modes {
        let mut modes = Modes::default();
        pressed(&mut modes, &[one("Escape")]);
        assert_eq!(modes.mode, Mode::Normal);
        let went = pressed(&mut modes, &[one("f"), one(LETTER)]);
        assert_eq!(went, [to_the_letter(false, false)]);
        modes
    }

    /// What going to the tests' letter asks of the window: onto the
    /// next of it on the line or the one `back`, and whether `again`.
    fn to_the_letter(back: bool, again: bool) -> Does {
        let letter = LETTER.chars().next().unwrap_or_default();
        let to = Letter {
            letter,
            back,
            till: false,
            again,
        };
        Does::Go(Motion::Letter(to), 1)
    }

    /// A line opened from Normal, with something typed on it.
    fn on_a_line(opens: &str, typed: &str) -> Modes {
        let mut modes = normal();
        let keys: Vec<Event> = opens.split(' ').map(one).collect();
        pressed(&mut modes, &keys);
        let typed: Vec<Event> = typed
            .chars()
            .map(|letter| key(KeyCode::Char(letter), NONE))
            .collect();
        pressed(&mut modes, &typed);
        modes
    }

    fn finder() -> Modes {
        on_a_line("Space f", SOUGHT)
    }

    /// The finder's list, once Escape has stopped the typing there.
    fn finder_list() -> Modes {
        let mut modes = finder();
        pressed(&mut modes, &[one("Escape")]);
        assert_eq!(modes.mode, Mode::Listed(SOUGHT.to_owned()));
        modes
    }

    fn command_line() -> Modes {
        on_a_line(":", ASKED)
    }

    /// Normal with a selection standing, begun by letters.
    fn selecting() -> Modes {
        let mut modes = normal();
        pressed(&mut modes, &[one("v")]);
        assert_eq!(modes.selects(), Some(Span::Letters));
        modes
    }

    /// The finder's list with a selection of its rows standing.
    fn selecting_rows() -> Modes {
        let mut modes = finder_list();
        pressed(&mut modes, &[one("V")]);
        assert!(modes.selects_rows(), "V selected no rows");
        modes
    }

    /// The finder's list with the line asking whether to close a
    /// cell, as the window asks once a key of the list's said to.
    fn asking() -> Modes {
        let mut modes = finder_list();
        modes.asks_to_end(&["close Gate on a Room?", "Return closes it"]);
        assert!(modes.asks_an_end(), "the line asks nothing");
        modes
    }

    fn search_line() -> Modes {
        on_a_line("/", SOUGHT)
    }

    fn menu() -> Modes {
        on_a_line(":", BEGUN)
    }

    /// Each place the file says a key works in, with the keys there.
    fn places(when: &str) -> Vec<Modes> {
        match when {
            CELL => vec![Modes::default()],
            "" => vec![normal()],
            FINDER => vec![finder(), finder_list()],
            LIST => vec![finder_list()],
            COMMAND => vec![command_line()],
            SEARCH => vec![search_line()],
            LINES => vec![finder(), command_line(), search_line()],
            TYPED => vec![command_line(), search_line()],
            SELECTING => vec![selecting()],
            ROWS => vec![selecting_rows()],
            ASKING => vec![asking()],
            MENU => vec![menu()],
            other => panic!("a key works {other}, which is nowhere the tests know"),
        }
    }

    /// Whether the note says a key isn't the portal's, or is one
    /// that would change what nothing here can.
    fn refused(modes: &Modes) -> bool {
        modes.note.iter().flatten().any(|part| {
            part.ends_with("not here")
                || part.ends_with("does nothing")
                || part.starts_with("E492:")
                || part.starts_with("E21:")
        })
    }

    /// What keys came to where they were pressed: what they asked of the
    /// window, and the mode they left, with what's typed on its line.
    type Outcome = (Vec<Does>, Mode);

    fn outcome(mut modes: Modes, keys: &[Event]) -> Outcome {
        let did = pressed(&mut modes, keys);
        (did, modes.mode)
    }

    /// Whether the keys did anything where they were pressed: something
    /// asked of the window, the mode changed, or what's typed on a line
    /// or where its caret stands changed.
    fn took(mut modes: Modes, keys: &[Event]) -> bool {
        let before = (modes.mode.clone(), modes.caret());
        let did = pressed(&mut modes, keys);
        let moved = (modes.mode.clone(), modes.caret()) != before;
        !refused(&modes) && (!did.is_empty() || moved)
    }

    #[test]
    fn every_chord_the_key_map_lists_is_one_the_portal_takes_where_it_says() {
        let chords = chords();
        assert!(chords.len() > 30, "the file lists few keys: {chords:?}");
        for listed in &chords {
            let Listed {
                chord, keys, when, ..
            } = listed;
            let takes = match (when.as_str(), chord.as_str()) {
                // The cell's own Escape is sent on as Escape alone, and
                // the keys stay whose they were.
                (CELL | "", ITS_ESCAPE) => places(when).into_iter().all(|place| {
                    let before = place.mode.clone();
                    outcome(place, keys) == (sent(&[one("Escape")]), before)
                }),
                // The key that pastes leaves the keys the cell's, and
                // is said apart from every other with what it sends.
                (CELL, ITS_PASTE) => {
                    let (sent, pressed) = (vec![0x16], true);
                    let pastes = vec![Does::Pastes { sent, pressed }];
                    outcome(Modes::default(), keys) == (pastes, Mode::Cell)
                }
                // The key that would stop the session reaches no
                // cell and asks nothing of the window.
                (CELL, ITS_STOP) => outcome(Modes::default(), keys) == (vec![], Mode::Cell),
                // Taken from the cell, a chord reaches it as nothing,
                // and asks of the window only the verb it says it does.
                (CELL, _) => outcome(Modes::default(), keys) == (listed.asks(), Mode::Normal),
                // Escape's work in Normal is that nothing more happens,
                // which the modes' own tests hold; here it leaves each
                // line, and Normal doesn't say it isn't its key.
                ("", "Escape") => {
                    let mut modes = normal();
                    pressed(&mut modes, keys);
                    let lines = [finder(), command_line(), search_line()];
                    !refused(&modes) && lines.into_iter().all(|line| took(line, keys))
                }
                // In the finder's list too its work is that nothing
                // more happens, and that the list doesn't refuse it.
                (LIST, "Escape") => {
                    let mut modes = finder_list();
                    let did = pressed(&mut modes, keys);
                    !refused(&modes) && did.is_empty()
                }
                // Over a selection its work is that none stands after,
                // which no mode's name says.
                (SELECTING, "Escape") => {
                    let mut modes = selecting();
                    let did = pressed(&mut modes, keys);
                    !refused(&modes) && did.is_empty() && modes.selects().is_none()
                }
                // Over rows selected too, and the list stays.
                (ROWS, "Escape") => {
                    let mut modes = selecting_rows();
                    let did = pressed(&mut modes, keys);
                    !refused(&modes) && did.is_empty() && !modes.selects_rows()
                }
                // At an ask its work is that nothing is asked after,
                // and nothing closed.
                (ASKING, "Escape") => {
                    let mut modes = asking();
                    let did = pressed(&mut modes, keys);
                    !refused(&modes) && did.is_empty() && !modes.asks_an_end()
                }
                // Putting the menu away has work only once the menu
                // wrote on the line: the line is then as typed again.
                (MENU, "Ctrl+E") => {
                    let mut modes = menu();
                    pressed(&mut modes, &[one("Tab")]);
                    let wrote = modes.mode == Mode::Command(FIRST.to_owned());
                    pressed(&mut modes, keys);
                    wrote && !refused(&modes) && modes.mode == Mode::Command(BEGUN.to_owned())
                }
                // A key that goes right in what's typed has work
                // only once the caret stands inside it.
                (TYPED, "Right" | "Shift+Right" | "Ctrl+Right" | "End") => {
                    places(when).into_iter().all(|mut place| {
                        pressed(&mut place, &[one("Home")]);
                        took(place, keys)
                    })
                }
                _ => places(when).into_iter().all(|place| took(place, keys)),
            };
            assert!(takes, "{chord} is listed {when:?} and isn't taken there");
        }
    }

    /// What an act of the key language comes to in the finder's list,
    /// where the keys that move a cursor or a view move the choice,
    /// the ones that begin typing go back to the prompt, and closing
    /// closes the finder alone; nothing for an act that means there
    /// what it means anywhere.
    fn meant_in_the_list(act: &str, typed: &str) -> Option<Outcome> {
        let step = match act {
            "down" => Step::By(1),
            "up" => Step::By(-1),
            "first" => Step::By(i32::MIN),
            "last" => Step::By(i32::MAX),
            "half-down" => Step::Pages(1),
            "half-up" => Step::Pages(-1),
            "screen-down" => Step::Pages(2),
            "screen-up" => Step::Pages(-2),
            "next" => Step::Round(1),
            "previous" => Step::Round(-1),
            _ if TYPES.contains(&act) => return Some((vec![], Mode::Find(typed.to_owned()))),
            "search-forward" | "search-backward" => {
                return Some((vec![Does::Choose(Step::First)], Mode::Find(String::new())));
            }
            "close" => return Some((vec![], Mode::Normal)),
            "back" => return Some((vec![], Mode::Listed(typed.to_owned()))),
            // A row has no letters, so either kind selects rows.
            "select" | "select-lines" => {
                return Some((vec![Does::Pick], Mode::Listed(typed.to_owned())));
            }
            // The window is to select again the rows last selected.
            "reselect" => return Some((vec![Does::Repick], Mode::Listed(typed.to_owned()))),
            // One row at y y, and the rows selected at y or Ctrl+C.
            "copy" | "copy-selection" => {
                return Some((vec![Does::Copy(1)], Mode::Listed(typed.to_owned())));
            }
            "out" => return Some((vec![Does::Out], Mode::Listed(typed.to_owned()))),
            // One row at d d, and the rows selected at d: the window
            // is to ask, and nothing is closed.
            "ending" | "delete-motion" => {
                return Some((vec![Does::End(1)], Mode::Listed(typed.to_owned())));
            }
            // The window is to bring back what was last closed.
            "undo" => return Some((vec![Does::Undo(1)], Mode::Listed(typed.to_owned()))),
            // The window is to ask again as the last close asked.
            "again" => return Some((vec![Does::Again(None)], Mode::Listed(typed.to_owned()))),
            _ => return None,
        };
        Some((vec![Does::Choose(step)], Mode::Listed(typed.to_owned())))
    }

    /// One buffer on round the list, or one back, as the act with
    /// no count before it goes.
    fn along(back: bool) -> Outcome {
        (vec![Does::Along { back, times: 1 }], Mode::Normal)
    }

    /// What an act of the key language comes to in the portal, done
    /// from a mode: the one outcome every key that names the act has.
    fn meant(act: &str, from: &Mode) -> Outcome {
        if let Mode::Listed(typed) = from
            && let Some(meant) = meant_in_the_list(act, typed)
        {
            return meant;
        }
        let scrolled = |to: Move| (vec![Does::Scroll(to)], Mode::Normal);
        let went = |by: Motion| (vec![Does::Go(by, 1)], Mode::Normal);
        let parted = |back: bool| Does::Part { back, times: 1 };
        let chose = |by: i32| (vec![Does::Choose(Step::By(by))], from.clone());
        // A line with only the first of its letters left on it.
        let left = |letters: fn(&str) -> usize| match from {
            Mode::Find(typed) => {
                let kept = typed[..letters(typed)].to_owned();
                (vec![Does::Choose(Step::First)], Mode::Find(kept))
            }
            Mode::Command(typed) => (vec![], Mode::Command(typed[..letters(typed)].to_owned())),
            Mode::Search { typed, back } => {
                let (typed, back) = (typed[..letters(typed)].to_owned(), *back);
                let said = typed.clone();
                let tries = Does::Seek(Seek::Tries { said, back });
                (vec![tries], Mode::Search { typed, back })
            }
            other => panic!("{act} is a line's, and was done from {other:?}"),
        };
        // A search begun, with nothing typed yet.
        let seeks = |back: bool| {
            let (said, typed) = (String::new(), String::new());
            let tries = Does::Seek(Seek::Tries { said, back });
            (vec![tries], Mode::Search { typed, back })
        };
        let sought = |seek: Seek| (vec![Does::Seek(seek)], Mode::Normal);
        let again = |turned: bool| sought(Seek::Again { turned, times: 1 });
        let word = |back: bool| sought(Seek::Word { back, times: 1 });
        // The command line's menu writes on the line what it chooses.
        let wrote = |name: &str| (vec![], Mode::Command(name.to_owned()));
        match act {
            "next-row" | "take-name" if matches!(from, Mode::Command(_)) => wrote(FIRST),
            "previous-row" if matches!(from, Mode::Command(_)) => wrote(LAST),
            // With nothing written yet there's nothing to put away.
            "menu-away" => (vec![], from.clone()),
            "next-file" => along(false),
            "previous-file" => along(true),
            _ if TYPES.contains(&act) => (vec![Does::Scroll(Move::Bottom)], Mode::Cell),
            "close" | "run" => (vec![Does::Leave], Mode::Normal),
            "leave" if matches!(from, Mode::Search { .. }) => {
                (vec![Does::Seek(Seek::Drops)], Mode::Normal)
            }
            // Leaving the finder's prompt stops the typing there, and
            // what was typed stays with its list.
            "back" | "leave" => match from {
                Mode::Find(typed) => (vec![], Mode::Listed(typed.clone())),
                _ => (vec![], Mode::Normal),
            },
            "search-forward" => seeks(false),
            "search-backward" => seeks(true),
            "next" => again(false),
            "previous" => again(true),
            "search-word-forward" => word(false),
            "search-word-backward" => word(true),
            "left" => went(Motion::Left),
            "down" => went(Motion::Down),
            "up" => went(Motion::Up),
            "right" => went(Motion::Right),
            "word-on" => went(Motion::WordOn),
            "word-back" => went(Motion::WordBack),
            "word-end" => went(Motion::WordEnd),
            "line-start" => went(Motion::LineStart),
            "line-end" => went(Motion::LineEnd),
            "paragraph-on" => went(Motion::ParagraphOn),
            "paragraph-back" => went(Motion::ParagraphBack),
            "scroll-down" => scrolled(Move::Lines(-1)),
            "scroll-up" => scrolled(Move::Lines(1)),
            "half-down" => scrolled(Move::Half { back: false }),
            "half-up" => scrolled(Move::Half { back: true }),
            "screen-down" => scrolled(Move::Screens(-1)),
            "screen-up" => scrolled(Move::Screens(1)),
            "first" => scrolled(Move::Top),
            "last" => scrolled(Move::Bottom),
            "place-top" => scrolled(Move::Put(Put::Top)),
            "place-middle" => scrolled(Move::Put(Put::Middle)),
            "place-bottom" => scrolled(Move::Put(Put::Bottom)),
            "view-top" => scrolled(Move::Onto(Put::Top, 1)),
            "view-middle" => scrolled(Move::Onto(Put::Middle, 1)),
            "view-bottom" => scrolled(Move::Onto(Put::Bottom, 1)),
            "fold-close" => (vec![Does::Fold(Fold::Close)], Mode::Normal),
            "fold-open" => (vec![Does::Fold(Fold::Open)], Mode::Normal),
            "fold-toggle" => (vec![Does::Fold(Fold::Toggle)], Mode::Normal),
            "fold-close-all" => (vec![Does::Fold(Fold::CloseAll)], Mode::Normal),
            "fold-open-all" => (vec![Does::Fold(Fold::OpenAll)], Mode::Normal),
            "command-line" => (vec![], Mode::Command(String::new())),
            "select" => (vec![Does::Select(Span::Letters)], Mode::Normal),
            "select-lines" => (vec![Does::Select(Span::Lines)], Mode::Normal),
            "copy-selection" => (vec![Does::Yank], Mode::Normal),
            "other-end" => (vec![Does::OtherEnd], Mode::Normal),
            "open" => (vec![Does::Open], from.clone()),
            "outline" => (vec![Does::Outline], Mode::Listed(String::new())),
            "show-keys" => (vec![Does::Keys], Mode::Listed(String::new())),
            "heading-on" => (vec![parted(false)], Mode::Normal),
            "heading-back" => (vec![parted(true)], Mode::Normal),
            "next-row" => chose(1),
            "previous-row" => chose(-1),
            "delete-letter" => left(|typed| typed.len() - 1),
            "delete-word" => left(|typed| typed.rfind(' ').map_or(0, |space| space + 1)),
            "delete-to-start" => left(|_| 0),
            other => panic!("the file names the act {other}, which the tests can't judge"),
        }
    }

    /// What an act comes to where it's listed: while selecting, the
    /// two acts that seek a word seek what's selected, as Vim's keys
    /// for them do there.
    fn over_a_selection(when: &str, (does, mode): Outcome) -> Outcome {
        let picked = |does| match does {
            Does::Seek(Seek::Word { back, times }) if when == SELECTING => {
                Does::Seek(Seek::Picked { back, times })
            }
            other => other,
        };
        (does.into_iter().map(picked).collect(), mode)
    }

    /// What an act to a letter of the line comes to, for the letter
    /// the tests type after its key or the one Normal went to before,
    /// the act to a bracket's other end, one that takes a word or
    /// the code between backticks into a selection, or one that
    /// copies a line, a paragraph or to a paragraph's end `from`
    /// Normal, or one through the places jumped from; none for any
    /// other act.
    fn meant_on_the_line(act: &str, from: &Mode) -> Option<Outcome> {
        let took = |around, of| Does::Object(Object { around, of }, 1);
        let (word, code) = (Of::Word(Word::Small), Of::Quote('`'));
        let paragraph = |around| {
            let of = Of::Paragraph;
            Does::Yanks(Taken::Of(Object { around, of }), 1)
        };
        let went = match act {
            // In the finder's list it copies a row.
            "copy" if *from == Mode::Normal => Does::Yanks(Taken::Lines, 1),
            "copy-to-paragraph-end" => Does::Yanks(Taken::By(Motion::ParagraphOn), 1),
            "copy-paragraph" => paragraph(false),
            "copy-a-paragraph" => paragraph(true),
            "in-word" => took(false, word),
            "a-word" => took(true, word),
            "in-code" => took(false, code),
            "a-code" => took(true, code),
            "to-letter" => to_the_letter(false, false),
            "to-letter-backward" => to_the_letter(true, false),
            "letter-again" => to_the_letter(false, true),
            "letter-again-backward" => to_the_letter(true, true),
            "bracket" => Does::Go(Motion::Match, 1),
            "jump-back" | "jump-forward" => Does::Jump(Jump::Walk {
                back: act == "jump-back",
                times: 1,
            }),
            "last-jump" => Does::Jump(Jump::Before { square: false }),
            "set-mark" => Does::Mark(LETTER.chars().next()),
            "go-to-mark" => Does::Jump(Jump::Named {
                letter: LETTER.chars().next().unwrap_or_default(),
                square: false,
            }),
            _ => return None,
        };
        Some((vec![went], Mode::Normal))
    }

    /// What going back to the last jump comes to by the key listed
    /// for it: by backticks it's to the square, as Vim's two keys for
    /// the one act differ.
    fn by_its_mark(chord: &str, (does, mode): Outcome) -> Outcome {
        let square = chord.starts_with('`');
        let marked = |does| match does {
            Does::Jump(Jump::Before { .. }) => Does::Jump(Jump::Before { square }),
            Does::Jump(Jump::Named { letter, .. }) => Does::Jump(Jump::Named { letter, square }),
            other => other,
        };
        (does.into_iter().map(marked).collect(), mode)
    }

    #[test]
    fn a_key_that_names_an_act_of_the_language_does_that_act() {
        let acting: Vec<Listed> = chords()
            .into_iter()
            .filter(|listed| listed.act.is_some())
            .collect();
        assert!(acting.len() > 20, "few keys name an act: {acting:?}");
        for Listed {
            chord,
            keys,
            when,
            act,
            ..
        } in &acting
        {
            let act = act.as_deref().unwrap_or_default();
            for place in places(when) {
                let meant = meant_on_the_line(act, &place.mode)
                    .unwrap_or_else(|| over_a_selection(when, meant(act, &place.mode)));
                let meant = by_its_mark(chord, meant);
                assert_eq!(outcome(place, keys), meant, "{chord} is listed as {act}");
            }
        }
    }

    #[test]
    fn keys_the_key_map_says_do_one_thing_in_one_place_do_the_same() {
        let chords = chords();
        let mut alike = 0;
        for (at, listed) in chords.iter().enumerate() {
            let twins = chords[at + 1..]
                .iter()
                .filter(|other| other.does == listed.does && other.when == listed.when);
            for twin in twins {
                alike += 1;
                for (place, same) in places(&listed.when).into_iter().zip(places(&twin.when)) {
                    assert_eq!(
                        outcome(place, &listed.keys),
                        outcome(same, &twin.keys),
                        "{} and {} are both listed to: {}",
                        listed.chord,
                        twin.chord,
                        listed.does
                    );
                }
            }
        }
        assert!(alike > 5, "few keys are listed to do what another does");
    }

    /// What a verb of the leader comes to, by the name the float says.
    fn led(verb: &str) -> Outcome {
        match verb {
            "back" => (vec![Does::Back], Mode::Normal),
            "next" => (vec![Does::Next], Mode::Normal),
            "find" => (vec![Does::Choose(Step::First)], Mode::Find(String::new())),
            "close" => (vec![Does::Leave], Mode::Normal),
            "keys" => (vec![Does::Keys], Mode::Listed(String::new())),
            other => panic!("the file names the verb {other}, which the tests can't judge"),
        }
    }

    #[test]
    fn a_verb_of_the_leader_does_what_it_s_named_for() {
        let verbs: Vec<Listed> = chords()
            .into_iter()
            .filter(|listed| listed.verb.is_some())
            .collect();
        // The float and the line name the verbs as the file lists them,
        // each by the letter after the leader, in the file's order.
        let listed: Vec<String> = verbs
            .iter()
            .map(|Listed { chord, verb, .. }| {
                let letter = chord.rsplit(' ').next().unwrap_or_default();
                format!("{letter} {}", verb.as_deref().unwrap_or_default())
            })
            .collect();
        assert_eq!(
            crate::verbs::on_a_line(),
            listed,
            "the line names other verbs"
        );
        for Listed {
            chord, keys, verb, ..
        } in &verbs
        {
            let verb = verb.as_deref().unwrap_or_default();
            assert_eq!(
                outcome(normal(), keys),
                led(verb),
                "{chord} is named {verb}"
            );
        }
    }

    /// Every key a keyboard has that a mode could be asked to take: each
    /// character it types, each of those under Ctrl and under Alt, and
    /// the keys with names. A named key is pressed bare: what's held
    /// with one makes it no other key to the portal but on the way out
    /// of a cell, where the file says what's held.
    fn every_key() -> Vec<Event> {
        let typed = (' '..='~').map(|letter| {
            let held = if letter.is_uppercase() { SHIFT } else { NONE };
            key(KeyCode::Char(letter), held)
        });
        let held = [CONTROL, ALT].into_iter().flat_map(|with| {
            (' '..='~')
                .filter(|letter| !letter.is_uppercase())
                .map(move |letter| key(KeyCode::Char(letter), with))
        });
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
        typed.chain(held).chain(named).collect()
    }

    /// Keys as a cell that asked its terminal for nothing hears them,
    /// each as that terminal sends it; a key it sends as nothing, as a
    /// mark held with Ctrl, is heard as nothing, and so is the key
    /// that would stop its session. The key that pastes is said as
    /// that, with what it sends.
    fn sent(keys: &[Event]) -> Vec<Does> {
        let said = |key: &Event| {
            let stops = *key == self::key(KeyCode::Char('z'), CONTROL);
            let sent = crate::keys::typed(key, TermMode::empty()).filter(|_| !stops)?;
            Some(match crate::keys::pastes(key) {
                Some(pressed) => Does::Pastes { sent, pressed },
                None => Does::Send(sent),
            })
        };
        keys.iter().filter_map(said).collect()
    }

    /// A key as the file lists it, where a terminal sends two keys as
    /// one: without kitty's protocol Ctrl+\ comes as the byte Ctrl+4
    /// sends too, so the portal reads Ctrl+4 as Ctrl+\ (keys.rs,
    /// `starts_leaving`) and the file lists the one Joel presses.
    fn as_listed(pressing: &Event) -> Event {
        if *pressing == key(KeyCode::Char('4'), CONTROL) {
            key(KeyCode::Char('\\'), CONTROL)
        } else {
            pressing.clone()
        }
    }

    /// The first key of each chord the file lists for one of some places.
    fn starts<'a>(chords: &'a [Listed], whens: &[&str]) -> Vec<&'a Event> {
        chords
            .iter()
            .filter(|listed| whens.contains(&listed.when.as_str()))
            .map(|listed| &listed.keys[0])
            .collect()
    }

    /// Presses every key in a place, and holds that the place says a
    /// key isn't here exactly where the file lists none that starts so
    /// there, and that such a key does nothing. `but` are keys the
    /// file lists for those places that this one refuses all the same.
    fn says_not_here_but_where_listed(place: fn() -> Modes, whens: &[&str], but: &[Event]) {
        let chords = chords();
        let mut starts = starts(&chords, whens);
        starts.retain(|start| !but.contains(*start));
        for pressing in every_key() {
            let mut modes = place();
            let stood = modes.mode.clone();
            let did = pressed(&mut modes, from_ref(&pressing));
            // A figure but 0 begins a count, which is no key's own
            // work and so is listed by none: it does nothing yet, and
            // isn't said not to be here.
            let counts = ('1'..='9').any(|figure| pressing == key(KeyCode::Char(figure), NONE));
            // A key that would change the text once it has its
            // letter, or what to work on, waits for that as his
            // editor's does, and is refused when it comes; over a
            // selection an operator has what to work on already,
            // and the finder's list hears none of them.
            let waits = match (stood == Mode::Normal, place().selects()) {
                (false, _) => "",
                (true, Some(_)) => "r",
                (true, None) => "rdc<>=",
            };
            let waits = waits
                .chars()
                .any(|waits| pressing == key(KeyCode::Char(waits), NONE));
            let listed = starts.contains(&&pressing);
            assert_eq!(
                refused(&modes),
                !listed && !counts && !waits,
                "{pressing:?}: listed {listed} {whens:?}, and it said {:?}",
                modes.note
            );
            assert!(
                listed || (did.is_empty() && modes.mode == stood),
                "{pressing:?} is in no list for {whens:?} and did {did:?}"
            );
        }
    }

    #[test]
    fn normal_says_a_key_isn_t_here_exactly_where_the_key_map_lists_none_that_starts_so() {
        says_not_here_but_where_listed(normal, &[""], &[]);
    }

    #[test]
    fn selecting_takes_normal_s_keys_and_its_own_but_the_ones_that_give_the_cell_the_keys() {
        // `viw` is in his hand: there i and a begin an object and
        // type nothing, and Return, which would give the cell the
        // keys as normal's, is refused, and so is Insert, which
        // begins nothing over his editor's selection. I and A give
        // them, as his editor's end a selection and type. A put
        // over a selection is a change, and said to be none, by
        // each of its three keys.
        let not = ["Return", "Insert", "p", "P", "Ctrl+V"].map(one);
        says_not_here_but_where_listed(selecting, &["", SELECTING], &not);
    }

    #[test]
    fn the_finder_s_list_says_a_key_isn_t_here_exactly_where_the_key_map_lists_none_for_it() {
        says_not_here_but_where_listed(finder_list, &[FINDER, LIST], &[]);
    }

    #[test]
    fn selecting_rows_takes_the_list_s_keys_and_its_own_but_the_dot() {
        // His editor's `.` is no key over a selection, and `d` there
        // takes the rows selected: the dot is refused over them.
        says_not_here_but_where_listed(selecting_rows, &[FINDER, LIST, ROWS], &[one(".")]);
    }

    #[test]
    fn the_leader_takes_exactly_the_letters_the_key_map_lists_after_it() {
        let led: Vec<Event> = verbs()
            .iter()
            .map(|verb| key(KeyCode::Char(verb.key), NONE))
            .collect();
        assert!(!led.is_empty(), "the leader has no verbs");
        // The leader again is the leader waiting still, Escape cancels
        // it as it cancels any waiting key, and its `i` waits for one
        // key more (modes/led.rs): none is a verb or said not here.
        let waits = [one("Space"), one("Escape"), one("i")];
        for second in every_key() {
            let mut modes = normal();
            let did = pressed(&mut modes, &[one("Space"), second.clone()]);
            let listed = led.contains(&second);
            let refuses = !listed && !waits.contains(&second);
            assert_eq!(refused(&modes), refuses, "{second:?}: {:?}", modes.note);
            assert_eq!(
                !did.is_empty() || modes.mode != Mode::Normal,
                listed,
                "Space and {second:?} did {did:?}"
            );
        }
    }

    #[test]
    fn a_key_after_a_pair_s_first_is_spent_with_it_but_where_the_key_map_lists_the_pair() {
        spends_a_key_that_ends_no_listed_chord(normal, "", 2);
        spends_a_key_that_ends_no_listed_chord(finder_list, LIST, 2);
        spends_a_key_that_ends_no_listed_chord(selecting, SELECTING, 2);
    }

    #[test]
    fn a_key_after_two_of_three_is_spent_with_them_but_where_the_key_map_lists_the_three() {
        spends_a_key_that_ends_no_listed_chord(normal, "", 3);
    }

    /// Presses all but the last key of each chord of so many keys
    /// the file lists for a place and then every key, and holds that
    /// a last key the file lists no chord for is spent with the
    /// others and does nothing, but where a longer chord the file
    /// lists goes on from it.
    fn spends_a_key_that_ends_no_listed_chord(place: fn() -> Modes, when: &str, keys: usize) {
        let chords = chords();
        let of = |keys: usize| -> Vec<&[Event]> {
            let here = chords
                .iter()
                .filter(|listed| listed.when == when && listed.verb.is_none());
            // A key that waits for a letter is no pair: whatever is
            // typed after it is its letter, which is none of the
            // chord's keys where one waits after a `y`.
            here.filter(|listed| listed.chord.split(' ').count() == keys)
                .map(|listed| &listed.keys[..keys])
                .collect()
        };
        let (ends, longer) = (of(keys), of(keys + 1));
        // A key the file lists by itself that begins a pair too is
        // one that waits for a letter, as a mark's keys do: a small
        // letter after it is its letter.
        let alone = of(keys - 1);
        let small =
            |last: &Event| ('a'..='z').any(|letter| *last == key(KeyCode::Char(letter), NONE));
        assert!(!ends.is_empty(), "the file lists no {keys} keys {when:?}");
        for chord in &ends {
            let begun = &chord[..keys - 1];
            for last in every_key() {
                if alone.contains(&begun) && small(&last) {
                    continue;
                }
                let all = [begun, from_ref(&last)].concat();
                // A longer chord waits after a key of its own, and
                // after a figure but 0, which counts what its last
                // key names.
                let counts = ('1'..='9').any(|figure| last == key(KeyCode::Char(figure), NONE));
                let on = if counts { begun } else { &all[..] };
                if ends.contains(&&all[..]) || longer.iter().any(|more| more.starts_with(on)) {
                    continue;
                }
                let mut modes = place();
                let stood = modes.mode.clone();
                let did = pressed(&mut modes, &all);
                // The chord to the next cell that needs him goes there
                // from Normal, a chord half pressed too.
                if last == one("Alt+n") && stood == Mode::Normal {
                    assert_eq!(did, [Does::Next], "Alt+n after {begun:?}");
                    continue;
                }
                assert!(
                    did.is_empty() && modes.mode == stood,
                    "{last:?} after {begun:?} is a chord the file doesn't list, and did {did:?}"
                );
                // Escape cancels the chord, which is its listed work;
                // any other key is said not to be here.
                assert_eq!(
                    refused(&modes),
                    last != one("Escape"),
                    "{last:?} after {begun:?}: {:?}",
                    modes.note
                );
            }
        }
    }

    /// What's typed on a mode's line, which is nothing where it has none.
    fn typed(mode: &Mode) -> &str {
        match mode {
            Mode::Find(typed)
            | Mode::Listed(typed)
            | Mode::Command(typed)
            | Mode::Search { typed, .. } => typed,
            _ => "",
        }
    }

    /// A line as it's opened, what's typed on it, and where the file
    /// says a key works there.
    type Line = (fn() -> Modes, &'static str, &'static [&'static str]);

    #[test]
    fn a_line_takes_no_key_the_key_map_doesn_t_list_for_it_but_to_type_it() {
        let chords = chords();
        let cancels = one("Escape");
        let lines: [Line; 3] = [
            (finder, SOUGHT, &[FINDER, LINES]),
            (command_line, ASKED, &[COMMAND, LINES, TYPED]),
            (search_line, SOUGHT, &[SEARCH, LINES, TYPED]),
        ];
        for (line, was, whens) in lines {
            let mut listed = starts(&chords, whens);
            listed.push(&cancels);
            for pressing in every_key() {
                if listed.contains(&&pressing) {
                    continue;
                }
                let mut modes = line();
                let did = pressed(&mut modes, from_ref(&pressing));
                let letter = match &pressing {
                    Event::Key(key) if [NONE, SHIFT].contains(&key.modifiers) => match key.code {
                        KeyCode::Char(letter) => Some(letter),
                        _ => None,
                    },
                    _ => None,
                };
                let now: String = was.chars().chain(letter).collect();
                assert_eq!(typed(&modes.mode), now, "{pressing:?} on {was:?}");
                assert!(
                    letter.is_some() || did.is_empty(),
                    "{pressing:?} is in no list for {whens:?} and did {did:?}"
                );
            }
        }
    }

    #[test]
    fn the_cell_hears_every_key_but_those_the_key_map_lists_as_taken_from_it() {
        let chords = chords();
        let stays = [ITS_ESCAPE, ITS_PASTE, ITS_STOP];
        let leaves = |listed: &&Listed| listed.when == CELL && !stays.contains(&&*listed.chord);
        let leaving: Vec<&Listed> = chords.iter().filter(leaves).collect();
        let ways_out: Vec<&Vec<Event>> = leaving.iter().map(|listed| &listed.keys).collect();
        assert!(!ways_out.is_empty(), "the file lists no way out of a cell");
        let mut keyboard = every_key();
        keyboard.extend(ways_out.iter().flat_map(|keys| keys.iter().cloned()));
        for first in &keyboard {
            let (did, mode) = outcome(Modes::default(), from_ref(first));
            let begins: Vec<_> = leaving
                .iter()
                .filter(|listed| listed.keys[0] == as_listed(first))
                .collect();
            if !begins.is_empty() {
                assert!(
                    !did.iter().any(|does| matches!(does, Does::Send(_))),
                    "{first:?} begins a way out and reached the cell"
                );
                // However the terminal sent its first key, the way out
                // ends as the file lists it, asking only what it says.
                for listed in &begins {
                    let rest = listed.keys[1..].to_vec();
                    let whole: Vec<Event> = [first.clone()].into_iter().chain(rest).collect();
                    assert_eq!(
                        outcome(Modes::default(), &whole),
                        (listed.asks(), Mode::Normal),
                        "{whole:?} is a way out and didn't leave the cell"
                    );
                }
                continue;
            }
            assert_eq!(mode, Mode::Cell, "{first:?} is no way out the file lists");
            assert_eq!(
                did,
                sent(from_ref(first)),
                "{first:?} is the cell's, and it didn't hear it whole"
            );
            // Whatever follows a key that could begin a way out and
            // didn't end one reaches the cell with it, both whole.
            for begun in ways_out.iter().filter(|keys| keys.len() == 2) {
                let both = vec![begun[0].clone(), first.clone()];
                if ways_out.contains(&&both) {
                    continue;
                }
                let (did, mode) = outcome(Modes::default(), &both);
                assert_eq!(mode, Mode::Cell, "{both:?} is no way out the file lists");
                assert_eq!(
                    did,
                    sent(&both),
                    "{both:?} are the cell's, and it didn't hear both whole"
                );
            }
        }
    }

    #[test]
    fn the_line_names_the_first_chord_the_file_lists_as_only_taking_the_keys() {
        assert_eq!(leaving(true).as_deref(), Some("Esc"));
        // A terminal that can't tell Shift+Escape from Escape leaves
        // Escape the cell's, and is named the next listed, which any
        // terminal delivers.
        assert_eq!(leaving(false).as_deref(), Some("Ctrl+\\ Ctrl+N"));
        let cell = "when = \"while the cell has the keys\"\n";
        let escape = format!("[[key]]\nchord = \"Escape\"\n{cell}");
        assert_eq!(taking(&escape, false), None);
        assert_eq!(taking(&escape, true).as_deref(), Some("Esc"));
        // A chord that does a verb as it takes them isn't the one, nor
        // is one listed for Normal, nor a file that lists none.
        let onward = format!("[[key]]\nchord = \"Alt+n\"\n{cell}goes = \"next\"\n");
        let normal = "[[key]]\nchord = \"Escape\"\nwhen = \"in normal mode\"\n";
        assert_eq!(taking(&format!("{onward}{normal}"), true), None);
        let both = format!("{onward}[[key]]\nchord = \"Ctrl+\\\\ Ctrl+N\"\n{cell}");
        assert_eq!(taking(&both, true).as_deref(), Some("Ctrl+\\ Ctrl+N"));
        // Whatever it names takes the keys from a cell and no more.
        let named: Vec<Listed> = chords()
            .into_iter()
            .filter(|listed| listed.when == CELL && listed.goes.is_none())
            .collect();
        let first = named.first().expect("a chord takes the keys");
        assert_eq!(first.chord.replace("Escape", "Esc"), "Esc");
        let place = places(&first.when).remove(0);
        assert_eq!(
            outcome(place, &first.keys),
            (vec![], Mode::Normal),
            "{} does more than take the keys",
            first.chord
        );
    }

    #[test]
    fn a_chord_the_file_lists_as_doing_a_verb_outright_does_it() {
        let named: Vec<Listed> = chords()
            .into_iter()
            .filter(|listed| listed.goes.is_some())
            .collect();
        assert_eq!(
            named.len(),
            4,
            "Alt+n in two places, and Vim's key to the buffer before as a terminal says it"
        );
        for listed in &named {
            let place = places(&listed.when).remove(0);
            assert_eq!(
                outcome(place, &listed.keys),
                (listed.asks(), Mode::Normal),
                "{} doesn't do the verb it names",
                listed.chord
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

    /// Neovim's own word on which runs of keys with an arrow it takes
    /// as the same run with the arrow's letter, each from the same
    /// place of the same lines, by where the cursor rests, what was
    /// yanked and how, and the marks set: a line is the run with the
    /// arrow, the run with its letter, and `same` or `differs`.
    const ARROWS: &str = include_str!("modes/arrows.neovim.txt");

    /// How many lines of `table` the portal takes as Neovim does:
    /// the run with a key and the run with its letters as one where
    /// the line's answer is `same`, and as two where it differs or
    /// `apart` says the portal keeps the key to itself.
    fn taken_as_neovim_takes_them(table: &str, apart: impl Fn(&str) -> bool) -> usize {
        let did = |run: &str| {
            let mut modes = normal();
            let keys: Vec<Event> = run.split(' ').map(one).collect();
            (pressed(&mut modes, &keys), modes.mode)
        };
        let mut as_one = 0;
        for line in table.lines() {
            let said: Vec<&str> = line.split('\t').collect();
            let [with, letters, answer] = said[..] else {
                panic!("a line says two runs and an answer: {line}");
            };
            let same = answer == "same" && !apart(with);
            assert_eq!(did(with) == did(letters), same, "{line}");
            as_one += usize::from(same);
        }
        as_one
    }

    #[test]
    fn an_arrow_is_its_letter_exactly_where_neovim_takes_it_as_the_letter() {
        // Held with Ctrl, Neovim takes Up and Down as the bare
        // arrows. The portal takes no arrow held with a key, as
        // the key language holds every layer of his to.
        let as_one = taken_as_neovim_takes_them(ARROWS, |arrows| arrows.starts_with("Ctrl+"));
        assert_eq!(as_one, 32, "the runs Neovim takes as one");
    }

    /// Neovim's own word on the keys beside the arrows, as `ARROWS`
    /// has it of the arrows: a line is the run with Backspace, Home
    /// or End, alone or with Ctrl, with Insert, or with a Delete
    /// that takes a count's figure back, the run with the letters
    /// it stands for, and `same`. Left out are `y` before Ctrl+End,
    /// which no letters say (moved.rs), and the runs Neovim takes
    /// as one and the portal doesn't: a Backspace that goes on to
    /// the line before, and a Delete in a count typed after `y`.
    const BESIDE: &str = include_str!("modes/beside.neovim.txt");

    #[test]
    fn a_key_beside_the_arrows_is_the_letters_neovim_takes_it_as() {
        let as_one = taken_as_neovim_takes_them(BESIDE, |_| false);
        assert_eq!(as_one, 31, "the runs Neovim takes as one");
    }

    #[test]
    fn a_key_neovim_takes_as_letters_is_listed_as_its_letters_are() {
        // A count's figure is no key of a chord, and a Delete only
        // takes one back.
        let chord = |run: &str| {
            let keys = run.split(' ');
            let keys = keys.filter(|key| !matches!(key.parse::<u32>(), Ok(1..)));
            keys.collect::<Vec<_>>().join(" ")
        };
        let listed = chords();
        let does = |chord: &str| {
            let said = |key: &&Listed| key.chord == chord && key.when.is_empty();
            listed.iter().find(said).map(|key| key.does.clone())
        };
        let mut held = 0;
        for line in BESIDE.lines().filter(|line| !line.contains("Delete")) {
            let said: Vec<&str> = line.split('\t').collect();
            // Only where the key map lists the letters is the key
            // held to their sentence.
            if let Some(as_letters) = does(&chord(said[1])) {
                assert_eq!(does(&chord(said[0])), Some(as_letters), "{line}");
                held += 1;
            }
        }
        assert_eq!(held, 17, "the runs whose letters the key map lists");
    }

    /// Neovim's own word on a key that would change a buffer it
    /// can't change, a terminal's: a line is the run of keys, a
    /// tab, and the message it then held, which is none where the
    /// run was let go.
    const CHANGES: &str = include_str!("modes/changes.neovim.txt");

    #[test]
    fn a_key_that_would_change_the_cell_says_what_neovim_says_and_does_nothing() {
        let mut said = 0;
        for line in CHANGES.lines() {
            let (run, message) = line.split_once('\t').expect("a run, a tab, a message");
            let mut modes = normal();
            let keys: Vec<Event> = run.split(' ').map(one).collect();
            // All it asks of the window is the selection it began.
            let mut did = pressed(&mut modes, &keys);
            did.retain(|did| !matches!(did, Does::Select(_)));
            assert_eq!(did, [], "what {run} does");
            let noted: Vec<&str> = modes.note.iter().flatten().map(String::as_str).collect();
            let neovim: Vec<&str> = Some(message)
                .into_iter()
                .filter(|m| !m.is_empty())
                .collect();
            assert_eq!(noted, neovim, "{run}");
            // Asked over a selection, it ends the selection.
            assert_eq!(modes.selects(), None, "{run} left a selection");
            assert_eq!(modes.mode, Mode::Normal, "{run}");
            said += usize::from(!message.is_empty());
        }
        assert_eq!((said, CHANGES.lines().count()), (63, 66), "the runs read");
    }

    /// Neovim's own word on its put in a terminal's buffer, the
    /// unnamed register holding a word: a line is the run of keys,
    /// the message it then held, and how often the word reached
    /// what ran there. Left out are its puts from a register
    /// named first, which the portal says aren't here, and over
    /// a selection: there Neovim says the selection can't be
    /// changed, puts all the same and leaves it standing, and the
    /// portal says it, puts nothing and ends it (`CHANGES`' way,
    /// held below).
    const PUTS: &str = include_str!("modes/puts.neovim.txt");

    #[test]
    fn a_put_asks_for_what_is_copied_as_often_as_neovim_puts_its_register() {
        for line in PUTS.lines() {
            let said: Vec<&str> = line.split('\t').collect();
            let [run, message, times] = said[..] else {
                panic!("a line says a run, a message and a count: {line}");
            };
            let mut modes = normal();
            let keys: Vec<Event> = run.split(' ').map(one).collect();
            let did = pressed(&mut modes, &keys);
            let put: Vec<String> = did.iter().filter_map(put_times).collect();
            assert_eq!(put, [times], "how often {run} puts");
            let noted: Vec<&str> = modes.note.iter().flatten().map(String::as_str).collect();
            let neovim: Vec<&str> = Some(message)
                .into_iter()
                .filter(|m| !m.is_empty())
                .collect();
            assert_eq!(noted, neovim, "{run}");
            assert_eq!(modes.mode, Mode::Normal, "{run}");
        }
        assert_eq!(PUTS.lines().count(), 3, "the runs read");
        // Over a selection it is a change as any other is.
        let unchanged = "E21: Cannot make changes, 'modifiable' is off";
        for run in ["v p", "V P", "v 3 p", "v w P"] {
            let mut modes = normal();
            let keys: Vec<Event> = run.split(' ').map(one).collect();
            let did = pressed(&mut modes, &keys);
            let put: Vec<String> = did.iter().filter_map(put_times).collect();
            assert_eq!(put, [""; 0], "{run} put");
            let noted: Vec<&str> = modes.note.iter().flatten().map(String::as_str).collect();
            assert_eq!(noted, [unchanged], "{run}");
            assert_eq!(modes.selects(), None, "{run} left a selection");
        }
        // The chord he pastes by with the keys the cell's puts as
        // `p` does with the keys the window's, which his editor's
        // doesn't: over a selection it says what `p` says there.
        for (run, times, said) in [
            ("Ctrl+V", &["1"][..], None),
            ("3 Ctrl+V", &["3"][..], None),
            ("v Ctrl+V", &[][..], Some(unchanged)),
        ] {
            let mut modes = normal();
            let keys: Vec<Event> = run.split(' ').map(one).collect();
            let did = pressed(&mut modes, &keys);
            let put: Vec<String> = did.iter().filter_map(put_times).collect();
            assert_eq!(put, times, "how often {run} puts");
            let noted = modes.note.as_ref().map(|note| note[0].as_str());
            assert_eq!(noted, said, "what {run} said");
            assert_eq!(modes.selects(), None, "{run} left a selection");
        }
    }

    /// How often a put asks for what is copied, as the table
    /// writes a count; nothing of what is no put.
    fn put_times(did: &Does) -> Option<String> {
        match did {
            Does::Puts(times) => Some(times.to_string()),
            _ => None,
        }
    }

    /// What the runs above leave out. An operator that waits says
    /// nothing while it does, and a key that is none of its own is
    /// spent under the operator's own letter. And one to a mark
    /// changes nothing as any other does: his editor says these
    /// words of `d'a` and of `d2'a` where the mark is set, and the
    /// keys alone can't know that one isn't.
    #[test]
    fn an_operator_that_waits_goes_by_its_own_letter_and_one_to_a_mark_changes_nothing() {
        let keys = |run: &str| -> Vec<Event> { run.split(' ').map(one).collect() };
        let unchanged = vec!["E21: Cannot make changes, 'modifiable' is off".to_owned()];
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &keys("d x")), [], "what d x does");
        let spent = modes.note.as_ref().map(|note| note[0].as_str());
        assert_eq!(spent, Some("d x not here"), "which operator waited");
        assert_eq!(pressed(&mut modes, &keys("d 2")), [], "what d 2 does");
        assert_eq!(modes.note, None, "d 2 was said while it waits");
        assert_eq!(pressed(&mut modes, &keys("' a")), [], "what d 2 ' a does");
        assert_eq!(modes.note, Some(unchanged.clone()), "d 2 ' a");
        for run in ["d ' a", "c ` a", "> ' b"] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &keys(run)), [], "what {run} does");
            assert_eq!(modes.note, Some(unchanged.clone()), "{run}");
        }
    }
}
