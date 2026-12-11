//! The focus of the window's terminal, as the cell shown hears of
//! it. A program in a cell may ask its terminal to say when it
//! gains and loses the focus, and the window is that terminal: a
//! session's harness asks so, and says by it whether Joel is
//! looking at the session.
//!
//! A terminal says its focus only as it changes, and the window's
//! own says nothing as the window opens. So a cell shown in a
//! window that had the focus all along was told nothing, and its
//! session never read as looked at until he went to another window
//! and came back. The cell shown is told instead as a terminal that
//! shows several programs tells each: where the focus is as the
//! cell first asks, and each change after, once.
//!
//! A cell he leaves for another is hung up on and told nothing more
//! by the window: that its terminal has gone is its node's to say.

use std::io::Write;

use alacritty_terminal::term::TermMode;

use super::Window;
use crate::keys;

/// Whether the window's terminal has the focus, and what the cell
/// shown has been told of it.
#[derive(Debug)]
pub(super) struct Focus {
    /// Whether the terminal has it, as far as it has said: it says
    /// nothing as the window opens, when it's taken to have it.
    pub(super) has: bool,
    /// Which join was told last and what, since it asked to hear.
    /// A cell shown in another's place runs before it's first
    /// looked at here, and may have asked by then: the join's
    /// number keeps what the one before was told from being its.
    said: Option<(u64, bool)>,
}

impl Focus {
    /// The focus of a window just opened.
    pub(super) fn taken() -> Self {
        let (has, said) = (true, None);
        Self { has, said }
    }

    /// What the cell of this join is owed now, where anything:
    /// where the focus is, as it's first seen asking and as the
    /// focus changes. One that doesn't ask is owed nothing, and is
    /// owed it anew when it next asks.
    fn owes(&mut self, join: u64, asks: bool) -> Option<bool> {
        if !asks {
            self.said = None;
            return None;
        }
        let says = (join, self.has);
        (self.said != Some(says)).then(|| {
            self.said = Some(says);
            self.has
        })
    }
}

impl<Out: Write> Window<Out> {
    /// Tells the cell shown where the focus is, where it asked to
    /// hear and wasn't told so already. One that stops asking is
    /// told again when it next asks, as a harness begun again is.
    pub(super) fn says_the_focus(&mut self) {
        let asks = self.joined.mode().contains(TermMode::FOCUS_IN_OUT);
        if let Some(has) = self.focus.owes(self.join, asks) {
            self.joined.write(keys::focus(has));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Focus;

    #[test]
    fn a_cell_shown_in_another_s_place_is_told_though_it_asked_before_it_was_looked_at() {
        let mut focus = Focus::taken();
        assert_eq!(focus.owes(1, true), Some(true), "the first not told");
        assert_eq!(focus.owes(1, true), None, "the first told twice");
        // The next cell is running by the time the window looks at
        // it, and has asked: no look saw it not asking.
        assert_eq!(focus.owes(2, true), Some(true), "the next not told");
        focus.has = false;
        assert_eq!(focus.owes(2, true), Some(false), "the loss not told");
        assert_eq!(focus.owes(2, false), None, "told though not asking");
        assert_eq!(
            focus.owes(2, true),
            Some(false),
            "not told as it asks again"
        );
    }
}
