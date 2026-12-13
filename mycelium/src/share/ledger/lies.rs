//! Where a quest's files lie in the folder of this machine's ledgers.

use std::path::PathBuf;

use super::Ledgers;

impl Ledgers {
    /// Where the ledger of `quest` lies, there or not.
    pub(crate) fn lies(&self, quest: &str) -> PathBuf {
        self.folder.join(format!("{quest}.json"))
    }

    /// The file marking `quest` as one a person stopped sharing here,
    /// beside where its ledger was.
    pub(super) fn unshared_mark(&self, quest: &str) -> PathBuf {
        self.folder.join(format!("{quest}.unshared"))
    }
}
