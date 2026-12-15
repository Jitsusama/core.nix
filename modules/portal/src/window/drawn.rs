//! What follows from the screen of the cell shown first holding
//! something to read. A join says many things before its session
//! draws, and none of them is a session he can read or type to;
//! what waits on one waits for its screen.

use std::io::Write;
use std::time::Instant;

use super::{Said, Window};

impl<Out: Write> Window<Out> {
    /// Notes the first thing drawn by a cell he didn't name, once its
    /// screen holds something to read: he can read it from now, so
    /// what he types is his once half a second has passed with
    /// nothing typed, as it is after any cell opens. Where he has
    /// pressed Escape at the empty screen meanwhile the keys are his
    /// already, and nothing is held.
    ///
    /// What a wait kept of his typing goes to the join made again
    /// as that first shows something (`rejoined/kept.rs`), and
    /// not at the window's next look at its wait, a second on.
    pub(super) fn first_drawn(&mut self, said: &Said) {
        if !matches!(said, Said::Wakeup) {
            return;
        }
        if self.unread && self.joined.shows() {
            self.unread = false;
            self.modes.opened_unnamed(Instant::now());
            // Until now the line said that nothing typed was kept.
            self.says_its_ask();
        }
        if !self.keeps_typed() {
            self.sends_kept();
        }
    }
}
