//! The window's side of a session's record: `:Record` shows, in the
//! place of the cell shown, all that was said in its session from
//! the talk's first word (`crate::record`), and going back shows the
//! cell again as it was left.
//!
//! The record is joined as a cell is: the program that writes it
//! (`src/bin/portal-record.rs`) runs on a pseudo-terminal of the
//! window's own, and its screen takes the cell's screen's place. So
//! every key that moves over a cell's screen, searches it, selects
//! and copies from it moves over the record, with no key of its own
//! and nothing here that moves a cursor. The cell stays joined under
//! it, and what it says meanwhile is answered as ever.
//!
//! The program reads the log of a session on this machine alone. A
//! cell whose session's log is on another goes back to its cell at
//! once, and the line says so.

use std::io::{self, Write};
use std::time::Instant;

use terminal_kit::Exit;
use terminal_kit::layout::cut;

use super::{Ended, Said, Told, Window};
use crate::cell::Joined;
use crate::modes::{Does, Mode};

/// The program that writes a session's record, as it's named beside
/// the portal's own.
const PROGRAM: &str = "portal-record";

/// The most squares of a cell's name a note says, so the note's first
/// part fits a narrow line, as a note that names a cell it couldn't
/// join is cut.
const NAMED: usize = 24;

/// What the window holds of the record it can show.
pub(super) struct Recorded {
    /// The words that run the program that writes a record, before
    /// the session's id.
    pub(super) program: Vec<String>,
    /// The record shown, while one is.
    shown: Option<Shown>,
    /// How many records the window has shown.
    count: u64,
}

/// A record that stands in its cell's place.
struct Shown {
    /// Which join its screen says what it says as: counted down from
    /// the greatest, as the cells' joins are counted up from none,
    /// so neither is ever heard as the other.
    join: u64,
    /// The cell's own join, kept while the record is over it.
    under: Joined,
    /// Which of the window's joins that is.
    cell: u64,
    /// The code the program ended with, once it has.
    ended: Option<i32>,
    /// What the line says while nothing else is said on it.
    says: Vec<String>,
}

impl Default for Recorded {
    /// The program is the one beside the portal's own, as the two
    /// are installed, so the record is read by the code the window
    /// was built with, whatever his path names.
    fn default() -> Self {
        let beside = std::env::current_exe().ok().and_then(|portal| {
            let program = portal.with_file_name(PROGRAM);
            program.to_str().map(str::to_owned)
        });
        Self {
            program: vec![beside.unwrap_or_else(|| PROGRAM.to_owned())],
            shown: None,
            count: 0,
        }
    }
}

impl<Out: Write> Window<Out> {
    /// Does what a key or a command asked of the record, and gives
    /// the rest to be done as ever. While a record is shown, what
    /// closes the window and what goes to the cell before this one
    /// go back to the cell instead: `:q` closes what he's in, as it
    /// closes the finder, and the cell is what he was in before.
    pub(super) fn recording(&mut self, does: Vec<Does>) -> Vec<Does> {
        let mut rest = Vec::with_capacity(does.len());
        for does in does {
            match does {
                Does::Record => self.records(),
                Does::Leave | Does::Back if self.recorded.shown.is_some() => self.unrecords(),
                other => rest.push(other),
            }
        }
        rest
    }

    /// Shows the record of the session shown in its cell's place.
    fn records(&mut self) {
        if self.recorded.shown.is_some() {
            return;
        }
        let name = cut(&self.cell.name, NAMED);
        if self.cell.session.is_empty() {
            self.modes
                .stand(&[&format!("{name} has no session to read")]);
            return;
        }
        let join = u64::MAX - self.recorded.count;
        let tell = self.tell.clone();
        let mut words = self.recorded.program.clone();
        words.push(self.cell.session.clone());
        let joined = Joined::start(&words, self.joined.size(), move |said| {
            // A window that has closed hears nothing more.
            let _ = tell.send(Told::Cell(join, said));
        });
        match joined {
            Ok(joined) => {
                self.recorded.count += 1;
                // What was last sought is his, not the cell's.
                joined.seeks_as(&self.joined);
                let says = vec![format!("record of {name}"), ":q goes back".to_owned()];
                let parts: Vec<&str> = says.iter().map(String::as_str).collect();
                self.modes.stand(&parts);
                self.recorded.shown = Some(Shown {
                    join,
                    under: std::mem::replace(&mut self.joined, joined),
                    cell: self.join,
                    ended: None,
                    says,
                });
                self.last = None;
            }
            Err(why) => {
                let failed = format!("couldn't read the record of {name}");
                self.modes.stand(&[&failed, &why.to_string()]);
            }
        }
    }

