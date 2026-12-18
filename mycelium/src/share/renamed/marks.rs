//! The marks a rename leaves in this machine's state, under
//! `renamed/`, named by the id the hypha is given.
//!
//! `<id>.moving` stands from before the first move of what this
//! machine keeps of the hypha until the last is made, so a rename
//! cut short is found and finished, and neither id is said on a link
//! meanwhile. Where the rename was asked here it holds one line,
//! [`MENTIONS`], for as long as what the record's files say of the
//! older id is still to be rewritten: a rename cut short that owes
//! them is finished only by asking it again, since no link rewrites
//! a file, and one that owes none by any link's look. `<id>` stands
//! from the last move on, for good, and says the hypha once went by
//! the older id here: each link says so ahead of the id, and the
//! older id is never taken up beside it.
//!
//! A look reads them once, all of them, where it is whole
//! ([`Marks::standing`]), and a move of one makes each link's next
//! look whole, as a move of any mark a look reads does.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;

/// The marks of the hyphae renamed on this machine.
pub(crate) struct Marks;

/// How a hypha's mark stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    /// It has none: nothing renamed it here.
    None,
    /// Its moves are being made, or were cut short, and `mentions`
    /// says whether its record's files are still to be rewritten.
    Moving {
        /// Whether what its files say of the older id is owed.
        mentions: bool,
    },
    /// Every move of it is made.
    Done,
}

/// Every mark that stands, as one look read them.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Standing {
    /// The ids of the hyphae whose moves are all made.
    pub(crate) done: BTreeSet<String>,
    /// The ids of those whose moves are being made or were cut short.
    pub(crate) moving: BTreeSet<String>,
}

impl Standing {
    /// Whether no mark stands.
    pub(crate) fn is_empty(&self) -> bool {
        todo!("whether none of {:?} stands", self)
    }
}

impl Marks {
    /// The marks kept in the state folder `state`.
    pub(crate) fn of(state: &Path) -> Self {
        todo!("the marks kept in {}", state.display())
    }

    /// How the mark of the hypha given the id `quest` stands; one
    /// that is no hypha's id has none, so no name leads out of the
    /// folder.
    ///
    /// # Errors
    ///
    /// When a mark is there and can't be read.
    pub(crate) fn stands(&self, quest: &str) -> io::Result<Mark> {
        todo!("how the mark of {quest} stands")
    }

    /// Marks the moves of the hypha given the id `quest` as under
    /// way, owing its `mentions` or not, where no mark of it stands:
    /// one that stands is left as it is, so a rename asked again
    /// owes what it owed. The mark is laid whole, by a rename.
    ///
    /// # Errors
    ///
    /// When `quest` is no hypha's id, or the mark can't be read or
    /// written.
    pub(crate) fn begin(&self, quest: &str, mentions: bool) -> io::Result<Mark> {
        todo!("the moves of {quest} marked as under way, owing {mentions}")
    }

    /// Marks what the record's files say of the older id as
    /// rewritten, where the moves of `quest` under way still owe it:
    /// what is left of them any link's look may finish.
    ///
    /// # Errors
    ///
    /// When the mark can't be read or written.
    pub(crate) fn rewritten(&self, quest: &str) -> io::Result<()> {
        todo!("the files of {quest} marked as rewritten")
    }

    /// Marks every move of the hypha given the id `quest` as made:
    /// the mark of its moves under way is the one that stands for
    /// good from here, by one rename. One marked so already stays.
    ///
    /// # Errors
    ///
    /// When the mark can't be moved, or neither mark stands.
    pub(crate) fn finish(&self, quest: &str) -> io::Result<()> {
        todo!("every move of {quest} marked as made")
    }

    /// Every mark that stands; none where the folder isn't there. A
    /// name that is no hypha's id, as a mark being laid has, is no
    /// mark.
    ///
    /// # Errors
    ///
    /// When the folder is there and can't be listed.
    pub(crate) fn standing(&self) -> io::Result<Standing> {
        todo!("every mark that stands")
    }
}
