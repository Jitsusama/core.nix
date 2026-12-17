//! What moved in the claims folder, written together: the calls a
//! store told to do so answers. Nothing is held here: a store told
//! to write what moved together writes each record whole at each
//! keep, as every store does.

use std::io;
#[cfg(test)]
use std::time::Duration;

use super::Folders;

/// Has a test's own thread leave what moved unwritten for `wait`.
/// Nothing is left unwritten, so nothing reads it.
#[cfg(test)]
pub(crate) fn unwritten_for_here(_wait: Duration) {}

impl Folders {
    /// This store, told to write what moved in its claims together.
    #[must_use]
    pub fn writing_together(self) -> Self {
        self
    }

    /// Writes out what moved in the claims and is not yet written:
    /// nothing, since each record is written whole as it is kept.
    ///
    /// # Errors
    ///
    /// None: nothing is written.
    pub fn write_together(&self) -> io::Result<()> {
        Ok(())
    }
}