    /// Shows the cell again, as it is now, in the place of its
    /// record. The record's program is hung up on, as a cell left
    /// is, and ends.
    fn unrecords(&mut self) {
        let Some(shown) = self.recorded.shown.take() else {
            return;
        };
        let mut cell = shown.under;
        // The window may have changed its size over the record.
        cell.resize(self.joined.size());
        cell.seeks_as(&self.joined);
        self.joined = cell;
        self.last = None;
        self.names_the_cell(Instant::now());
    }

    /// Whether a join's screen is one a record shown has the window
    /// hear apart: the record's own, or the cell's under it.
    pub(super) fn in_record(&self, join: u64) -> bool {
        let shown = self.recorded.shown.as_ref();
        shown.is_some_and(|shown| join == shown.join || join == self.join)
    }

    /// Hears what a screen said while a record is shown. The cell
    /// under it is answered as ever, on its own screen, and one that
    /// ends is shown again first, since its end is the window's. The
    /// record asks nothing of its terminal; its end goes back to the
    /// cell and says why it ended.
    pub(super) fn record_said(&mut self, join: u64, said: Said) -> io::Result<Option<Ended>> {
        let Some(shown) = self.recorded.shown.as_mut() else {
            return Ok(None);
        };
        if join != shown.join {
            if matches!(said, Said::Exit) {
                self.unrecords();
            }
            self.under();
            self.first_drawn(&said);
            let ended = self.said(said);
            self.under();
            return ended;
        }
        match said {
            Said::ChildExit(status) => shown.ended = status.code(),
            Said::Exit => {
                let ended = shown.ended;
                let name = cut(&self.cell.name, NAMED);
                let note = if ended == Some(i32::from(Exit::NotFound.code())) {
                    // A KNOWN WRONG, said as one: the node knows
                    // which machine holds the session and the cell
                    // doesn't carry it, so no machine is named.
                    let elsewhere = format!("{name}'s record isn't on this machine");
                    vec![elsewhere, "not read from here yet".to_owned()]
                } else {
                    vec![format!("the record of {name} ended"), self.last_said()]
                };
                self.unrecords();
                let parts: Vec<&str> = note.iter().map(String::as_str).collect();
                self.modes.stand(&parts);
            }
            _ => {}
        }
        Ok(None)
    }

    /// Puts the cell's own screen in the record's place, or back
    /// under it, while a record is shown: asked twice about what the
    /// cell said, so it's answered on its own screen.
    fn under(&mut self) {
        if let Some(shown) = self.recorded.shown.as_mut() {
            std::mem::swap(&mut self.joined, &mut shown.under);
        }
    }

    /// Keeps the record to the cell it's of and to the keys being
    /// the window's, asked after anything the window hears. Another
    /// cell opened took its place, and the cell it was over is left
    /// as any cell left is. Keys given back are given to the cell,
    /// since a record takes none, so the cell is shown again at its
    /// newest, as giving it the keys always shows it.
    pub(super) fn record_kept(&mut self) {
        let Some(shown) = self.recorded.shown.as_ref() else {
            return;
        };
        if shown.cell != self.join {
            self.recorded.shown = None;
        } else if self.modes.mode == Mode::Cell {
            self.unrecords();
            self.joined.newest();
        }
    }

    /// What the line says of the record shown, while it says nothing
    /// else: that it is one, of which cell, and what goes back.
    pub(super) fn record_says(&self) -> Option<&[String]> {
        let shown = self.recorded.shown.as_ref()?;
        Some(shown.says.as_slice())
    }
}
