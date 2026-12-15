//! A cell shown because a caller at the portal's door asked for it
//! (door.rs): his launcher, on his own Return there. The window
//! does what `:e` of the cell's address does, over whatever he had
//! in it: a list is left for the cell, and the keys are the
//! window's once it shows, whoever had them, so nothing he types
//! next goes to a cell he didn't give them to. The line says the
//! cell was asked for from outside, and the journal which process
//! asked, since no key of his in this window did: so the session
//! of a look that cell points him at isn't told he saw it, as it
//! is where a key of his goes there.

use std::io::Write;
use std::time::Instant;

use terminal_kit::layout::cut;

use super::NAMED;
use crate::cells::{self, Cell};
use crate::door;
use crate::window::{By, Window};

/// What the line says, beside the cell being opened, of a cell no
/// key of his in this window asked for.
const ASKED: &str = "asked from outside";

/// What it says of that cell once it shows, until his next key.
const SHOWN: &str = "shown from outside";

impl<Out: Write> Window<Out> {
    /// Shows the cell a caller at the door asked for, where the
    /// node holds one at that address, and says what came of it to
    /// the caller and to the journal.
    pub(in crate::window) fn asked_from_outside(&mut self, asked: &door::Asked) {
        let named = |cell: &Cell| cell.address.eq_ignore_ascii_case(&asked.address);
        let cell = cells::sessions(&self.held).into_iter().find(named);
        // Heard only once its caller was told nothing came of it, as
        // by a window that was waiting for its node to be there.
        let late = asked.at.elapsed() > door::PATIENCE;
        let wont = |code, words| Err(door::Refusal { code, words });
        let came = match cell {
            _ if late => wont(
                door::Code::TooLate,
                "its window heard too late to answer".to_owned(),
            ),
            Some(cell) => Ok(self.shows_as_asked(cell)),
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
            Ok(_) => self.journal.outside(address, by, None),
        }
        // A caller that has given up is told nothing.
        let _ = asked.answer.send(came);
    }

    /// Opens `cell` in place of the one shown with the keys the
    /// window's, as a command that names it does; the cell shown
    /// already is left as it is, a list over it put away. It says
    /// which of the two came of it.
    fn shows_as_asked(&mut self, cell: Cell) -> door::Came {
        if cell.address == self.cell.address {
            if self.sought().is_some() {
                self.modes.stand(&[SHOWN]);
            }
            return door::Came::Shown;
        }
        let opening = format!("opening {}", cut(&cell.name, NAMED));
        self.ask_to_open(cell, By::Outside);
        if self.opening.is_some() {
            self.modes.stand(&[&opening, ASKED, "Esc leaves it"]);
        }
        door::Came::Opening
    }

    /// Says of the cell just shown that it was shown from outside,
    /// where that is how it came and the line says nothing else of
    /// it, as what its session asks of him. What he was typing as
    /// it came was meant for the cell before it, so it is nobody's
    /// to its end, as at a cell a window opened on unnamed.
    pub(in crate::window) fn says_it_came_from_outside(&mut self) {
        if self.by != By::Outside {
            return;
        }
        self.modes.opened_unnamed(Instant::now());
        if self.modes.note.is_none() {
            self.modes.note = Some(vec![SHOWN.to_owned()]);
        }
    }
}
