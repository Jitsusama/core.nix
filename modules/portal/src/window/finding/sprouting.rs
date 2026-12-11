//! New work started from the command line, and its cell shown once
//! the node holds one: `:Sprout WORDS` (sprout.rs). The node's
//! command is asked on a thread of its own, and a key never waits
//! on it: the line says it is asked, then where it started, and the
//! window goes to the cell by itself only while he is where he was
//! when he asked, in Normal with nothing selected and no other cell
//! being opened. Where he has gone to another cell since, is typing
//! or is over a list, it says the cell's address and what opens it,
//! and nothing moves under his hands.
//!
//! A node that says the address its session was present as names
//! the cell. One from before that says the hold alone, and the cell
//! is the one whose session's record names that hold: the node is
//! asked which that is as it starts and again as its cells move,
//! one ask at a time, until it says. An address that names no cell
//! once the node's cells have moved is no reason to wait for good:
//! the session is asked after then as well, and whichever names a
//! cell first shows it.
//!
//! Work that named no place and has no repository to begin in is
//! not lost to a refusal: the line asks him where, with the work
//! kept as he typed it, and starts it there at Return
//! (modes/placing.rs). It asks only while the keys are the window's
//! and nothing else is under way; else the line says what names a
//! place, as it did, and the command's history has his words. Tab
//! on that line finishes the place from those the node lists
//! (places.rs), asked for on the same thread.

use std::io::Write;

use terminal_kit::layout::cut;

use super::NAMED;
use crate::cells::{self, Cell};
use crate::modes::Mode;
use crate::reach::Sprouting;
use crate::sprout::{self, Sprout, Started};
use crate::window::{By, Window};

/// A cell started that the window has yet to show.
#[derive(Debug)]
pub(in crate::window) struct Awaited {
    started: Started,
    /// The address of the cell the window showed as he asked.
    from: String,
    /// The session that holds it, once the node said which.
    session: Option<String>,
    /// Whether the node is being asked which session holds it.
    asked: bool,
    /// Whether the node's cells have moved since it was last asked.
    moved: bool,
}

impl Awaited {
    /// Its cell among those the node holds, once it holds it: the
    /// one of the address the node said, or the one whose session
    /// holds it, since a cell may go by another address than the one
    /// its session was present as and would else be awaited for good.
    fn cell<'a>(&self, all: &'a [Cell]) -> Option<&'a Cell> {
        let named = |cell: &&Cell| {
            let address = self.started.address.as_deref();
            address.is_some_and(|address| cell.address.eq_ignore_ascii_case(address))
        };
        let held = |cell: &&Cell| self.session.as_ref() == Some(&cell.session);
        all.iter().find(named).or_else(|| all.iter().find(held))
    }
}

impl<Out: Write> Window<Out> {
    /// Has new work started, asked from the cell shown, and says so
    /// on the line: the keys stay whose they are.
    pub(super) fn sprouts(&mut self, words: String, place: Option<String>) {
        let start = Sprouting::Start(Sprout { words, place }, self.cell.clone());
        if self.sprouting.send(start).is_ok() {
            self.notes(&["sprouting", "its cell opens once it's here"]);
        } else {
            self.notes(&["nothing is left to ask the node"]);
        }
    }

    /// Has the places that could finish what he typed of one asked
    /// for, on the thread that starts work: the node lists them the
    /// first time, which no key waits on, and the line that asks
    /// takes them as they come (modes/placing.rs).
    pub(super) fn places(&mut self, typed: String, back: bool) {
        if self.sprouting.send(Sprouting::Places(typed, back)).is_err() {
            self.notes(&["nothing is left to ask the node"]);
        }
    }

    /// Has the places that could finish what he typed of one asked
    /// for as he types it, to list over the line. A thread that's
    /// gone lists none, and Tab says so where he asks it.
    pub(super) fn fits_a_place(&mut self, typed: String) {
        // Nothing is said of a list that can't come: it was a help.
        let _unheard = self.sprouting.send(Sprouting::Fit(typed));
    }

    /// Takes what became of work he said to start: why it didn't,
    /// said on the line as the node said it, or that it did, whose
    /// cell is awaited from here on. Work with nowhere to begin that
    /// named no place has him asked for one.
    pub(super) fn sprouted(
        &mut self,
        from: &Cell,
        asked: &Sprout,
        started: Result<Started, Vec<String>>,
    ) {
        let started = match started {
            Ok(started) => started,
            Err(why) => {
                let unplaced = asked.place.is_none() && sprout::unplaced(&why);
                let busy = self.opening.is_some();
                if !(unplaced && !busy && self.modes.asks_where(&asked.words)) {
                    let parts: Vec<&str> = why.iter().map(String::as_str).collect();
                    self.notes(&parts);
                }
                return;
            }
        };
        let on = format!("sprouted on {}", cut(&started.machine, NAMED));
        let unnamed = started.address.is_none();
        self.notes(&[&on, "its cell opens once it's here"]);
        self.awaited.push(Awaited {
            started,
            from: from.address.clone(),
            session: None,
            asked: false,
            // An address names its cell without the node being asked
            // more: only once its cells have moved and still hold no
            // such cell is the session that holds it asked after.
            moved: unnamed,
        });
        self.awaits();
    }

    /// Takes which session holds a start, where the node said one.
    pub(super) fn held_by(&mut self, started: &Started, holder: Option<&str>) {
        for awaited in &mut self.awaited {
            if awaited.started == *started {
                awaited.asked = false;
                awaited.session = holder.map(str::to_owned);
            }
        }
        self.awaits();
    }

    /// What follows each thing the node says of its cells: the list
    /// and what's read for it are brought up to them, and a cell
    /// awaited is looked for among them.
    pub(in crate::window) fn cells_moved(&mut self) {
        self.sees();
        self.read_waits();
        self.found_again();
        self.read_lines();
        for awaited in &mut self.awaited {
            awaited.moved = true;
        }
        self.awaits();
    }

    /// Shows each cell awaited that the node now holds, and has the
    /// node asked which session holds one not among them, where its
    /// cells have moved since it was last asked that, or since it
    /// said the address that should have named one.
    fn awaits(&mut self) {
        let all = cells::sessions(&self.held);
        let mut waiting = Vec::new();
        for mut awaited in std::mem::take(&mut self.awaited) {
            if let Some(cell) = awaited.cell(&all) {
                self.shows_sprouted(cell.clone(), &awaited.from);
                continue;
            }
            if awaited.session.is_none() && awaited.moved && !awaited.asked {
                let find = Sprouting::Find(awaited.started.clone());
                // A thread that has gone finds none, and the cell
                // stays his to open by name.
                awaited.asked = self.sprouting.send(find).is_ok();
                awaited.moved = false;
            }
            waiting.push(awaited);
        }
        self.awaited = waiting;
    }

    /// Opens a cell he had started, where he is still on the cell he
    /// asked from in Normal, with nothing selected and nothing else
    /// being opened; else says it by its address, which `:e` opens.
    /// One he has opened himself meanwhile is neither opened nor said.
    fn shows_sprouted(&mut self, cell: Cell, from: &str) {
        if cell.address == self.cell.address {
            return;
        }
        let his = self.modes.mode == Mode::Normal;
        let stayed = self.cell.address == from && self.modes.selects().is_none();
        if his && stayed && self.opening.is_none() {
            self.ask_to_open(cell, By::Made);
        } else {
            let sprouted = format!("sprouted {}", cell.address);
            let opens = format!(":e {} opens it", cell.address);
            self.notes(&[&sprouted, &opens]);
        }
    }
}
