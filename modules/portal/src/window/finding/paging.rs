//! A look's side paged: where its session says more of it than the
//! side has rows for, the keys that page the preview of his editor's
//! finder page it (finder/side.rs), so nothing a look says is out of
//! reach of the list he reads it in.
//!
//! How far it is paged is kept with the row it is paged on and the
//! size the window then had. It is at its top again wherever the
//! choice moves or he types, on any other row the list comes to
//! choose as the node lists it again, a level in or out, which keeps
//! nothing of the list left, and in a window of another size, where
//! the same row of what it says would begin another page.

use std::io::Write;

use super::super::{UNDER, Window};
use crate::finder::{self, Keyed};

/// How far a row's side is paged.
#[derive(Debug)]
pub(in crate::window) struct Paged {
    /// The key of the row it is paged on.
    key: String,
    /// The window's columns and rows as it was paged.
    size: (u16, u16),
    /// The row of what it says that its first row shows.
    from: usize,
}

impl<Out: Write> Window<Out> {
    /// The row of what the chosen row's side says that its first row
    /// shows: none but on the row he paged, in the window he paged
    /// it in.
    pub(super) fn side(&self) -> usize {
        let chosen = self.finding.choice.keyed(&self.finding.found);
        let paged = self.finding.side.as_ref().filter(|paged| {
            Some(&paged.key) == chosen.as_ref() && paged.size == (self.columns, self.rows)
        });
        paged.map_or(0, |paged| paged.from)
    }

    /// Pages the chosen row's side on so many pages, or back. On a
    /// row that is no look, and on a side that holds all it says,
    /// it does nothing and says nothing.
    pub(in crate::window) fn pages_side(&mut self, pages: i32) {
        let found = &self.finding.found;
        let Some(chosen) = found.get(self.finding.choice.at()) else {
            return;
        };
        let window = (self.columns, self.rows.saturating_sub(UNDER));
        let turn = (self.side(), pages);
        let to = finder::paged(window, self.finding.lists, (found.len(), chosen), turn);
        self.finding.side = to.filter(|from| *from > 0).map(|from| Paged {
            key: chosen.key().to_owned(),
            size: (self.columns, self.rows),
            from,
        });
    }
}
