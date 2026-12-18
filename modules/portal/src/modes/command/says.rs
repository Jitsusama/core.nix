//! The command that says his words to the session he reads carries
//! them whole to the window, and says nothing where he typed none.
//! Over the record of another session the keys that begin typing
//! open the line with it typed, since that session has no prompt
//! there to give them to.

use std::time::Instant;

use crossterm::event::{KeyEvent, KeyEventKind};

use super::super::{Does, Mode, Modes, parts};

impl Modes {
    /// What `:Say` does with what follows it: his words go as he
    /// typed them but for the space round them, over a list too,
    /// which they take away since they are for the session shown
    /// under it. None are none to say: Vim's own words for it.
    pub(super) fn says(&mut self, after: &str) -> Vec<Does> {
        if after.is_empty() {
            self.note = Some(parts(&["E471: Argument required"]));
            return vec![];
        }
        self.mode = Mode::Normal;
        vec![Does::Say(after.to_owned())]
    }

    /// Opens the command line with `:Say` and a space typed, the
    /// caret after them, for the window where a key gave the keys
    /// over the record of another session (window/recording.rs):
    /// what he types next is his line to it, Return says it and
    /// Escape leaves the line with the record still shown.
    pub fn opens_his_line(&mut self) {
        self.commands(None);
        self.mode = Mode::Command("Say ".to_owned());
    }

    /// What a key pressed on the command line does: nothing where
    /// it is the one that opened his line, held on since, as its
    /// repeats send a cell nothing where it gave one the keys.
    /// Pressed anew it is a letter like any.
    pub(in crate::modes) fn on_the_line(&mut self, key: &KeyEvent, now: Instant) -> Vec<Does> {
        if self.gave == Some(key.code) {
            if key.kind == KeyEventKind::Repeat {
                return vec![];
            }
            self.gave = None;
        }
        self.command(key, now)
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};

    use crate::modes::command::tests::ran;
    use crate::modes::tests::{letter, normal};
    use crate::modes::{Does, Mode};
    use crate::pressed::{NONE, key, pressed};

    #[test]
    fn say_carries_his_words_to_the_window_and_leaves_the_keys_in_normal() {
        for line in ["Say", "Sa"] {
            let mut modes = normal();
            let said = [Does::Say("mend the tide's flake".to_owned())];
            let typed = format!("{line}  mend the tide's flake ");
            assert_eq!(ran(&mut modes, &typed), said, ":{line} and his words");
            assert_eq!(modes.mode, Mode::Normal, ":{line} floated a list");
            assert_eq!(modes.note, None, "what :{line} says");
            // Over a list it takes that list away: the words are for
            // the session shown under it.
            let mut modes = normal();
            pressed(&mut modes, &[letter(' '), letter('f'), letter('g')]);
            pressed(&mut modes, &[key(KeyCode::Esc, NONE)]);
            assert_eq!(ran(&mut modes, &typed), said, ":{line} over a list");
            assert_eq!(modes.mode, Mode::Normal, ":{line} left the list");
        }
    }

    /// The letter `i` as a terminal says it held on or let go.
    fn still(kind: KeyEventKind) -> Event {
        Event::Key(KeyEvent::new_with_kind(KeyCode::Char('i'), NONE, kind))
    }

    #[test]
    fn his_line_opens_with_say_typed_and_the_key_that_opened_it_held_on_types_nothing() {
        let mut modes = normal();
        // A line left with its caret moved back leaves his alone.
        let back = [key(KeyCode::Left, NONE), key(KeyCode::Esc, NONE)];
        pressed(&mut modes, &[letter(':'), letter('a'), letter('b')]);
        pressed(&mut modes, &back);
        pressed(&mut modes, &[letter('i')]);
        assert_eq!(modes.mode, Mode::Cell, "i gave the cell no keys");
        modes.opens_his_line();
        let opened = Mode::Command("Say ".to_owned());
        assert_eq!(modes.mode, opened, "the line it opened");
        assert_eq!(modes.caret(), 4, "the caret is not after it");
        // Held on, the key types nothing; nor does its release.
        let held = [KeyEventKind::Repeat, KeyEventKind::Repeat];
        pressed(&mut modes, &held.map(still));
        assert_eq!(modes.mode, opened, "the key held on typed");
        pressed(&mut modes, &[still(KeyEventKind::Release)]);
        assert_eq!(modes.mode, opened, "the key let go typed");
        // Pressed anew it is a letter of his words, held on too.
        pressed(&mut modes, &[letter('i'), still(KeyEventKind::Repeat)]);
        pressed(&mut modes, &[letter('t')]);
        let run = pressed(&mut modes, &[key(KeyCode::Enter, NONE)]);
        assert_eq!(run, [Does::Say("iit".to_owned())], "what Return said");
        assert_eq!(modes.mode, Mode::Normal, "where the keys are after");
    }

    #[test]
    fn say_with_no_words_or_a_bang_says_so_in_vim_s_words_and_says_nothing() {
        for (line, says) in [
            ("Say", "E471: Argument required"),
            ("Say   ", "E471: Argument required"),
            ("Say!", "E477: No ! allowed"),
            ("Say! mend it", "E477: No ! allowed"),
        ] {
            let mut modes = normal();
            assert_eq!(ran(&mut modes, line), [], ":{line} said something");
            assert_eq!(modes.note, Some(vec![says.to_owned()]), ":{line}");
        }
    }
}
