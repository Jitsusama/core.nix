//! How the window stands, said to the record programs ask of it
//! ([`crate::served`]) after each thing it hears: the cell it
//! shows, the one it is opening, whose the keys are, the focus and
//! its buffers, as the window itself holds each just then. So what
//! a program is answered is what the next frame draws, and nothing
//! is said there that the window worked out for the record alone.
//!
//! The machine a cell's session runs on is said where the window
//! was told it: by the cell's own record in the node's watch while
//! the node holds the cell, as Ctrl+V reads it (pasting.rs), and
//! after that by what the node said became of its session. The
//! node is asked nothing for it.

use std::borrow::Cow;
use std::io::Write;
use std::time::{Instant, SystemTime};

use daemon_serve::watch::Held;
use terminal_kit::layout::one_line;

use super::Window;
use crate::buffers::Buffers;
use crate::modes::Mode;
use crate::served::{Shown, Stood};

impl<Out: Write> Window<Out> {
    /// Tells the record how the window stands now, which tells
    /// those who watch it only where that isn't as it last said.
    pub(super) fn serves(&mut self) {
        let shown = Shown {
            address: Cow::Borrowed(&self.cell.address),
            session: Cow::Borrowed(&self.cell.session),
            name: Cow::Borrowed(&self.cell.name),
            machine: machine(&self.held, &self.buffers, &self.cell.address),
        };
        let stood = Stood {
            shows: Some(shown),
            opening: self.opening.as_deref().map(Cow::Borrowed),
            types_to_cell: self.modes.mode == Mode::Cell,
            focused: self.focus.has,
            buffers: self.buffers.addresses().map(Cow::Borrowed).collect(),
        };
        self.shows.served().tell(&stood);
    }

    /// Takes that a key, a press of the pointer or a paste of his
    /// reached the window's terminal at `at`, which the record says
    /// as when he last touched it. The terminal's clock is not the
    /// day's, so it is said as that long before now.
    pub(super) fn touched(&mut self, at: Instant) {
        let now = SystemTime::now();
        let then = now.checked_sub(at.elapsed()).unwrap_or(now);
        self.shows.served().touched(then);
    }
}

/// The machine the session of the cell at `address` runs on, on one
/// line: as its cell's record names it among the node's cells, or
/// once the node holds no such cell, as the node named it when
/// asked what became of the session. None where neither names one.
fn machine<'a>(held: &'a Held, buffers: &'a Buffers, address: &str) -> Option<Cow<'a, str>> {
    let record = held.get(&format!("cell:{address}"));
    let runs = record.and_then(|cell| cell.get("machine")?.as_str());
    let was = buffers.was(address);
    let named = runs.or_else(|| was.map(|was| was.machine.as_str()))?;
    let named = match one_line(named) {
        Cow::Borrowed(named) => Cow::Borrowed(named.trim()),
        Cow::Owned(named) => Cow::Owned(named.trim().to_owned()),
    };
    Some(named).filter(|named| !named.is_empty())
}
