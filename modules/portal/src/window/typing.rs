//! Whose the keys are, said to the journal each time that changes,
//! with the kind of thing the window had just heard. He typed words
//! at the window, each key said on the line not to be here (his
//! journal of 2026-12-11 holds eleven such lines over two windows),
//! and no line before them said what had taken the keys from the
//! cell: a key of his, the pointer's wheel, or a cell the window
//! came to show by no hand of his. The line named the mode all
//! along; the journal now keeps when it changed and by what.
//!
//! A note the line showed is in the journal word for word, and
//! his editor's own words for a slip name no key: his journal of
//! 2026-12-12 holds an E21 with nothing to say which key it came
//! at. So a key the window took as its own, at rest or over a
//! list, is named beside the note it drew, and no other key is
//! (`key`).

use std::io::Write;
use std::time::Instant;

use crossterm::event::{Event, KeyEventKind};

use super::{Told, Window};
use crate::modes::{self, Mode};

/// Whether an event is something Joel does, and not what the terminal
/// says of its focus, which the cell shown may or may not ask for.
pub(super) fn his(event: &Event) -> bool {
    match event {
        Event::Key(key) => key.kind != KeyEventKind::Release,
        Event::Paste(_) => true,
        _ => false,
    }
}

/// The kind of thing `told` is, as the journal says what the keys
/// changed hands by. A key is not named here: one that went to a
/// cell is his words there, and one the window took is said by the
/// note its line showed, and beside it where it drew one (`key`).
pub(super) fn by(told: &Told) -> &'static str {
    match told {
        Told::Terminal(Event::Key(_), _) => "a key",
        Told::Terminal(Event::Mouse(_), _) => "the pointer",
        Told::Terminal(Event::Paste(_), _) => "a paste",
        Told::Cell(..) => "what a cell said",
        Told::Node(_) | Told::Reach(_) => "what the node said",
        Told::Outside(_) => "what was asked from outside",
        _ => "nothing he pressed",
    }
}

/// The key `told` is, by the name a note says one in, where it was
/// pressed while the keys were the window's own at rest or over a
/// list, which is what `mode` was before it: the one kind of key
/// the journal names, beside a note it drew. A key typed into a
/// cell, a command line, the finder or a search is his words and
/// is never one.
pub(super) fn key(told: &Told, mode: &Mode) -> Option<String> {
    match (told, mode) {
        (Told::Terminal(Event::Key(key), _), Mode::Normal | Mode::Listed(_))
            if key.kind != KeyEventKind::Release =>
        {
            Some(modes::named(key))
        }
        _ => None,
    }
}

impl<Out: Write> Window<Out> {
    /// Whether what he types goes to the cell shown.
    pub(super) fn types_to_the_cell(&self) -> bool {
        self.modes.mode == Mode::Cell
    }

    /// Gives the cell's screen the window's own cursor while the keys
    /// are the window's, and takes it away while they're the cell's:
    /// asked after anything that can move the keys or put another cell
    /// in the window, so the screen shown always has it or hasn't as
    /// the mode says.
    pub(super) fn stand(&self) {
        self.joined.stand(self.modes.mode != Mode::Cell);
        // The cell may have drawn since the window last looked, and
        // cleared the lines he was reading to draw them again.
        self.joined.keep(Instant::now());
    }

    /// Hands `bytes` to the cell shown, and where a key he pressed
    /// at `at` sent them has the node told he typed to that cell
    /// (node/keyed.rs). What the pointer's wheel spells, a paste
    /// and a key let go say nothing: only a key pressed is his hand
    /// at the cell. Why the node took no word goes to the journal.
    pub(super) fn hands(&self, event: &Event, at: Instant, bytes: Vec<u8>) {
        self.joined.write(bytes);
        let pressed = matches!(event, Event::Key(key) if key.kind != KeyEventKind::Release);
        let Some(machine) = self.runs_on().filter(|_| pressed) else {
            return;
        };
        let address = &self.cell.address;
        if let Some(why) = self.clipboard.keyed.went(address, &machine, at) {
            self.journal.untold(address, &why);
        }
    }

