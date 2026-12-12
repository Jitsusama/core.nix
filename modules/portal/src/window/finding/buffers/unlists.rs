//! Taking a buffer off the window's list, as `:bd` does in his
//! editor and as `dd` and `d` do over the list of buffers: which
//! buffer was meant, and where the window turns once the one shown
//! is a buffer no more. The cell runs on either way.

use std::io::Write;

use terminal_kit::layout::cut;

use super::super::NAMED;
use super::{figure, meant};
use crate::cells::{self, Cell};
use crate::window::{By, Window};

impl<Out: Write> Window<Out> {
    /// Takes a buffer off the list and leaves its cell running, as
    /// `:bd` leaves a file on the disk: the one of the number or the
    /// name said, or where nothing is said the one on the chosen row
    /// of the list of buffers, as a command named over a list is the
    /// list's, or else the one shown.
    pub(super) fn deletes(&mut self, said: &str) {
        if let Some(address) = self.deleted(said) {
            self.unlists(&address);
        }
    }

    /// Takes the buffers on rows of their list off it, as `dd`
    /// deletes a line of a buffer and `d` the lines selected: the
    /// chosen row and those after it that make `count`, or the rows
    /// `V` selected. Nothing is asked first, since nothing is lost:
    /// each cell runs on, and `:e` or the list of every cell opens it
    /// again.
    pub(in crate::window::finding) fn unlists_rows(&mut self, count: u32) {
        let taken = self.rows_taken(count);
        let cells = taken.map_or_else(Vec::new, |rows| self.cells_on(rows));
        if let [cell] = cells.as_slice() {
            self.unlists(&cell.address);
            return;
        }
        let shown = self.cell.address.clone();
        let others = cells.iter().filter(|cell| cell.address != shown);
        let others: Vec<&Cell> = others.collect();
        // Said before any is taken off: whether a cell of theirs
        // runs on, which none the node holds no cell for does.
        let runs = cells
            .iter()
            .any(|cell| cells::at(&self.held, &cell.address).is_some());
        let unlisted = |cell: &&&Cell| self.buffers.deleted(&cell.address).is_some();
        let mut deleted = others.iter().filter(unlisted).count();
        if others.len() < cells.len() {
            // The one shown goes last, so the window turns to a
            // buffer that is still one.
            self.unlists(&shown);
            deleted += 1;
        }
        self.found_again();
        if deleted == 0 {
            self.notes(&["no buffer on this row"]);
        } else if runs {
            let deleted = format!("{deleted} buffers deleted");
            self.notes(&[&deleted, "their cells run on"]);
        } else {
            self.notes(&[&format!("{deleted} buffers deleted")]);
        }
    }

    /// Takes the buffer at an address off the list. Where it was the
    /// one shown the window goes to the buffer shown before it, or
    /// else the first of the others, as his editor shows another
    /// buffer in its place; with no other, the cell stays shown and
    /// is a buffer no more. What it says, it says with the keys left
    /// whose they are, so over the list of buffers the list stays
    /// up, a buffer the fewer.
    fn unlists(&mut self, address: &str) {
        let Some(number) = self.buffers.deleted(address) else {
            let unlisted = format!("no buffer: {}", cut(&self.cell.name, NAMED));
            self.notes(&[&unlisted, ":ls lists them"]);
            return;
        };
        self.found_again();
        let deleted = format!("buffer {number} deleted");
        if address != self.cell.address {
            // Nothing runs on that the node holds no cell for.
            if cells::at(&self.held, address).is_some() {
                self.notes(&[&deleted, "its cell runs on"]);
            } else {
                self.notes(&[&deleted]);
            }
            return;
        }
        match self.other_buffer() {
            Some(cell) => self.ask_to_open(cell, By::Back),
            None => self.notes(&[&deleted, "no other buffer to show"]),
        }
    }

    /// The address of the buffer `:bd` was said of, or none once the
    /// line has said why it names none.
    fn deleted(&mut self, said: &str) -> Option<String> {
        if said.is_empty() {
            let chosen = self.chosen_buffer();
            return Some(chosen.unwrap_or_else(|| self.cell.address.clone()));
        }
        if let Some(number) = figure(said) {
            let address = self.buffers.numbered(number).map(str::to_owned);
            if address.is_none() {
                self.notes(&["E516: No buffers were deleted"]);
            }
            return address;
        }
        // A buffer whose cell the node let go is still his to take
        // off, by the address it is listed under.
        let gone = self.buffers.addresses();
        let gone = gone.filter(|address| address.eq_ignore_ascii_case(said));
        if let Some(address) = gone.map(str::to_owned).next() {
            return Some(address);
        }
        let buffered = self.nameable();
        let said_short = cut(said, NAMED);
        match meant(&buffered, said).as_slice() {
            [cell] => return Some(cell.address.clone()),
            [] => self.notes(&[&format!("E94: No matching buffer for {said_short}")]),
            _ => {
                let many = format!("E93: More than one match for {said_short}");
                self.notes(&[&many]);
            }
        }
        None
    }
}
