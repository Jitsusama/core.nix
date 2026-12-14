//! Where a quest's files lie in the folder of this machine's ledgers.

use std::fs;
use std::io;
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

    /// Whether nothing kept here says `quest` was ever shared from
    /// this machine: no ledger of it, no mark of a person's stop of
    /// it and no line of a share of it once stopped ([`Self::end`]).
    /// Whatever stands at one of those names counts as kept, a link
    /// to nothing among them: none is read, so one that wouldn't
    /// read says as much as one that would.
    ///
    /// # Errors
    ///
    /// When one of the three can't be looked for, which the error
    /// names: not knowing is not never shared.
    pub(crate) fn never_shared(&self, quest: &str) -> io::Result<bool> {
        let stopped = self.folder.join(format!("{quest}.stopped"));
        for kept in [self.lies(quest), self.unshared_mark(quest), stopped] {
            match fs::symlink_metadata(&kept) {
                Ok(_) => return Ok(false),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    let said = format!("{} can't be looked for: {error}", kept.display());
                    return Err(io::Error::new(error.kind(), said));
                }
            }
        }
        Ok(true)
    }
}
