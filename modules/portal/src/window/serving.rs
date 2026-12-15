//! How the window stands, said to the record programs ask of it
//! ([`crate::served`]) after each thing it hears: the cell it
//! shows, the one it is opening, whose the keys are, the focus and
//! its buffers, as the window itself holds each just then. So what
//! a program is answered is what the next frame draws, and nothing
//! is said there that the window worked out for the record alone.
//!
//! The machine a cell's session runs on is said where the window
//! was told it, which today is only for a buffer whose cell the
//! node was asked the end of; the node is asked nothing for it.

use std::borrow::Cow;
use std::io::Write;
use std::time::{Instant, SystemTime};

use super::Window;
use crate::modes::Mode;
use crate::served::{Shown, Stood};

impl<Out: Write> Window<Out> {
    /// Tells the record how the window stands now, which tells
    /// those who watch it only where that isn't as it last said.
    pub(super) fn serves(&mut self) {
        let was = self.buffers.was(&self.cell.address);
        let machine = was.map(|was| was.machine.as_str());
        let shown = Shown {
            address: Cow::Borrowed(&self.cell.address),
            session: Cow::Borrowed(&self.cell.session),
            name: Cow::Borrowed(&self.cell.name),
            machine: machine
                .filter(|machine| !machine.is_empty())
                .map(Cow::Borrowed),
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
