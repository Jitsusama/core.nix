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
    /// What the cell shown was told last, since it asked to hear.
    /// A cell just shown has asked nothing yet, so this is of it.
    said: Option<bool>,
}

impl Focus {
    /// The focus of a window just opened.
    pub(super) fn taken() -> Self {
        let (has, said) = (true, None);
        Self { has, said }
    }
}

impl<Out: Write> Window<Out> {
    /// Tells the cell shown where the focus is, where it asked to
    /// hear and wasn't told so already. One that stops asking is
    /// told again when it next asks, as a harness begun again is.
    pub(super) fn says_the_focus(&mut self) {
        if !self.joined.mode().contains(TermMode::FOCUS_IN_OUT) {
            self.focus.said = None;
            return;
        }
        if self.focus.said != Some(self.focus.has) {
            self.joined.write(keys::focus(self.focus.has));
            self.focus.said = Some(self.focus.has);
        }
    }
}
