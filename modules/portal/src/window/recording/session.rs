//! Which session he reads: the one of the cell shown, or the one
//! whose record stands in its place. A line of his said from the
//! window goes to that one (finding/saying.rs), since a record's
//! words are what he answers and the cell under another session's
//! record is one he can't see. So the keys that begin typing over
//! such a record open that line, and give the cell under nothing.
//!
//! A cell that is its own record has nothing under it to take a
//! key: its session has no screen of pi's, and the program that
//! writes its record reads none. The keys that begin typing open
//! his line there too, over the cell itself or over a page of its
//! own session, and the line goes to that cell.

use std::io::Write;

use terminal_kit::layout::cut;

use super::super::Window;
use super::{NAMED, Whose};
use crate::cells;
use crate::modes::Mode;

/// What the row under the line says of a cell that is its own
/// record, while it says nothing else: why this is no screen of
/// pi's, and the key that says a line to its session.
pub(super) const OWN: [&str; 2] = ["no screen of pi's: its record", "i opens your line to it"];

impl<Out: Write> Window<Out> {
    /// Whose words the page shown in the cell's place holds, and
    /// none where the cell itself is shown.
    pub(in crate::window) fn page_is(&self) -> Option<Whose> {
        self.recorded.shown.as_ref().map(|shown| shown.whose)
    }

    /// The cell of the session he reads, by its address and name:
    /// the one shown, or the one the node holds for the session
    /// whose record is. Why none, in the line's two parts, where
    /// the page is the window's own or the node holds no cell for
    /// that session.
    pub(in crate::window) fn read_here(&self) -> Result<(String, String), [String; 2]> {
        let unsaid = "nothing said".to_owned();
        let shown = self.recorded.shown.as_ref();
        let (session, name) = match shown.map(|shown| (shown.whose, shown)) {
            None | Some((Whose::TheCell, _)) => {
                return Ok((self.cell.address.clone(), self.cell.name.clone()));
            }
            Some((Whose::TheWindow, _)) => {
                return Err([unsaid, "these are the ostiole's messages".to_owned()]);
            }
            Some((Whose::Another, shown)) => (&shown.session, &shown.name),
        };
        let held = cells::sessions(&self.held);
        let cell = held.into_iter().find(|cell| cell.session == *session);
        cell.map(|cell| (cell.address, cell.name)).ok_or_else(|| {
            let gone = format!("the node holds no cell for {}", cut(name, NAMED));
            [unsaid, gone]
        })
    }

    /// Opens his line to the session he reads where a key has just
    /// given the keys over the record of another session: the cell
    /// under it would have them, and it is not the one he reads.
    /// The record stays, at its newest as the key left it. Over his
    /// own cell's record and the window's page the keys are the
    /// cell's as ever, which is shown again (`record_kept`).
    ///
    /// At a cell that is its own record the keys are nothing's, so
    /// his line opens to it, with no page over it or its own; under
    /// the window's page the cell is shown first, as ever, and his
    /// line opens as it is.
    pub(in crate::window) fn opens_his_line(&mut self) {
        let shown = self.recorded.shown.as_ref();
        let over = shown.filter(|shown| shown.cell == self.join);
        let his = match over.map(|shown| shown.whose) {
            Some(Whose::Another) => true,
            Some(Whose::TheWindow) => false,
            Some(Whose::TheCell) | None => self.is_its_record(),
        };
        if his && self.modes.mode == Mode::Cell {
            self.modes.opens_his_line();
        }
    }
}
