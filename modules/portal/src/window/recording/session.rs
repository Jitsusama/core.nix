//! Which session he reads: the one of the cell shown, or the one
//! whose record stands in its place. A line of his said from the
//! window goes to that one (finding/saying.rs), since a record's
//! words are what he answers and the cell under another session's
//! record is one he can't see.

use std::io::Write;

use terminal_kit::layout::cut;

use super::super::Window;
use super::{NAMED, Whose};
use crate::cells;

impl<Out: Write> Window<Out> {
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
}
