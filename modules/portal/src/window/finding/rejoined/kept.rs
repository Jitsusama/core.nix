//! What he types while the session shown is waited for. A session
//! that takes up newer tools is gone for seconds, and what he
//! typed in them was said to go nowhere each time (2026-12-15). It
//! is kept with the wait instead, the line saying so, and sent to
//! the join made again once that shows something, in the order he
//! typed it: a join that shows nothing has joined nothing, and
//! what went into a way that hung went nowhere unsaid. A wait that
//! ends with no such join says that none of it was sent, on the
//! line of the turn and in the journal, which is told how many
//! bytes and never which. What he puts or pastes in it is kept as
//! what he types is, once the clipboard has said its words, as the
//! paste the session's screen last asked for, and counted with what
//! he typed; a picture goes nowhere, said as before (pasting.rs).
//!
//! A wait keeps so much and no more, and says of what is typed
//! past it what it said of it all before; it keeps nothing after
//! a piece it had no room for, so what is sent is what he typed
//! up to there and never that with a piece gone from its middle.
//! A wait he left for another buffer is over, and the journal is
//! told that none of what it kept was sent. One he asked for keeps
//! nothing: its line says that it is asked for, and what he types
//! to it is said to go nowhere as it was.

use std::io::Write;

use super::super::super::Window;

/// How many bytes one wait keeps: more than he types in the minute
/// a wait lasts. Chosen, not measured.
const MOST: usize = 1024;

/// What the line says first of what a wait keeps.
const KEPT: &str = "kept to send";

/// What the line of a turn says of what its wait kept and never
/// sent, after which session ended.
const UNSENT: &str = "nothing kept was sent";

/// What one wait keeps of what he typed, and whether a piece of
/// it was past what a wait keeps, after which it keeps no more.
#[derive(Debug, Default)]
pub(super) struct Typed {
    bytes: Vec<u8>,
    past: bool,
}

impl<Out: Write> Window<Out> {
    /// Whether what he types to the cell shown is kept for now: it
    /// is waited for unasked, and no join made again shows a thing.
    pub(in crate::window) fn keeps_typed(&self) -> bool {
        let waited = self.rejoins.waits_for(&self.cell.address);
        let shows = |joined: bool| joined && self.joined.shows();
        waited.is_some_and(|waited| !waited.asked && !shows(waited.joined))
    }

    /// Keeps `bytes`, typed to the cell shown, with its wait, and
    /// says so before what the line says of the wait; past what a
    /// wait keeps they are said to go nowhere, as is all he types
    /// after them.
    pub(in crate::window) fn keeps(&mut self, bytes: Vec<u8>) {
        let address = &self.cell.address;
        let its = |waited: &&mut super::Waited| waited.address == *address;
        let Some(waited) = self.rejoins.waited.as_mut().filter(its) else {
            return;
        };
        let typed = &mut waited.typed;
        if typed.past || typed.bytes.len() + bytes.len() > MOST {
            typed.past = true;
            self.says_it_ended();
            return;
        }
        typed.bytes.extend(bytes);
        let lost = waited.lost;
        let mut said = self.says_it_waits(lost);
        said.insert(0, KEPT.to_owned());
        self.modes.note = Some(said);
    }

    /// Sends what the wait for the cell shown kept to the join
    /// made again, which shows something, and tells the journal;
    /// the line then says the wait alone.
    pub(in crate::window) fn sends_kept(&mut self) {
        let address = &self.cell.address;
        let its = |waited: &&mut super::Waited| waited.address == *address;
        let Some(waited) = self.rejoins.waited.as_mut().filter(its) else {
            return;
        };
        let typed = std::mem::take(&mut waited.typed).bytes;
        if typed.is_empty() {
            return;
        }
        let how = format!("was sent {} bytes typed in its wait", typed.len());
        self.joined.write(typed);
        self.journal.rejoined(&self.cell, &how);
        if let Some(note) = &mut self.modes.note
            && note.first().is_some_and(|first| first == KEPT)
        {
            note.remove(0);
        }
    }

    /// Says that none of `typed`, what a wait for the cell at
    /// `address` that is over kept, was sent: in the journal, and
    /// where the cell is the one shown still on the line of the
    /// turn its wait ends in. A cell he left is said by what its
    /// buffer was last called, or by its address alone.
    pub(super) fn says_unsent(&mut self, typed: &Typed, address: &str) {
        if typed.bytes.is_empty() {
            return;
        }
        let bytes = typed.bytes.len();
        let how = format!("was sent none of {bytes} bytes typed in its wait");
        let mut cell = self.cell.clone();
        if address == cell.address {
            if let Some((_, says, _)) = &mut self.gone {
                says.insert(1, UNSENT.to_owned());
            }
        } else {
            let name = self.buffers.was(address).map(|was| was.name.clone());
            (cell.address, cell.name) = (address.to_owned(), name.unwrap_or_default());
        }
        self.journal.rejoined(&cell, &how);
    }
}
