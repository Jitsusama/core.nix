//! The window's side of a selection on the cell's screen: copying what
//! it holds to his clipboard, and keeping what the screen holds lit
//! the same as what the modes say stands.

use std::io::{self, Write};

use crossterm::clipboard::CopyToClipboard;
use crossterm::queue;

use super::Window;
use crate::modes::{Does, Mode, Move, Object, Span, Taken};
use crate::select::Picked;

impl<Out: Write> Window<Out> {
    /// Begins a selection of a kind at the cursor, or makes the one
    /// standing that kind. `stood` is whether one stood as the key
    /// came: what a copy left lit a moment is still on the screen, and
    /// a new selection begins at the cursor and not where that began.
    pub(super) fn selects(&mut self, span: Span, stood: bool) {
        if !stood {
            self.joined.unselect();
        }
        self.joined.select(span);
    }

    /// Does what a key asked of the selection that stands, by no
    /// motion of the cursor's own, or of the one that last ended.
    pub(super) fn reselects(&mut self, does: &Does) {
        match *does {
            Does::OtherEnd => self.joined.other_end(),
            Does::Object(object, times) => self.takes(object, times),
            _ => self.selects_again(),
        }
    }

    /// Takes one of Vim's objects into the selection, `times` over,
    /// which is by letters from then on, as his editor's is, or by
    /// lines where it took a paragraph. One the
    /// screen holds nothing of, as brackets with none round the
    /// cursor or after it, leaves the selection as it stood and the
    /// kind it was, as his editor leaves its own.
    fn takes(&mut self, object: Object, times: u32) {
        if let Some(span) = self.joined.object(object, times) {
            self.modes.took_an_object(span);
        }
    }

    /// Selects again what was last selected on the cell's screen, as
    /// `g v` does in his editor, or says on the line why nothing is:
    /// none was selected here yet, or the cell has drawn over it.
    fn selects_again(&mut self) {
        match self.joined.again() {
            Ok(span) => self.modes.selected_again(span),
            Err(why) => self.modes.note = Some(vec![why.to_owned()]),
        }
    }

    /// Scrolls the cell's screen as a key asked. The view's going to
    /// the cell's newest as the keys go back to the cell is no jump
    /// of his, so it leaves no place to go back to.
    pub(super) fn scrolls(&mut self, by: Move) {
        if self.modes.mode == Mode::Cell {
            self.joined.newest();
        } else {
            self.joined.scroll(by);
        }
    }

    /// Takes the cursor through the places it jumped from or to one
    /// he named, as his editor's Ctrl+O, Ctrl+I, `''` and a mark's
    /// keys do, a selection's end with it, or says on the line why
    /// it went nowhere, where his editor only rings; or names the
    /// place the cursor is at, as his editor's `m` does.
    pub(super) fn jumps(&mut self, by: &Does) {
        match *by {
            Does::Jump(jump) => {
                if let Err(why) = self.joined.jump(jump) {
                    self.modes.note = Some(vec![why.to_owned()]);
                }
            }
            Does::Mark(letter) => self.joined.mark(letter),
            _ => {}
        }
    }

    /// Copies what's selected to his clipboard through the window's
    /// terminal, and leaves the cursor at its start. It says how many
    /// lines were copied only past two, as his editor does. A
    /// selection that holds no letter and no line's end, or one the
    /// screen lost a moment before, copies nothing and says so: his
    /// clipboard is left be.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub(super) fn yanks(&mut self) -> io::Result<()> {
        let yanked = self.joined.yanked();
        self.copies_yanked(yanked, "nothing selected to yank")
    }

    /// Copies what `y` takes from Normal's cursor, `times` over, as
    /// his editor's operator copies lines, an object or what a motion
    /// crosses with nothing selected first: it's lit as one copied is,
    /// and the cursor goes to its start. Where the screen holds
    /// nothing of it, it copies nothing and says so.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub(super) fn yanks_from_normal(&mut self, taken: Taken, times: u32) -> io::Result<()> {
        let yanked = self.joined.operated(taken, times);
        self.copies_yanked(yanked, "nothing there to yank")
    }

    /// Copies what stands between the cursor and the place the last
    /// jump was made from, or one he named, as his editor's `y` and
    /// a key to a mark copy it: lit and said as any other `y` from
    /// Normal is. Where there's no such place it copies nothing and
    /// says why, where his editor only rings. Or copies the lines
    /// from the cursor's to a row of the view, as his editor's `y`
    /// before H, M or L copies them, lit and said the same.
    ///
    /// # Errors
    ///
    /// The window's terminal couldn't be written to.
    pub(super) fn yanks_to(&mut self, to: &Does) -> io::Result<()> {
        let yanked = match *to {
            Does::YanksTo(jump) => self.joined.operated_to(jump),
            Does::YanksOnto(at, times) => Ok(self.joined.operated_onto(at, times)),
            _ => return Ok(()),
        };
        match yanked {
            Ok(yanked) => self.copies_yanked(yanked, "nothing there to yank"),
            Err(why) => {
                self.modes.note = Some(vec![why.to_owned()]);
                Ok(())
            }
        }
    }

    /// Hands his clipboard what was yanked, or says `nothing` where
    /// that holds no letter and no line's end.
    fn copies_yanked(&mut self, yanked: Option<(String, Picked)>, nothing: &str) -> io::Result<()> {
        let Some((text, picked)) = yanked.filter(|(text, _)| !text.is_empty()) else {
            self.modes.note = Some(vec![nothing.to_owned()]);
            return Ok(());
        };
        queue!(self.aside, CopyToClipboard::to_clipboard_from(text))?;
        if let Picked::Lines(lines @ 3..) = picked {
            self.modes.note = Some(vec![format!("{lines} lines yanked")]);
        }
        Ok(())
    }

    /// Keeps the screen's selection and the modes' one thing, asked
    /// after anything the window hears: a selection the modes ended,
    /// by a key or by going to another cell, is put out on the screen
    /// once what a copy left lit has had its moment; and one the
    /// screen holds no more, since the cell drew over it or the window
    /// changed its size, is ended in the modes with a word of why.
    pub(super) fn selection_kept(&mut self) {
        let held = self.joined.selects();
        if self.modes.selects().is_some() {
            if !held {
                self.modes.unselected();
            }
        } else if held && !self.modes.flashes() {
            self.joined.unselect();
        }
    }
}
