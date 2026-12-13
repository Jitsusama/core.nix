//! Whether a quest has ended on this machine, as its README and its
//! ledger say.

use std::fs;
use std::io;

#[cfg(test)]
use super::ENDED_READ;
use super::{Places, has_ended, is_quest, readme_at};

/// Whether a quest's record waits to move aside for the other end's
/// copy, as its ledger says ([`Places::waits`]).
pub(super) enum Waits {
    /// It doesn't: its ledger reads and says so.
    No,
    /// It has no ledger to say: the quest is shared here no longer,
    /// or the id is no quest's.
    Gone,
    /// It does, as its ledger says, for the copy of this machine
    /// where the ledger names one.
    Aside(Option<String>),
    /// It isn't known: the quest's ledger is there and can't be read,
    /// for this.
    Unread(io::Error),
}

impl Places {
    /// Whether quest `id` has ended on this machine: its README says it
    /// concluded or was retired. A record waiting to move aside for the
    /// other end's copy isn't the shared quest's, so its README says
    /// nothing of whether the quest ended. An id that is no quest's
    /// names no quest's record, so no README is read under one: an id
    /// is a peer's to say, and a record is its id under the quests'
    /// folder.
    #[must_use]
    pub fn ended(&self, id: &str) -> bool {
        is_quest(id) && self.says_ended(id) && !self.waits_aside(id)
    }

    /// Whether quest `id`'s README says it has ended, read each time
    /// this is asked; one that isn't there, or can't be read, says
    /// nothing. A README is a session's to lay and this is asked at
    /// every look, some with the quest's ledger held, so it is read
    /// by one open that waits on no pipe, judged by what was opened
    /// and no further than its first [`super::README_MOST`] bytes
    /// ([`readme_at`]): one that is no plain file, or that holds
    /// more than was read with its front matter not whole in what
    /// was read, can't be read.
    fn says_ended(&self, id: &str) -> bool {
        self.ended_by_readme(id).0
    }

    /// Whether quest `id`'s README says it has ended
    /// ([`Self::says_ended`]), and whether that word lasts while
    /// nothing is heard of the quest's record: only that of a README
    /// that was read, a plain file of one name. One that couldn't be
    /// read may be read at the next ask with nothing heard between,
    /// as one shut and opened is; and a link, or a file of another
    /// name too, is written where no watch of the record hears.
    pub(super) fn ended_by_readme(&self, id: &str) -> (bool, bool) {
        use std::os::unix::fs::MetadataExt;
        #[cfg(test)]
        ENDED_READ.with_borrow_mut(|read| read.push(id.to_owned()));
        let readme = self.record(id).join("README.md");
        let says = readme_at(&readme).map(|readme| readme.is_some_and(|readme| has_ended(&readme)));
        let plain = |at: fs::Metadata| at.is_file() && at.nlink() == 1;
        let lasts = says.is_ok() && fs::symlink_metadata(&readme).is_ok_and(plain);
        (says.unwrap_or(false), lasts)
    }

    /// Whether quest `id`'s record waits to move aside for the other
    /// end's copy, so its README says nothing of the shared quest. A
    /// quest's ledger that is there and can't be read counts as one
    /// whose record waits, whatever failed its read but its absence:
    /// whether it waits isn't known, and a README taken to say
    /// nothing ends no quest, where one read as the shared quest's
    /// could end a quest that is live. An id that is no quest's has
    /// no ledger, so nothing waits under it.
    pub(super) fn waits_aside(&self, id: &str) -> bool {
        matches!(self.waits(id), Waits::Aside(_) | Waits::Unread(_))
    }

    /// Whether quest `id`'s record waits to move aside
    /// ([`Self::waits_aside`]), and where that isn't known, what
    /// failed the read of its ledger.
    pub(super) fn waits(&self, id: &str) -> Waits {
        match self.ledgers().read(id) {
            Ok(ledger) if ledger.aside => Waits::Aside(ledger.waits_for.clone()),
            Err(error) if unread(id, &error) => Waits::Unread(error),
            Ok(_) => Waits::No,
            Err(_) => Waits::Gone,
        }
    }
}

/// Whether `error`, which failed the read of the ledger of `id`, is of
/// a quest's ledger that is there and can't be read: not of one that
/// isn't there, a quest shared no longer, nor of an id that is no
/// quest's, which has none.
pub(super) fn unread(id: &str, error: &io::Error) -> bool {
    is_quest(id) && error.kind() != io::ErrorKind::NotFound
}