    /// Says to the journal whose the keys are where that isn't as it
    /// `was` before the window heard what `by` names.
    pub(super) fn says_who_he_types_to(&self, was: bool, by: &str) {
        let is = self.types_to_the_cell();
        if is != was {
            self.journal.types_to(&self.cell, is, by);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use alacritty_terminal::event::Event as Said;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    use super::{Told, by, key};
    use crate::modes::Mode;
    use crate::node::Heard;

    #[test]
    fn a_key_is_named_only_where_the_keys_were_the_window_s_own() {
        let pressed = |code, held| {
            let key = KeyEvent::new(code, held);
            Told::Terminal(Event::Key(key), Instant::now())
        };
        let letter = pressed(KeyCode::Char('x'), KeyModifiers::NONE);
        let listed = Mode::Listed("ga".to_owned());
        for mode in [Mode::Normal, listed] {
            let named = key(&letter, &mode);
            assert_eq!(named.as_deref(), Some("x"), "x in {mode:?}");
        }
        let held = pressed(KeyCode::Delete, KeyModifiers::CONTROL);
        let named = key(&held, &Mode::Normal);
        assert_eq!(named.as_deref(), Some("Ctrl+Delete"), "a key held with");
        // What he types into a cell, a line, the finder or a search
        // is his words, and no key of them is named.
        let typed = [
            Mode::Cell,
            Mode::Command("q".to_owned()),
            Mode::Find(String::new()),
            Mode::Search {
                typed: String::new(),
                back: false,
            },
        ];
        for mode in typed {
            assert_eq!(key(&letter, &mode), None, "x in {mode:?}");
        }
        // A key let go drew nothing, and nothing else is a key.
        let mut let_go = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
        let_go.kind = KeyEventKind::Release;
        let let_go = Told::Terminal(Event::Key(let_go), Instant::now());
        assert_eq!(key(&let_go, &Mode::Normal), None, "a key let go");
        let pasted = Told::Terminal(Event::Paste("x".to_owned()), Instant::now());
        assert_eq!(key(&pasted, &Mode::Normal), None, "a paste");
        assert_eq!(key(&Told::Stop, &Mode::Normal), None, "a signal");
    }

    #[test]
    fn each_kind_of_thing_the_window_hears_is_named_apart_and_no_key_by_its_letter() {
        let pressed = |letter| {
            let key = KeyEvent::new(KeyCode::Char(letter), KeyModifiers::NONE);
            Told::Terminal(Event::Key(key), Instant::now())
        };
        assert_eq!(by(&pressed('d')), "a key", "a key he pressed");
        assert_eq!(by(&pressed('o')), by(&pressed('d')), "two keys told apart");
        let pasted = Told::Terminal(Event::Paste("words".to_owned()), Instant::now());
        assert_eq!(by(&pasted), "a paste", "words he pasted");
        assert_eq!(
            by(&Told::Cell(1, Said::Bell)),
            "what a cell said",
            "a cell's bell"
        );
        assert_eq!(
            by(&Told::Node(Heard::Silent)),
            "what the node said",
            "the node"
        );
        assert_eq!(
            by(&Told::Woke(Instant::now())),
            "nothing he pressed",
            "a waking"
        );
        assert_eq!(by(&Told::Stop), "nothing he pressed", "a signal");
        let (answer, _answered) = std::sync::mpsc::channel();
        let asked = crate::door::Asked {
            address: "GATE01".to_owned(),
            by: None,
            at: Instant::now(),
            answer,
        };
        assert_eq!(
            by(&Told::Outside(crate::door::Outside::Show(asked))),
            "what was asked from outside",
            "a caller at the door"
        );
    }
}
