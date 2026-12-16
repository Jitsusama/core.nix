//! A cell shown because a caller at the portal's door asked for it
//! (door.rs): his launcher, on his own Return there. The window
//! does what `:e` of the cell's address does, over whatever he had
//! in it: a list is left for the cell, and the keys are the
//! window's once it shows, whoever had them, so nothing he types
//! next goes to a cell he didn't give them to. The line says the
//! cell was asked for from outside, and the journal which process
//! asked and whether the cell was shown by then or still opening,
//! since no key of his in this window did: so the session
//! of a look that cell points him at isn't told he saw it, as it
//! is where a key of his goes there.
//!
//! What its caller is told is what the window did. A cell it
//! can't ask its node for is refused, not said to be opening. One
//! it is opening already is said to be and nothing more: its node
//! is asked nothing anew and the open stays whose it was, so a
//! cell his own key began to open comes as his. One
//! asked for that it shows already is the cell asked for last, so
//! an open another ask from outside began is called off and the
//! answer that comes to that one opens nothing; an open his own
//! key began is no program's to call off and goes on, and so does
//! any open, whoever began it, while a session that ended is all
//! that keeps the window, which turns on to its next buffer where
//! the cell asked for then can't be joined (buffers.rs). And its
//! record says how it stands by then before the caller is
//! answered, so a caller that reads the record next reads what it
//! was just told.

use std::io::Write;
use std::time::Instant;

use terminal_kit::layout::cut;

use super::NAMED;
use super::buffers::ESC;
use crate::cells::{self, Cell};
use crate::door;
use crate::window::{By, Window};

mod said;

/// What the line says, beside the cell being opened, of a cell no
/// key of his in this window asked for.
const ASKED: &str = "asked from outside";

/// What it says of that cell once it shows, until his next key.
const SHOWN: &str = "shown from outside";

impl<Out: Write> Window<Out> {
    /// Does what a caller asked of the window from outside.
    pub(in crate::window) fn asked_from_outside(&mut self, asked: &door::Outside) {
        match asked {
            door::Outside::Show(asked) => self.asked_to_show(asked),
            door::Outside::Say(line) => self.says_from_outside(line),
        }
    }

    /// Shows the cell a caller at the door asked for, where the
    /// node holds one at that address, and says what came of it to
    /// the caller and to the journal.
    fn asked_to_show(&mut self, asked: &door::Asked) {
        let named = |cell: &Cell| cell.address.eq_ignore_ascii_case(&asked.address);
        let cell = cells::sessions(&self.held).into_iter().find(named);
        // Heard only once its caller was told nothing came of it, as
        // by a window that was waiting for its node to be there.
        let late = asked.at.elapsed() > door::PATIENCE;
        let wont = |code, words| Err(door::Refusal { code, words });
        let came = match cell {
            _ if late => wont(door::Code::TooLate, door::TOO_LATE.to_owned()),
            Some(cell) => self.shows_as_asked(cell),
            None if self.answering => wont(
                door::Code::NoCell,
                format!("it holds no cell at {}", asked.address),
            ),
            None => wont(
                door::Code::NodeSilent,
                format!(
                    "its node isn't answering, and it holds no cell at {}",
                    asked.address
                ),
            ),
        };
        let (address, by) = (asked.address.as_str(), asked.by);
        match &came {
            Err(late) if late.code == door::Code::TooLate => {
                self.journal.unanswered(address, by, &late.words);
            }
            Err(refused) => self.journal.outside(address, by, Some(&refused.words)),
            Ok(door::Came::Shown) => self.journal.outside(address, by, None),
            Ok(door::Came::Opening) => self.journal.opening(address, by),
        }
        self.serves();
        // A caller that has given up is told nothing.
        let _ = asked.answer.send(came);
    }

    /// Opens `cell` in place of the one shown with the keys the
    /// window's, as a command that names it does; the cell shown
    /// already is left as it is, a list over it put away and a cell
    /// that an ask from outside began to open in its place called
    /// off, and one that is opening already goes on as it was. It
    /// says which of the two came of it, or that its node can be
    /// asked for nothing.
    fn shows_as_asked(&mut self, cell: Cell) -> Result<door::Came, door::Refusal> {
        if cell.address == self.cell.address {
            // One whose session ended under him, which he left the
            // window on, is asked for again where it is: told that
            // it was shown, a caller took it for one to type to.
            if self.asks_for_it_again(&cell) {
                let said = self.modes.note.get_or_insert_default();
                said.push(ASKED.to_owned());
                return Ok(door::Came::Opening);
            }
            // One his key began is his, and while the session shown
            // has ended the open is all that keeps the window,
            // whoever began it or took it over: both go on.
            let keeps = self.gone.is_some();
            let left = self.by == By::Outside && !keeps && self.opening.take().is_some();
            if left {
                // No key of his left it unopened, so what he typed
                // as the two asks came is nobody's to its end, as
                // at a cell shown from outside.
                self.modes.opened_unnamed(Instant::now());
            }
            if left || self.sought().is_some() {
                self.modes.stand(&[SHOWN]);
            }
            return Ok(door::Came::Shown);
        }
        if self.opening.as_deref() == Some(cell.address.as_str()) {
            // Whoever began it, his key, an ask or the window's own
            // turn: asked of its node again it would be the ask's.
            return Ok(door::Came::Opening);
        }
        let address = cell.address.clone();
        let opening = format!("opening {}", cut(&cell.name, NAMED));
        self.ask_to_open(cell, By::Outside);
        if self.opening.is_none() {
            // No node that is slow to answer: the window has no
            // way left to ask it, and the line has said so.
            let code = door::Code::NodeSilent;
            let cant = "it can no longer ask its node, so it opens no cell at";
            let words = format!("{cant} {address}; ask another window or open one");
            return Err(door::Refusal { code, words });
        }
        self.modes.stand(&[&opening, ASKED, ESC]);
        Ok(door::Came::Opening)
    }

    /// Says of the cell just shown that it was shown from outside,
    /// where that is how it came and the line says nothing else of
    /// it, as what its session asks of him. Where it came as the
    /// window `turned` from a session that ended, the line says
    /// which ended and this after it: the cell is none the window
    /// was turning to. What he was typing as it came was meant for
    /// the cell before it, so it is nobody's to its end, as at a
    /// cell a window opened on unnamed.
    pub(in crate::window) fn says_it_came_from_outside(&mut self, turned: bool) {
        if self.by != By::Outside {
            return;
        }
        self.modes.opened_unnamed(Instant::now());
        match &mut self.modes.note {
            Some(ended) if turned => ended.push(SHOWN.to_owned()),
            Some(_) => {}
            None => self.modes.note = Some(vec![SHOWN.to_owned()]),
        }
    }
}
