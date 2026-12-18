//! A hypha's ledger as a link's look is answered it without the
//! disk: the copy this process keeps as read, while the table of
//! what moved under this state has heard nothing of that ledger
//! move since the disk was last found to hold it so.
//!
//! Each link's look asks for the ledger of every hypha it shares,
//! and whether each is shared, and each ask went to the disk for
//! the stamp of the whole, of the lines beside it and of the node's
//! journal, to answer the copy kept as read nearly every time. A
//! whole another process writes, a line it adds to the journal, a
//! ledger it takes away: the table hears each, and the next ask
//! goes to the disk ([`recalled_apart`]). What this process itself
//! keeps or takes away it keeps as read, or lets go of, in the same
//! act, so the copy answers it before any watch could tell.
//!
//! Only a look is answered so. A hold and a read ask the disk, as
//! does every ask where the table can't say what moved.

use std::io;
use std::path::Path;
use std::sync::Arc;

use super::super::moved::{Marks, Recalled, recalled_apart};
use super::{Ledger, Ledgers, read_before, read_ledger};

/// The ledger at `path` as this process keeps it as read, if it
/// keeps one.
fn kept_as_read(path: &Path) -> Option<Arc<Ledger>> {
    let read = read_before();
    read.get(path).map(|(_, ledger)| Arc::clone(ledger))
}

impl Ledgers {
    /// The folder of state these ledgers are kept under.
    fn state(&self) -> &Path {
        self.folder.parent().unwrap_or(&self.folder)
    }

    /// The ledger of `quest`, a hypha's id, as [`Self::look`] answers
    /// it, or none where it has none: the copy kept as read where a
    /// look's table says nothing of it moved since the disk was
    /// found to hold that copy, and else as the disk holds it, which
    /// is remembered where the copy kept as read is then the one the
    /// disk answered.
    ///
    /// # Errors
    ///
    /// When the disk is asked and the ledger can't be read.
    pub(super) fn looked(&self, quest: &str) -> io::Result<Option<Arc<Ledger>>> {
        let path = self.lies(quest);
        let kept = |marks: &Marks| marks.ledger_stands(quest).map(|()| kept_as_read(&path));
        let asking = match recalled_apart(self.state(), kept) {
            Recalled::Kept(found) => return Ok(found),
            Recalled::Asked(asking) => Some(asking),
            Recalled::Disk => None,
        };
        let found = read_ledger(&path)?;
        if let Some(asking) = asking {
            // One parsed from a whole written under its read is kept
            // as read by none, and is asked of the disk again.
            let as_read = match (&found, kept_as_read(&path)) {
                (Some(found), Some(read)) => Arc::ptr_eq(found, &read),
                (found, read) => found.is_none() && read.is_none(),
            };
            if as_read {
                asking.keep(|marks| marks.keep_ledger(quest));
            }
        }
        Ok(found)
    }

    /// Whether the ledger of `quest` is there, as [`Self::shares`]
    /// answers it: whether this process keeps one as read, where a
    /// look's table says nothing of it moved since a look found the
    /// disk to hold what is kept ([`Self::looked`]), and else what
    /// the disk says.
    pub(super) fn there(&self, quest: &str) -> bool {
        let path = self.lies(quest);
        let kept = |marks: &Marks| {
            let stands = marks.ledger_stands(quest);
            stands.map(|()| kept_as_read(&path).is_some())
        };
        match recalled_apart(self.state(), kept) {
            Recalled::Kept(there) => there,
            Recalled::Asked(_) | Recalled::Disk => path.exists(),
        }
    }
}
