//! The place asked for after `:Sprout WORDS` named none and the work
//! has no repository to begin in (Joel, 2026-12-10: "if in is
//! required it should prompt me after for it if not provided and not
//! lose what i typed in"). The command line opens again with the
//! work kept and a prompt of its own, as his editor's does for a
//! command that asks: what's typed there is the folder or place,
//! Return starts the work in it, and Return on nothing, Escape,
//! Ctrl+C or Backspace on nothing start none. The work as he typed
//! it is in the line's history either way, and once started so is
//! the line that says both, so Up has it whole the next time.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::command::IN;
use super::{Does, Mode, Modes, Pressed, parts, word_back};

impl Modes {
    /// Asks where the work `words` say begins, on the command line.
    /// Not while the keys are anyone's but the window's at rest in
    /// Normal, since a line opened under hands that are typing or
    /// selecting takes keys meant for something else: false there,
    /// and the window says what names a place.
    pub fn asks_where(&mut self, words: &str) -> bool {
        let rests = self.mode == Mode::Normal && self.selects().is_none();
        if !rests || self.goes() {
            return false;
        }
        self.placing = Some(words.to_owned());
        self.mode = Mode::Command(String::new());
        self.note = self.asking();
        true
    }

    /// Whether the command line is asking where work begins, which
    /// the line shows by its prompt.
    pub fn places(&self) -> bool {
        self.placing.is_some() && matches!(self.mode, Mode::Command(_))
    }

    /// What the line says beside the place being typed: what's asked
    /// first, then the work it's for, then the way out.
    pub(super) fn asking(&self) -> Option<Vec<String>> {
        let words = self.placing.as_ref()?;
        let work = format!("for: {words}");
        Some(parts(&[
            "it needs a repository: a folder or a place",
            &work,
            "Esc leaves it",
        ]))
    }

    /// Takes a key of the line while it asks for a place: the keys
    /// that edit the line edit it, and none goes through the menu or
    /// the lines he ran, which are no places.
    pub(super) fn names_a_place(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        let control = key.modifiers == KeyModifiers::CONTROL;
        let typing = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let Mode::Command(typed) = &mut self.mode else {
            return vec![];
        };
        let leaves = match key.code {
            KeyCode::Esc => true,
            KeyCode::Char('c') if control => true,
            KeyCode::Char('u') if control => {
                typed.clear();
                false
            }
            KeyCode::Char('w') if control => {
                word_back(typed);
                false
            }
            code if code == KeyCode::Backspace || (control && code == KeyCode::Char('h')) => {
                typed.pop().is_none()
            }
            KeyCode::Enter => {
                let place = typed.trim().to_owned();
                if !place.is_empty() {
                    return self.starts_in(&place, now);
                }
                true
            }
            KeyCode::Char(letter) if typing => {
                typed.push(letter);
                false
            }
            _ => false,
        };
        if leaves {
            // The work asked about goes with the line, at the next
            // thing the window's terminal says.
            self.mode = self.ended();
            let kept = ": and Up has it as typed";
            self.note = Some(parts(&["not sprouted: no place named", kept]));
        } else {
            self.note = self.asking();
        }
        vec![]
    }

    /// Starts the work asked about in `place`, and keeps the line
    /// that says both as the newest he ran.
    fn starts_in(&mut self, place: &str, now: Instant) -> Vec<Does> {
        let Some(words) = self.placing.take() else {
            return vec![];
        };
        self.history.keep(&format!("Sprout {IN}{place} {words}"));
        self.mode = self.ended();
        self.note = None;
        // Held, Return would give the cell the keys.
        self.asked = Some((KeyCode::Enter, now, Pressed::Once));
        vec![Does::Sprout {
            words,
            place: Some(place.to_owned()),
        }]
    }
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;
    use std::time::Duration;

    use alacritty_terminal::term::TermMode;
    use crossterm::event::{Event, KeyCode};

