//! What the landing end of a bulk stream stands on: its machine's
//! name, where the quests' scratch lies, and how full the disk under
//! it is.

use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::Path;

/// How full a disk is, as `df` reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Disk {
    /// The bytes in use.
    pub used: u64,
    /// The bytes in use and the bytes this account may still write:
    /// what `df` reads its hundredths against.
    pub size: u64,
}

/// The machine a bulk stream lands on, as its landing end reads it.
pub trait Ground {
    /// Its name, as a refusal says it.
    fn here(&self) -> &str;
    /// The folder that holds each quest's scratch, by the quest's id.
    fn scratch(&self) -> &Path;
    /// The folder its node keeps its own state in, where the streams
    /// landing now are counted.
    fn state(&self) -> &Path;
    /// How full the disk holding the scratch is.
    ///
    /// # Errors
    ///
    /// When the disk can't be asked.
    fn disk(&self) -> io::Result<Disk>;
}

/// A lock held on a file until this is dropped.
#[derive(Debug)]
pub struct Lock(OwnedFd);

impl AsFd for Lock {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

/// A lock on the file `name` in `folder`, made where it isn't there,
/// held until what is returned is dropped; none where another holds
/// it, in this process or any other.
///
/// # Errors
///
/// When the folder or the file can't be made or opened.
pub fn locked(folder: &Path, name: &str) -> io::Result<Option<Lock>> {
    todo!("{name} is locked in {}", folder.display())
}

/// Who owns a folder, and who may write it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owned {
    /// The account that owns it.
    pub account: u32,
    /// Its group.
    pub group: u32,
    /// Its mode.
    pub mode: u32,
}

impl Owned {
    /// Whether a folder owned so is one the landing end, running as
    /// `account`, lays parts in beside a quest's scratch owned as
    /// `quest`: its own or the scratch's owner's, in the scratch's
    /// group, and written by nobody outside the two.
    #[must_use]
    pub fn as_expected(&self, account: u32, quest: &Self) -> bool {
        todo!("{self:?} is judged for {account} beside {quest:?}")
    }
}
