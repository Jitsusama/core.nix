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
//! look whole, as a move of any mark a look reads does. Every link
//! of a node read them so, a listing of the folder a look a link
//! though no hypha had been renamed, so the folder's names are kept
//! by the stamp the system gives it, one keeping for the process:
//! a look asks for the stamp, and the folder is listed again only
//! where it moved.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::share::ledger::is_quest;
use crate::store::folders::plain::Files;

/// The folder of a state that holds them.
pub(crate) const FOLDER: &str = "renamed";

/// What a mark's name ends on while the moves are being made.
const MOVING: &str = ".moving";

/// What the mark of a rename under way holds where the record's
/// files are still to be rewritten.
const MENTIONS: &str = "mentions\n";

/// The names each state's folder of these marks last held, kept by
/// the folder's stamp: this process's one keeping, which the look
/// of every link reads.
static KEPT: LazyLock<Files> = LazyLock::new(Files::default);

/// The marks of the hyphae renamed on this machine.
pub(crate) struct Marks {
    folder: PathBuf,
}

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
        self.done.is_empty() && self.moving.is_empty()
    }
}

impl Marks {
    /// The marks kept in the state folder `state`.
    pub(crate) fn of(state: &Path) -> Self {
        Self {
            folder: state.join(FOLDER),
        }
    }

    /// Where the mark of a rename to `quest` under way lies.
    fn moving(&self, quest: &str) -> PathBuf {
        self.folder.join(format!("{quest}{MOVING}"))
    }

    /// How the mark of the hypha given the id `quest` stands; one
    /// that is no hypha's id has none, so no name leads out of the
    /// folder.
    ///
    /// # Errors
    ///
    /// When a mark is there and can't be read.
    pub(crate) fn stands(&self, quest: &str) -> io::Result<Mark> {
        if !is_quest(quest) {
            return Ok(Mark::None);
        }
        match fs::read_to_string(self.moving(quest)) {
            Ok(owed) => {
                return Ok(Mark::Moving {
                    mentions: owed == MENTIONS,
                });
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        match fs::symlink_metadata(self.folder.join(quest)) {
            Ok(_) => Ok(Mark::Done),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Mark::None),
            Err(error) => Err(error),
        }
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
        if !is_quest(quest) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{quest:?} is not a hypha's id"),
            ));
        }
        let stands = self.stands(quest)?;
        if stands != Mark::None {
            return Ok(stands);
        }
        fs::create_dir_all(&self.folder)?;
        self.lay(quest, mentions)?;
        Ok(Mark::Moving { mentions })
    }

    /// Lays the mark of the moves of `quest` under way whole, by a
    /// rename, owing its `mentions` or not.
    fn lay(&self, quest: &str, mentions: bool) -> io::Result<()> {
        let staged = self.folder.join(format!(".{quest}.mycelium.tmp"));
        fs::write(&staged, if mentions { MENTIONS } else { "" })?;
        fs::rename(staged, self.moving(quest))
    }

    /// Marks what the record's files say of the older id as
    /// rewritten, where the moves of `quest` under way still owe it:
    /// what is left of them any link's look may finish.
    ///
    /// # Errors
    ///
    /// When the mark can't be read or written.
    pub(crate) fn rewritten(&self, quest: &str) -> io::Result<()> {
        match self.stands(quest)? {
            Mark::Moving { mentions: true } => self.lay(quest, false),
            _ => Ok(()),
        }
    }

    /// Marks every move of the hypha given the id `quest` as made:
    /// the mark of its moves under way is the one that stands for
    /// good from here, by one rename. One marked so already stays.
    ///
    /// # Errors
    ///
    /// When the mark can't be moved, or neither mark stands.
    pub(crate) fn finish(&self, quest: &str) -> io::Result<()> {
        match fs::rename(self.moving(quest), self.folder.join(quest)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::symlink_metadata(self.folder.join(quest)).map(|_| ())
            }
            moved => moved,
        }
    }

    /// Every mark that stands; none where the folder isn't there. A
    /// name that is no hypha's id, as a mark being laid has, is no
    /// mark. The folder is listed where its stamp moved since it
    /// was last asked for, and else read as it was listed then.
    ///
    /// # Errors
    ///
    /// When the folder is there and can't be listed, each name or
    /// all.
    pub(crate) fn standing(&self) -> io::Result<Standing> {
        let named = match KEPT.names(&self.folder) {
            Ok(named) => named,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Standing::default());
            }
            Err(error) => return Err(error),
        };
        if let Some((kind, why)) = &named.unsaid {
            return Err(io::Error::new(*kind, why.clone()));
        }
        let mut standing = Standing::default();
        for name in named.said() {
            match name.strip_suffix(MOVING) {
                Some(quest) if is_quest(quest) => standing.moving.insert(quest.to_owned()),
                None if is_quest(name) => standing.done.insert(name.to_owned()),
                _ => false,
            };
        }
        Ok(standing)
    }
}
