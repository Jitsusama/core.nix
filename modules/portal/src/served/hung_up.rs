//! Where the socket's library writes of a caller it hung up on:
//! the journal, a line at a time. A daemon's standard error is its
//! journal and the library writes there unless told otherwise; a
//! window's is the terminal it draws on, so one that left a watch
//! unread would have a line written across his window.

use std::io;
use std::sync::Arc;

use crate::journal::Journal;

/// What takes the library's lines and says each whole one to the
/// journal, holding a part of one until its end comes.
pub(super) struct HungUp {
    journal: Arc<Journal>,
    part: Vec<u8>,
}

impl HungUp {
    /// Says each line to `journal`.
    pub(super) const fn to(journal: Arc<Journal>) -> Self {
        let part = Vec::new();
        Self { journal, part }
    }
}

impl io::Write for HungUp {
    fn write(&mut self, said: &[u8]) -> io::Result<usize> {
        for byte in said {
            if *byte == b'\n' {
                self.journal.hung_up(&String::from_utf8_lossy(&self.part));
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
