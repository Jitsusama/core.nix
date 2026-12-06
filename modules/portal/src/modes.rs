//! Where a key goes, and what it does there. The window is modal as his
//! Neovim is over a terminal buffer: at rest every key is the cell's, so
//! Escape reaches pi; Shift+Escape stops the typing, as it does there, or
//! Ctrl+\ Ctrl+N where a terminal can't tell Shift+Escape from Escape;
//! and then the keys are the portal's own, in Vim's normal mode and its
//! command line (docs/design.md, Vi's Keys).
//!
//! Normal has no cursor yet, so it has only the keys Vim scrolls a window
//! by, and the rest say they aren't here rather than doing half of what
//! Vim's do.

use std::time::{Duration, Instant};

use alacritty_terminal::term::TermMode;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::keys;

/// How long a key that could begin a pair waits for its second: his
/// Neovim's `timeoutlen`.
const PAIR: Duration = Duration::from_millis(300);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The keys go to the cell.
    Cell,
    /// The keys are the portal's: standing on the cell.
    Normal,
    /// The keys type a command of the portal's.
    Command(String),
}

/// How far the cell's screen moves through what scrolled off its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// By lines, back where it's more than none.
    Lines(i32),
    /// By half a screen, back or on.
    Half {
        back: bool,
    },
    /// By a screen, back or on.
    Screen {
        back: bool,
    },
    Top,
    Bottom,
}

/// What a key did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Does {
    /// Bytes for the cell, as its terminal would send them.
    Send(Vec<u8>),
    Scroll(Move),
    /// The window closes; the cell runs on.
    Leave,
}

/// The commands the command line knows, each with what it does.
const COMMANDS: [(&str, &str); 2] = [("q", "closes"), ("quit", "closes")];

#[derive(Debug)]
pub struct Modes {
    pub mode: Mode,
    /// A note for the moment, said until the next key: its parts, which
    /// the line joins with its separator.
    pub note: Option<Vec<String>>,
    /// Ctrl+\, held back until the next key says whether it began the
    /// way out of the cell or was the cell's own, and its release after
    /// it where the window's terminal says one.
    held: Vec<Event>,
    /// The key that gave the keys back to the cell, until it's let go:
    /// its press was the portal's, so the cell hears nothing more of it.
    gave: Option<KeyCode>,
    /// The first key of a pair, and when it was pressed.
    pair: Option<(char, Instant)>,
}

impl Default for Modes {
    /// A window at rest: the keys are the cell's.
    fn default() -> Self {
        Self {
            mode: Mode::Cell,
            note: None,
            held: Vec::new(),
            gave: None,
            pair: None,
        }
    }
}

impl Modes {
    /// Takes one thing the window's terminal said, a key, a paste or a
    /// change of focus, and says what it does. `cell` is the modes the
    /// cell has its terminal in, by which anything sent to it is spelt.
    pub fn take(&mut self, event: &Event, cell: TermMode, now: Instant) -> Vec<Does> {
        let Event::Key(key) = event else {
            // A paste is the cell's only while the keys are; focus is
            // told to it always, since the window is its terminal.
            let passes = self.mode == Mode::Cell || !matches!(event, Event::Paste(_));
            return keys::typed(event, cell)
                .filter(|_| passes)
                .map(Does::Send)
                .into_iter()
                .collect();
        };
        match self.mode {
            Mode::Cell => self.typing(event, key, cell),
            _ if key.kind == KeyEventKind::Release => Vec::new(),
            Mode::Normal => self.normal(key, now),
            Mode::Command(_) => self.command(key),
        }
    }

    fn typing(&mut self, event: &Event, key: &KeyEvent, cell: TermMode) -> Vec<Does> {
        let send = |event: &Event| keys::typed(event, cell).map(Does::Send);
        if self.gave == Some(key.code) {
            match key.kind {
                // Pressed anew, it's the cell's own key.
                KeyEventKind::Press => self.gave = None,
                KeyEventKind::Repeat => return vec![],
                KeyEventKind::Release => {
                    self.gave = None;
                    return vec![];
                }
            }
        }
        if keys::stops_typing(key) {
            self.held.clear();
            self.mode = Mode::Normal;
            return vec![];
        }
        if !self.held.is_empty() {
            if keys::ends_leaving(key) {
                self.held.clear();
                self.mode = Mode::Normal;
                return vec![];
            }
            // A release while Ctrl+\ is held is its own, for a terminal
            // that says one, and is held with it: sent now, the cell
            // would hear a key let go that it never heard pressed.
            if key.kind == KeyEventKind::Release {
                self.held.push(event.clone());
                return vec![];
            }
            let held = std::mem::take(&mut self.held);
            return held.iter().chain([event]).filter_map(send).collect();
        }
        if keys::starts_leaving(key) {
            self.held.push(event.clone());
            return vec![];
        }
        send(event).into_iter().collect()
    }

