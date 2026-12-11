//! Whose the keys are, said to the journal each time that changes,
//! with the kind of thing the window had just heard. He typed words
//! at the window, each key said on the line not to be here (his
//! journal of 2026-12-11 holds eleven such lines over two windows),
//! and no line before them said what had taken the keys from the
//! cell: a key of his, the pointer's wheel, or a cell the window
//! came to show by no hand of his. The line named the mode all
//! along; the journal now keeps when it changed and by what.

use std::io::Write;

use crossterm::event::Event;

use super::{Told, Window};
use crate::modes::Mode;

/// The kind of thing `told` is, as the journal says what the keys
/// changed hands by. A key is never named: one that went to a cell
/// is his words there, and one the window took is said by the note
/// its line showed.
pub(super) fn by(told: &Told) -> &'static str {
    match told {
        Told::Terminal(Event::Key(_), _) => "a key",
        Told::Terminal(Event::Mouse(_), _) => "the pointer",
        Told::Terminal(Event::Paste(_), _) => "a paste",
        Told::Cell(..) => "what a cell said",
        Told::Node(_) | Told::Reach(_) => "what the node said",
        _ => "nothing he pressed",
    }
}

impl<Out: Write> Window<Out> {
    /// Whether what he types goes to the cell shown.
    pub(super) fn types_to_the_cell(&self) -> bool {
        self.modes.mode == Mode::Cell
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
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

    use super::{Told, by};
    use crate::node::Heard;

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
    }
}
