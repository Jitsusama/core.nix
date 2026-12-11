//! The cells that could finish the name typed after a command, which
//! the command line lists over itself as the name is typed and goes
//! through at Tab, as his editor's line does with what fits an
//! argument (Joel, 2026-12-11: "i also want Ex mode completions and
//! junk to mimic neovim more").

use std::io::Write;

use terminal_kit::layout::cut;

use super::super::{NAMED, OFFERED};
use crate::cells::{self, Cell};
use crate::finder;
use crate::window::Window;

impl<Out: Write> Window<Out> {
    /// What could finish the name after its command, each by its
    /// address and its name: the buffers for `:b` and `:bd` and for
    /// `:e` every cell as the list of them has it (`finder::place`).
    /// Those whose address starts with what was said come first,
    /// then those whose name starts with it, then those whose name
    /// holds it, as his editor's Tab takes a name's start before its
    /// inside, each lot in its list's order as it stands when asked.
    /// So the first is the cell Return alone would open wherever
    /// that's one cell, and no name that holds an address comes
    /// before the cell at it.
    fn fits(&self, said: &str, every: bool) -> Vec<(String, String)> {
        let among = if every {
            finder::matching(&cells::sessions(&self.held), "", &self.order)
        } else {
            self.nameable()
        };
        let sought = said.to_lowercase();
        let rank = |cell: &Cell| {
            let name = cell.name.to_lowercase();
            if cell.address.to_lowercase().starts_with(&sought) {
                Some(0)
            } else if name.starts_with(&sought) {
                Some(1)
            } else if name.contains(&sought) {
                Some(2)
            } else {
                None
            }
        };
        let mut fitting: Vec<(u8, &Cell)> = among
            .iter()
            .filter_map(|cell| Some((rank(cell)?, cell)))
            .collect();
        // Each lot keeps the list's order: this sort moves no two of
        // one rank past each other.
        fitting.sort_by_key(|(rank, _)| *rank);
        fitting
            .iter()
            .map(|(_, cell)| (cell.address.clone(), cut(&cell.name, OFFERED)))
            .collect()
    }

    /// Offers the command line what could finish the name after its
    /// command, which writes the first of them, or the last: the
    /// line holds them from when Tab is first pressed, so going
    /// through them moves none. Where none fits, the line says so.
    pub(super) fn completes(&mut self, said: &str, back: bool, every: bool) {
        let offered = self.fits(said, every);
        if offered.is_empty() {
            let what = if every { "cell" } else { "buffer" };
            // What a silent node last said is no word on what cells
            // there are now.
            self.modes.note = Some(if self.answering {
                vec![format!("no {what} matches {}", cut(said, NAMED))]
            } else {
                let silent = ["no word of the cells", "the node isn't answering"];
                silent.map(str::to_owned).to_vec()
            });
        }
        self.modes.offered(offered, back);
    }

    /// Lists over the command line what could finish the name being
    /// typed after its command, none of it written. Where none fits
    /// nothing is listed and nothing said: he's still typing, and
    /// Tab is what says none matches.
    pub(super) fn lists(&mut self, said: &str, every: bool) {
        let fits = self.fits(said, every);
        self.modes.fitted(fits);
    }
}