    fn normal(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        self.note = None;
        let first = self
            .pair
            .take()
            .filter(|(_, pressed)| now.duration_since(*pressed) <= PAIR)
            .map(|(first, _)| first);
        let control = key.modifiers == KeyModifiers::CONTROL;
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        match (first, key.code) {
            (Some('g'), KeyCode::Char('g')) if plain => vec![Does::Scroll(Move::Top)],
            (Some('Z'), KeyCode::Char('Z')) if plain => vec![Does::Leave],
            (_, KeyCode::Char(pair @ ('g' | 'Z'))) if plain => {
                self.pair = Some((pair, now));
                vec![]
            }
            (_, KeyCode::Char('i' | 'a') | KeyCode::Enter) if plain => {
                self.mode = Mode::Cell;
                self.gave = Some(key.code);
                vec![Does::Scroll(Move::Bottom)]
            }
            (_, KeyCode::Char(':')) if plain => {
                self.mode = Mode::Command(String::new());
                self.note = Some(menu(""));
                vec![]
            }
            (_, KeyCode::Char('G')) if plain => vec![Does::Scroll(Move::Bottom)],
            (_, KeyCode::Char('e')) if control => vec![Does::Scroll(Move::Lines(-1))],
            (_, KeyCode::Char('y')) if control => vec![Does::Scroll(Move::Lines(1))],
            (_, KeyCode::Char('d')) if control => vec![Does::Scroll(Move::Half { back: false })],
            (_, KeyCode::Char('u')) if control => vec![Does::Scroll(Move::Half { back: true })],
            (_, KeyCode::Char('f')) if control => {
                vec![Does::Scroll(Move::Screen { back: false })]
            }
            (_, KeyCode::Char('b')) if control => vec![Does::Scroll(Move::Screen { back: true })],
            (_, KeyCode::PageDown) => vec![Does::Scroll(Move::Screen { back: false })],
            (_, KeyCode::PageUp) => vec![Does::Scroll(Move::Screen { back: true })],
            // Escape cancels a waiting key and closes nothing, ever.
            (_, KeyCode::Esc) => vec![],
            (_, KeyCode::Char('q')) if plain => {
                self.note = Some(parts(&["q does nothing", ":q closes"]));
                vec![]
            }
            (_, code) => {
                let named = match code {
                    KeyCode::Char(letter) if control => format!("Ctrl+{letter}"),
                    KeyCode::Char(letter) if plain => letter.to_string(),
                    _ => "that key".to_owned(),
                };
                let not_here = format!("{named} not here");
                self.note = Some(parts(&[&not_here, "i types", ":q closes"]));
                vec![]
            }
        }
    }

    fn command(&mut self, key: &KeyEvent) -> Vec<Does> {
        let Mode::Command(typed) = &mut self.mode else {
            return vec![];
        };
        let control = key.modifiers == KeyModifiers::CONTROL;
        match key.code {
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Char('c') if control => self.mode = Mode::Normal,
            KeyCode::Char('u') if control => typed.clear(),
            KeyCode::Char('w') if control => {
                let kept = typed.trim_end().rfind(' ').map_or(0, |space| space + 1);
                typed.truncate(kept);
            }
            code if code == KeyCode::Backspace || (control && code == KeyCode::Char('h')) => {
                // Backspace on an empty line gives normal, as Vim's does.
                if typed.pop().is_none() {
                    self.mode = Mode::Normal;
                }
            }
            KeyCode::Enter => {
                let asked = typed.trim().trim_end_matches('!').to_owned();
                self.mode = Mode::Normal;
                self.note = None;
                if asked.is_empty() {
                    return vec![];
                }
                if COMMANDS.iter().any(|(name, _)| *name == asked) {
                    return vec![Does::Leave];
                }
                let unknown = format!("no command {asked}");
                self.note = Some(parts(&[&unknown, ":q closes"]));
                return vec![];
            }
            KeyCode::Char(letter) if !control => typed.push(letter),
            _ => {}
        }
        self.note = match &self.mode {
            Mode::Command(typed) => Some(menu(typed)),
            _ => None,
        };
        vec![]
    }
}