    use super::super::tests::{letter, normal, noted};
    use super::*;
    use crate::pressed::{CONTROL, NONE, key, pressed};

    const WORK: &str = "mend the gate's hinge";
    const ASKS: [&str; 3] = [
        "it needs a repository: a folder or a place",
        "for: mend the gate's hinge",
        "Esc leaves it",
    ];
    const LEFT: [&str; 2] = ["not sprouted: no place named", ": and Up has it as typed"];

    fn typed(words: &str) -> Vec<Event> {
        words.chars().map(letter).collect()
    }

    /// The window at rest in Normal, `:Sprout WORK` run and the ask
    /// for its place opened, as the node's answer opens it.
    fn asked() -> Modes {
        let mut modes = normal();
        let mut keys = typed(&format!(":Sprout {WORK}"));
        keys.push(key(KeyCode::Enter, NONE));
        let does = pressed(&mut modes, &keys);
        assert_eq!(does.len(), 1, "the work was asked for: {does:?}");
        assert!(modes.asks_where(WORK), "Normal at rest is asked");
        modes
    }

    fn enter() -> Event {
        key(KeyCode::Enter, NONE)
    }

    #[test]
    fn the_ask_opens_an_empty_line_that_says_what_it_is_for() {
        let modes = asked();
        assert_eq!(modes.mode, Mode::Command(String::new()));
        assert!(modes.places(), "the line asks for a place");
        assert_eq!(noted(&modes), ASKS);
    }

    #[test]
    fn return_on_a_place_starts_the_work_there_and_keeps_the_whole_line() {
        let mut modes = asked();
        let mut keys = typed(" ~/src/reef ");
        keys.push(enter());
        let does = pressed(&mut modes, &keys);
        let started = Does::Sprout {
            words: WORK.to_owned(),
            place: Some("~/src/reef".to_owned()),
        };
        assert_eq!(does, [started]);
        assert_eq!(modes.mode, Mode::Normal);
        assert!(!modes.places(), "the ask is over");
        assert_eq!(noted(&modes), [""; 0], "a started sprout says itself");
        // Up has the line that says both, and before it the one typed.
        let up = key(KeyCode::Up, NONE);
        pressed(&mut modes, &[letter(':'), up.clone()]);
        let whole = format!("Sprout ++in=~/src/reef {WORK}");
        assert_eq!(modes.mode, Mode::Command(whole));
        pressed(&mut modes, &[up]);
        assert_eq!(modes.mode, Mode::Command(format!("Sprout {WORK}")));
    }

    #[test]
    fn return_held_after_it_named_a_place_is_nobody_s() {
        let mut modes = asked();
        pressed(&mut modes, &typed("reef"));
        let now = Instant::now();
        let does = modes.take(&enter(), TermMode::empty(), now);
        assert_eq!(does.len(), 1, "Return started the work: {does:?}");
        let soon = now + Duration::from_millis(200);
        assert!(modes.still_held(&enter(), soon), "Return held was typed");
    }

    #[test]
    fn the_line_s_editing_keys_edit_the_place_and_the_ask_stays() {
        let mut modes = asked();
        let mut keys = typed("src/reef  wrong");
        keys.push(key(KeyCode::Char('w'), CONTROL));
        keys.push(key(KeyCode::Backspace, NONE));
        keys.push(key(KeyCode::Char('h'), CONTROL));
        assert_eq!(pressed(&mut modes, &keys), []);
        assert_eq!(modes.mode, Mode::Command("src/reef".to_owned()));
        assert_eq!(noted(&modes), ASKS);
        // No key goes through commands or the lines he ran.
        let through = [
            key(KeyCode::Tab, NONE),
            key(KeyCode::BackTab, NONE),
            key(KeyCode::Up, NONE),
            key(KeyCode::Down, NONE),
            key(KeyCode::Char('p'), CONTROL),
            key(KeyCode::Char('n'), CONTROL),
            key(KeyCode::Char('y'), CONTROL),
            key(KeyCode::Char('e'), CONTROL),
        ];
        for through in through {
            assert_eq!(pressed(&mut modes, from_ref(&through)), []);
            let stays = Mode::Command("src/reef".to_owned());
            assert_eq!(modes.mode, stays, "after {through:?}");
            assert_eq!(noted(&modes), ASKS, "after {through:?}");
        }
        pressed(&mut modes, &[key(KeyCode::Char('u'), CONTROL)]);
        assert_eq!(modes.mode, Mode::Command(String::new()));
        assert!(modes.places(), "an emptied line asks still");
    }

