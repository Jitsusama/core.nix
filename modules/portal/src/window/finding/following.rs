//! A buffer follows its session to the address the node holds it
//! under now (`crate::buffers`), and the window with it: a cell
//! named anew is the same cell to him, so the one shown stays shown
//! and the one before it stays the one Ctrl+^ goes back to, and what
//! the portal keeps of him by a cell's address goes with it.

use std::io::Write;

use crate::cells::{self, Cell};
use crate::window::Window;

impl<Out: Write> Window<Out> {
    /// Moves each buffer whose address the node holds no more to
    /// the address it holds that buffer's session under, at each
    /// thing the node says. The cell shown is joined to its
    /// session already, so it's joined to nothing again: the window
    /// is on it under the address it has now.
    pub(in crate::window) fn follows_sessions(&mut self) {
        let cells = cells::sessions(&self.held);
        let under = |address: &str, session: &str| {
            let held = cells.iter().any(|cell| cell.address == address);
            let same = |cell: &&Cell| cell.session == session;
            let now = cells.iter().find(same).filter(|_| !held);
            now.map(|cell| cell.address.clone())
        };
        let moved = self.buffers.follows(under);
        for (from, to) in &moved {
            // What he has seen of it, and the file of the cell he was
            // in last, name it by its address: each goes with it, or
            // a turn it takes would be news of no cell he was in and
            // the next bare portal would open on one that isn't there.
            self.seen.follows(from, to);
            if self.where_he_was.read().as_deref() == Some(from) {
                self.where_he_was.keep(to);
            }
            if self.cell.address == *from {
                self.cell.address.clone_from(to);
            }
            if self
                .before
                .as_ref()
                .is_some_and(|cell| cell.address == *from)
            {
                // Where he is on the address it took, there is no
                // other cell to go back to.
                let shown = |cell: &Cell| cell.address == self.cell.address;
                self.before = cells::at(&self.held, to).filter(|cell| !shown(cell));
            }
        }
        if !moved.is_empty() {
            self.keeps_the_cell_before();
        }
    }
}
