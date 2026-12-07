//! The window's side of a selection on the cell's screen: copying what
//! it holds to his clipboard, and keeping what the screen holds lit
//! the same as what the modes say stands.

use std::io::{self, Write};

use crossterm::clipboard::CopyToClipboard;
use crossterm::queue;

use super::Window;

impl<Out: Write> Window<Out> {
    /// Copies what's selected to his clipboard through the window's
    /// terminal, and says how much was copied, as his editor says how
    /// many lines it yanked. A selection the cell drew over a moment
    /// before copies nothing and says nothing.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub(super) fn yanks(&mut self) -> io::Result<()> {
        let (Some(text), Some(picked)) = (self.joined.selected(), self.joined.picked()) else {
            return Ok(());
        };
        queue!(self.out, CopyToClipboard::to_clipboard_from(text))?;
        self.modes.note = Some(vec![format!("{} yanked", picked.said())]);
        Ok(())
    }

    /// Keeps the screen's selection and the modes' one thing, asked
    /// after anything the window hears: a selection the modes ended,
    /// by a key or by going to another cell, is put out on the screen
    /// once what a copy left lit has had its moment; and one the cell
    /// drew over, which the screen then holds no more, is ended in the
    /// modes with a word of why.
    pub(super) fn selection_kept(&mut self) {
        let held = self.joined.picked().is_some();
        if self.modes.selects().is_some() {
            if !held {
                self.modes.unselected();
            }
        } else if held && !self.modes.flashes() {
            self.joined.unselect();
        }
    }
}