    #[test]
    fn leaving_the_ask_starts_nothing_and_says_the_work_is_kept() {
        let ways: [(&str, Vec<Event>); 6] = [
            ("Escape", vec![key(KeyCode::Esc, NONE)]),
            ("Ctrl+C", vec![key(KeyCode::Char('c'), CONTROL)]),
            ("Backspace on nothing", vec![key(KeyCode::Backspace, NONE)]),
            ("Ctrl+H on nothing", vec![key(KeyCode::Char('h'), CONTROL)]),
            ("Return on nothing", vec![enter()]),
            ("Return on spaces", vec![letter(' '), letter(' '), enter()]),
        ];
        for (way, keys) in ways {
            let mut modes = asked();
            assert_eq!(pressed(&mut modes, &keys), [], "{way} started work");
            assert_eq!(modes.mode, Mode::Normal, "after {way}");
            assert!(!modes.places(), "{way} left the ask standing");
            assert_eq!(noted(&modes), LEFT, "after {way}");
            // The work is the newest line he ran, as he typed it.
            pressed(&mut modes, &[letter(':'), key(KeyCode::Up, NONE)]);
            let kept = Mode::Command(format!("Sprout {WORK}"));
            assert_eq!(modes.mode, kept, "after {way}");
            // And that line is a command's again, not a place's.
            assert!(!modes.places(), "{way} left a place asked for");
        }
    }

    #[test]
    fn a_place_left_half_typed_starts_nothing_later() {
        let mut modes = asked();
        let mut keys = typed("src/reef");
        keys.push(key(KeyCode::Esc, NONE));
        assert_eq!(pressed(&mut modes, &keys), []);
        // The next line run is a command, and names no command.
        let mut keys = typed(":src/reef");
        keys.push(enter());
        assert_eq!(pressed(&mut modes, &keys), []);
        assert_eq!(noted(&modes), ["no command src/reef", ":q closes"]);
    }

    #[test]
    fn nothing_is_asked_while_the_keys_are_at_something_else() {
        // At rest in the cell, the keys are the cell's.
        let mut modes = Modes::default();
        assert!(!modes.asks_where(WORK), "asked over the cell's keys");
        assert_eq!(modes.mode, Mode::Cell);
        // A command half typed is his.
        let mut modes = normal();
        pressed(&mut modes, &typed(":ls"));
        assert!(!modes.asks_where(WORK), "asked over a command");
        assert_eq!(modes.mode, Mode::Command("ls".to_owned()));
        assert!(!modes.places(), "a command took the ask's prompt");
        // So is a selection, and the leader waiting for its verb.
        let mut modes = normal();
        pressed(&mut modes, &[letter('v')]);
        assert!(!modes.asks_where(WORK), "asked over a selection");
        let mut modes = normal();
        pressed(&mut modes, &[letter(' ')]);
        assert!(!modes.asks_where(WORK), "asked over the leader");
        assert_eq!(modes.mode, Mode::Normal);
    }

    #[test]
    fn a_paste_into_the_ask_is_the_place_and_the_ask_stays() {
        let mut modes = asked();
        let does = pressed(&mut modes, &[Event::Paste("~/src/reef\n".to_owned())]);
        assert_eq!(does, []);
        assert_eq!(modes.mode, Mode::Command("~/src/reef".to_owned()));
        assert_eq!(noted(&modes), ASKS);
    }
}
