//! Where the socket's library writes of a caller it hung up on:
//! the journal, a line at a time. A daemon's standard error is its
//! journal and the library writes there unless told otherwise; a
//! window's is the terminal it draws on, so one that left a watch
//! unread would have a line written across his window. A caller
//! can be hung up on as often as a program connects and stops
//! reading, so these lines are paced as the socket's others are.

use std::io;
use std::sync::Arc;
use std::time::Instant;

use super::pace::{Kind, Pace, counted};
use crate::journal::Journal;

/// What takes the library's lines and says each whole one to the
/// journal, holding a part of one until its end comes.
pub(super) struct HungUp {
    journal: Arc<Journal>,
    pace: Arc<Pace>,
    /// What says when a line's end came.
    clock: Box<dyn Fn() -> Instant + Send>,
    part: Vec<u8>,
}

impl HungUp {
    /// Says each line to `journal`, as often as `pace` lets one be
    /// said.
    pub(super) fn to(journal: Arc<Journal>, pace: Arc<Pace>) -> Self {
        Self::timed(journal, pace, Box::new(Instant::now))
    }

    /// Says each as [`HungUp::to`] does, when a line's end came
    /// read from `clock`: a case turns one of its own, since a
    /// minute is not waited out.
    pub(super) fn timed(
        journal: Arc<Journal>,
        pace: Arc<Pace>,
        clock: Box<dyn Fn() -> Instant + Send>,
    ) -> Self {
        let part = Vec::new();
        Self {
            journal,
            pace,
            clock,
            part,
        }
    }
}

impl io::Write for HungUp {
    fn write(&mut self, said: &[u8]) -> io::Result<usize> {
        for byte in said {
            if *byte == b'\n' {
                let line = String::from_utf8_lossy(&self.part);
                if let Some(unsaid) = self.pace.due(Kind::HungUp, (self.clock)()) {
                    self.journal.hung_up(&counted(&line, unsaid));
                }
                self.part.clear();
            } else {
                self.part.push(*byte);
            }
        }
        Ok(said.len())
    }

    /// Nothing is held back but a line's part, which waits for its
    /// end.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
