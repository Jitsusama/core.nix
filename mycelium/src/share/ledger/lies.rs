//! Where a quest's files lie in the folder of this machine's ledgers.

use std::fs;
use std::io;
use std::path::PathBuf;

use super::{Held, Ledgers};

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

    /// Sets by the ledger `was` holds, of a hypha being renamed to
    /// `quest`, and takes it away from under the id the hypha had:
    /// it is written whole beside the ledgers under a name no look
    /// reads, so while the hypha's folders move no ledger says a
    /// record that isn't there holds files, and none is lost to a
    /// machine that stops between. What this process held back of
    /// it stands in what is set by, and is held back no longer. The
    /// marks beside it move to `quest`'s name. One with no ledger
    /// sets nothing by, and leaves one set by before as it lies.
    ///
    /// # Errors
    ///
    /// When the ledger can't be written under that name or taken
    /// away, or a mark can't be moved.
    pub(crate) fn set_by(&self, was: &Held, quest: &str) -> io::Result<()> {
        let from = was.path.display();
        todo!("{from} set by for {}", self.lies(quest).display())
    }
}

impl Held {
    /// Lays the ledger set by for the hypha this holds
    /// ([`Ledgers::set_by`]) under that hypha's id, once its folders
    /// lie under it, and takes away what was set by. A ledger that
    /// lies there already is left, and what was set by taken away:
    /// it was laid before a stop. Nothing set by lays nothing.
    ///
    /// # Errors
    ///
    /// When what was set by can't be read as a ledger, or the
    /// ledger can't be written.
    pub(crate) fn lay_set_by(self) -> io::Result<()> {
        todo!("what was set by laid at {}", self.path.display())
    }
}