fn parts(words: &[&str]) -> Vec<String> {
    words.iter().map(|part| (*part).to_owned()).collect()
}

/// The commands that could finish what's typed, each by what it does:
/// the command line's menu, said at the line's right.
fn menu(typed: &str) -> Vec<String> {
    let typed = typed.trim();
    let offered: Vec<String> = COMMANDS
        .iter()
        .filter(|(name, _)| name.starts_with(typed))
        .map(|(name, does)| format!("{name} {does}"))
        .collect();
    if offered.is_empty() {
        return parts(&["no command starts so"]);
    }
    offered
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: KeyModifiers = KeyModifiers::NONE;
    const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
    const CONTROL: KeyModifiers = KeyModifiers::CONTROL;

    fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
        Event::Key(KeyEvent::new(code, modifiers))
    }

    fn letter(letter: char) -> Event {
        let modifiers = if letter.is_uppercase() { SHIFT } else { NONE };
        key(KeyCode::Char(letter), modifiers)
    }

    /// Presses each key in turn, a moment apart, and gives what they did.
    fn pressed(modes: &mut Modes, keys: &[Event]) -> Vec<Does> {
        let now = Instant::now();
        keys.iter()
            .flat_map(|key| modes.take(key, TermMode::empty(), now))
            .collect()
    }

    fn noted(modes: &Modes) -> Vec<&str> {
        modes.note.iter().flatten().map(String::as_str).collect()
    }

    fn normal() -> Modes {
        let mut modes = Modes::default();
        pressed(&mut modes, &[key(KeyCode::Esc, SHIFT)]);
        assert_eq!(modes.mode, Mode::Normal);
        modes
    }

    #[test]
    fn at_rest_every_key_is_the_cell_s_escape_included() {
        let mut modes = Modes::default();
        let did = pressed(
            &mut modes,
            &[letter('q'), key(KeyCode::Esc, NONE), letter(':')],
        );
        assert_eq!(
            did,
            [
                Does::Send(b"q".to_vec()),
                Does::Send(vec![0x1b]),
                Does::Send(b":".to_vec())
            ]
        );
        assert_eq!(modes.mode, Mode::Cell);
    }

    #[test]
    fn shift_escape_stops_the_typing_and_sends_the_cell_nothing() {
        let mut modes = Modes::default();
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, SHIFT)]), []);
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn vim_s_two_keys_stop_the_typing_where_shift_escape_can_t_be_told() {
        let mut modes = Modes::default();
        let did = pressed(
            &mut modes,
            &[
                key(KeyCode::Char('4'), CONTROL),
                key(KeyCode::Char('n'), CONTROL),
            ],
        );
        assert_eq!(did, []);
        assert_eq!(modes.mode, Mode::Normal);
    }

    /// The modes pi asks its terminal for, a key's release among them.
    fn pi() -> TermMode {
        TermMode::DISAMBIGUATE_ESC_CODES | TermMode::REPORT_EVENT_TYPES
    }

    fn released(code: KeyCode, modifiers: KeyModifiers) -> Event {
        Event::Key(KeyEvent::new_with_kind(
            code,
            modifiers,
            KeyEventKind::Release,
        ))
    }

    #[test]
    fn a_cell_that_hears_releases_hears_none_of_a_key_it_never_heard_pressed() {
        let mut modes = Modes::default();
        let now = Instant::now();
        let leaving = [
            key(KeyCode::Char('\\'), CONTROL),
            released(KeyCode::Char('\\'), CONTROL),
            key(KeyCode::Char('n'), CONTROL),
        ];
        let did: Vec<Does> = leaving
            .iter()
            .flat_map(|key| modes.take(key, pi(), now))
            .collect();
        assert_eq!(did, [], "the way out of the cell sent the cell something");
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn the_key_that_gives_the_keys_back_is_never_said_let_go_to_the_cell() {
        for back in [KeyCode::Char('i'), KeyCode::Char('a'), KeyCode::Enter] {
            let mut modes = normal();
            let now = Instant::now();
            let typed = [
                key(back, NONE),
                released(back, NONE),
                letter('x'),
                released(KeyCode::Char('x'), NONE),
            ];
            let did: Vec<Does> = typed
                .iter()
                .flat_map(|key| modes.take(key, pi(), now))
                .collect();
            let sequence = |rest: &str| Does::Send([&[0x1b, b'['], rest.as_bytes()].concat());
            assert_eq!(
                did,
                [
                    Does::Scroll(Move::Bottom),
                    Does::Send(b"x".to_vec()),
                    sequence("120;1:3u")
                ],
                "{back:?} gave the keys back and was then said to the cell"
            );
        }
    }

    #[test]
    fn the_key_that_gave_the_keys_back_repeats_into_nothing_and_types_once_pressed_anew() {
        for back in [KeyCode::Char('i'), KeyCode::Enter] {
            let mut modes = normal();
            let now = Instant::now();
            let held = Event::Key(KeyEvent::new_with_kind(back, NONE, KeyEventKind::Repeat));
            let typed = [
                key(back, NONE),
                held.clone(),
                held,
                key(back, NONE),
                released(back, NONE),
            ];
            let did: Vec<Does> = typed
                .iter()
                .flat_map(|key| modes.take(key, pi(), now))
                .collect();
            assert_eq!(
                did.first(),
                Some(&Does::Scroll(Move::Bottom)),
                "{back:?} didn't give the keys back"
            );
            // Return's release is never said to a cell that didn't ask
            // for every key as a sequence, so only the letter's follows.
            let (typed, let_go): (&[u8], &[u8]) = match back {
                KeyCode::Enter => (b"\r", b""),
                _ => (b"i", b"\x1b[105;1:3u"),
            };
            let sent: Vec<u8> = did[1..]
                .iter()
                .flat_map(|did| match did {
                    Does::Send(bytes) => bytes.clone(),
                    _ => Vec::new(),
                })
                .collect();
            assert_eq!(
                sent,
                [typed, let_go].concat(),
                "{back:?} held was typed into the cell, or pressed anew wasn't"
            );
        }
    }

    #[test]
    fn ctrl_backslash_that_was_the_cell_s_own_is_pressed_before_it_s_let_go() {
        let mut modes = Modes::default();
        let now = Instant::now();
        let typed = [
            key(KeyCode::Char('\\'), CONTROL),
            released(KeyCode::Char('\\'), CONTROL),
            letter('x'),
        ];
        let did: Vec<Does> = typed
            .iter()
            .flat_map(|key| modes.take(key, pi(), now))
            .collect();
        let sequence = |rest: &str| Does::Send([&[0x1b, b'['], rest.as_bytes()].concat());
        assert_eq!(
            did,
            [
                sequence("92;5u"),
                sequence("92;5:3u"),
                Does::Send(b"x".to_vec())
            ]
        );
    }

    #[test]
    fn ctrl_backslash_before_any_other_key_was_the_cell_s_own() {
        let mut modes = Modes::default();
        let did = pressed(&mut modes, &[key(KeyCode::Char('4'), CONTROL), letter('x')]);
        assert_eq!(did, [Does::Send(vec![0x1c]), Does::Send(b"x".to_vec())]);
        assert_eq!(modes.mode, Mode::Cell);
    }

    #[test]
    fn i_a_and_return_give_the_keys_back_to_the_cell_at_its_newest() {
        for back in [letter('i'), letter('a'), key(KeyCode::Enter, NONE)] {
            let mut modes = normal();
            assert_eq!(pressed(&mut modes, &[back]), [Does::Scroll(Move::Bottom)]);
            assert_eq!(modes.mode, Mode::Cell);
        }
    }

    #[test]
    fn normal_sends_the_cell_no_key() {
        let mut modes = normal();
        let did = pressed(
            &mut modes,
            &[letter('x'), letter('d'), key(KeyCode::Esc, NONE)],
        );
        assert_eq!(did, []);
        assert_eq!(modes.mode, Mode::Normal, "Escape left normal");
    }

    #[test]
    fn vim_s_scrolling_keys_move_through_what_scrolled_off() {
        let mut modes = normal();
        let did = pressed(
            &mut modes,
            &[
                key(KeyCode::Char('y'), CONTROL),
                key(KeyCode::Char('e'), CONTROL),
                key(KeyCode::Char('u'), CONTROL),
                key(KeyCode::Char('d'), CONTROL),
                key(KeyCode::Char('b'), CONTROL),
                key(KeyCode::Char('f'), CONTROL),
                letter('g'),
                letter('g'),
                letter('G'),
            ],
        );
        assert_eq!(
            did,
            [
                Move::Lines(1),
                Move::Lines(-1),
                Move::Half { back: true },
                Move::Half { back: false },
                Move::Screen { back: true },
                Move::Screen { back: false },
                Move::Top,
                Move::Bottom,
            ]
            .map(Does::Scroll)
        );
    }

    #[test]
    fn a_pair_s_first_key_waits_only_his_timeoutlen() {
        let mut modes = normal();
        let now = Instant::now();
        assert_eq!(modes.take(&letter('g'), TermMode::empty(), now), []);
        let late = now + PAIR + Duration::from_millis(1);
        assert_eq!(
            modes.take(&letter('g'), TermMode::empty(), late),
            [],
            "a g long after another went to the top"
        );
    }

    #[test]
    fn colon_q_and_zz_close_the_window_and_escape_never_does() {
        let mut modes = normal();
        let did = pressed(
            &mut modes,
            &[letter(':'), letter('q'), key(KeyCode::Enter, NONE)],
        );
        assert_eq!(did, [Does::Leave]);
        let mut modes = normal();
        assert_eq!(
            pressed(&mut modes, &[letter('Z'), letter('Z')]),
            [Does::Leave]
        );
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[key(KeyCode::Esc, NONE)]), []);
    }

    #[test]
    fn the_command_line_lists_what_could_finish_what_s_typed() {
        let mut modes = normal();
        pressed(&mut modes, &[letter(':')]);
        assert_eq!(noted(&modes), ["q closes", "quit closes"]);
        pressed(&mut modes, &[letter('q'), letter('u')]);
        assert_eq!(modes.mode, Mode::Command("qu".to_owned()));
        assert_eq!(noted(&modes), ["quit closes"]);
        pressed(&mut modes, &[letter('x')]);
        assert_eq!(noted(&modes), ["no command starts so"]);
    }

    #[test]
    fn the_command_line_is_left_by_escape_and_by_erasing_past_its_start() {
        let mut modes = normal();
        pressed(
            &mut modes,
            &[letter(':'), letter('q'), key(KeyCode::Esc, NONE)],
        );
        assert_eq!(modes.mode, Mode::Normal);
        assert_eq!(modes.note, None);
        pressed(
            &mut modes,
            &[
                letter(':'),
                letter('q'),
                key(KeyCode::Backspace, NONE),
                key(KeyCode::Backspace, NONE),
            ],
        );
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn a_command_nobody_knows_is_said_and_does_nothing() {
        let mut modes = normal();
        let did = pressed(
            &mut modes,
            &[letter(':'), letter('w'), key(KeyCode::Enter, NONE)],
        );
        assert_eq!(did, []);
        assert_eq!(noted(&modes), ["no command w", ":q closes"]);
    }

    #[test]
    fn a_key_with_no_meaning_says_so_until_the_next() {
        let mut modes = normal();
        pressed(&mut modes, &[letter('q')]);
        assert_eq!(noted(&modes), ["q does nothing", ":q closes"]);
        pressed(&mut modes, &[letter('j')]);
        assert_eq!(noted(&modes), ["j not here", "i types", ":q closes"]);
        pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
        assert_eq!(modes.note, None);
    }

    #[test]
    fn a_paste_is_the_cell_s_only_while_the_keys_are() {
        let paste = Event::Paste("words".to_owned());
        let mut modes = Modes::default();
        assert_eq!(
            pressed(&mut modes, std::slice::from_ref(&paste)),
            [Does::Send(b"words".to_vec())]
        );
        let mut modes = normal();
        assert_eq!(pressed(&mut modes, &[paste]), []);
    }
}
