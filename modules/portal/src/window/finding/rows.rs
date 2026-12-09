//! Rows of the finder's list selected and copied, as his editor
//! selects whole lines of a buffer and yanks them: `V` begins at the
//! chosen row and the keys that move the choice take the selection's
//! end with it, `y` copies what's selected and `yy` the chosen row,
//! or as many rows as the count before it. What's copied goes to his
//! clipboard through the window's terminal, each row as it reads with
//! its end, and stays lit a moment as his editor lights what it
//! yanked. `g v` selects again the rows last selected, from the row
//! that selection began on to the one it ended on, as his editor's
//! selects its last area again. Nothing of the list or of what it
//! lists is changed.

use std::io::{self, Write};

use crossterm::clipboard::CopyToClipboard;
use crossterm::queue;

use crate::finder::{self, LitRows};
use crate::modes::Step;
use crate::select::Picked;
use crate::window::Window;

impl<Out: Write> Window<Out> {
    /// Begins a selection of rows at the finder's choice.
    pub(in crate::window) fn picks(&mut self) {
        self.finding.picked = Some(self.finding.choice.clone());
    }

    /// Selects again the rows last selected in this finder: from the
    /// row that selection began on, the choice going to the row it
    /// ended on, each found by its row and not by where it stood, as
    /// the choice is. A row the list holds no more is found as a
    /// choice whose row has gone is: the end here, the beginning as
    /// the rows are next kept. With none selected yet the line says
    /// so and no row is selected.
    pub(in crate::window) fn picks_again(&mut self) {
        let Some((from, mut to)) = self.finding.repicks.clone() else {
            self.modes.selects_no_rows();
            self.modes.note = Some(vec!["no rows selected here yet".to_owned()]);
            return;
        };
        to.settle(&self.finding.found);
        let at = self.finding.choice.at();
        self.finding.picked = Some(from);
        let on = i64::try_from(to.at()).unwrap_or(i64::MAX);
        let by = on - i64::try_from(at).unwrap_or(i64::MAX);
        if by != 0 {
            self.choose(Step::By(i32::try_from(by).unwrap_or(0)));
        }
    }

    /// The first and the last of the rows a key over the list takes:
    /// those selected, which are selected no more, or the chosen row
    /// and those after it that make `count`, as many as the list
    /// still holds. None where the list has no row there.
    pub(in crate::window) fn rows_taken(&mut self, count: u32) -> Option<(usize, usize)> {
        let at = self.finding.choice.at();
        let more = usize::try_from(count.saturating_sub(1)).unwrap_or(usize::MAX);
        let (first, last) = match self.finding.picked.take() {
            Some(from) => (from.at().min(at), from.at().max(at)),
            None => (at, at.saturating_add(more)),
        };
        let held = self.finding.found.len();
        (first < held).then(|| (first, last.min(held - 1)))
    }

    /// Copies rows of the finder's list to his clipboard: those
    /// selected, the choice then going to the first of them, where
    /// his editor leaves the cursor once it has copied a selection,
    /// or the chosen row and those after it that make `count`, as
    /// many as the list still holds. It says how many only past two,
    /// as his editor does, and a list with no row says so and leaves
    /// his clipboard be.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub(in crate::window) fn copies(&mut self, count: u32) -> io::Result<()> {
        let at = self.finding.choice.at();
        let Some((first, last)) = self.rows_taken(count) else {
            self.modes.note = Some(vec!["no row to yank".to_owned()]);
            return Ok(());
        };
        let rows = self.finding.found.get(first..=last).unwrap_or_default();
        let mut text = String::new();
        for row in rows {
            text.push_str(&finder::reads(row));
            text.push('\n');
        }
        let copied = rows.len();
        queue!(self.aside, CopyToClipboard::to_clipboard_from(text))?;
        self.finding.copied = Some((first, last));
        if copied > 2 {
            self.modes.note = Some(vec![format!("{copied} lines yanked")]);
        }
        let back = i32::try_from(at - first).unwrap_or(i32::MAX);
        if back > 0 {
            self.choose(Step::By(-back));
        }
        Ok(())
    }

    /// The rows lit besides the chosen one: those being selected,
    /// from the row it began on to the choice, or those just copied.
    pub(in crate::window) fn rows_lit(&self) -> Option<LitRows> {
        let at = self.finding.choice.at();
        let picked = self.finding.picked.as_ref().map(|from| LitRows {
            first: from.at().min(at),
            last: from.at().max(at),
            copied: false,
        });
        let copied = self.finding.copied.map(|(first, last)| LitRows {
            first,
            last,
            copied: true,
        });
        picked.or(copied)
    }

    /// How many rows are selected, while any are: the line says it
    /// in lines, as his editor's says how much a selection holds.
    pub(in crate::window) fn rows_picked(&self) -> Option<Picked> {
        let picked = self.finding.picked.as_ref();
        let from = picked.filter(|_| self.modes.selects_rows())?.at();
        Some(Picked::Lines(from.abs_diff(self.finding.choice.at()) + 1))
    }

    /// Keeps the rows lit the same as what the modes say stands,
    /// asked after anything the window hears: a selection the modes
    /// ended is forgotten, one that stands follows the row it began
    /// on wherever the node's changes moved it and is kept, with the
    /// row it has come to, as the last for `g v` to select again,
    /// and what a copy left lit is put out once it has had its
    /// moment.
    pub(in crate::window) fn rows_kept(&mut self) {
        if !self.modes.selects_rows() {
            self.finding.picked = None;
        }
        if let Some(from) = &mut self.finding.picked {
            from.settle(&self.finding.found);
            self.finding.repicks = Some((from.clone(), self.finding.choice.clone()));
        }
        if !self.modes.flashes() {
            self.finding.copied = None;
        }
    }
}
