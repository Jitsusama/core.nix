//! What the landing end of a bulk stream stands on: its machine's
//! name, where the quests' scratch lies, how full the disk under it
//! is, and folders opened a piece at a time through no link.
//!
//! The landing end is a process sshd started for a pinned key, never
//! the node, so what it knows it reads from its machine's disk
//! ([`Ground`]). A part is laid under a quest's scratch, which a
//! session of another account may write: every piece of the path from
//! the scratch down is opened by its bare name within the folder
//! before it ([`Folder`]), following no link, and a file is judged by
//! what was opened, so nothing put in a name's place between a look
//! and a write is written through.

use std::fs;
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, FileType, FlockOperation, Mode, OFlags};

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
    /// The account the landing end runs as.
    fn account(&self) -> u32 {
        rustix::process::geteuid().as_raw()
    }
    /// Told as the last part of `session`'s scratch lands here from
    /// `from`, or is found laid, so every part its done file under
    /// `quest` names lies whole. A ground with nobody to tell does
    /// nothing by it; one whose machine runs a node tells that node
    /// ([`super::told::Telling`]).
    fn whole_landed(&self, _quest: &str, _session: &str, _from: &str) {}
}

/// A machine lent to what stands on it for a while: a fetch keeps
/// its ground for as long as it fetches.
impl<G: Ground + ?Sized> Ground for &G {
    fn here(&self) -> &str {
        (**self).here()
    }

    fn scratch(&self) -> &Path {
        (**self).scratch()
    }

    fn state(&self) -> &Path {
        (**self).state()
    }

    fn disk(&self) -> io::Result<Disk> {
        (**self).disk()
    }

    fn account(&self) -> u32 {
        (**self).account()
    }

    fn whole_landed(&self, quest: &str, session: &str, from: &str) {
        (**self).whole_landed(quest, session, from);
    }
}

/// A machine as its own disk says it.
#[derive(Debug, Clone)]
pub struct Machine {
    /// Its name.
    pub here: String,
    /// The folder that holds each quest's scratch.
    pub scratch: PathBuf,
    /// The folder its node keeps its own state in.
    pub state: PathBuf,
}

impl Ground for Machine {
    fn here(&self) -> &str {
        &self.here
    }

    fn scratch(&self) -> &Path {
        &self.scratch
    }

    fn state(&self) -> &Path {
        &self.state
    }

    fn disk(&self) -> io::Result<Disk> {
        let said = rustix::fs::statvfs(&self.scratch)?;
        let used = said
            .f_blocks
            .saturating_sub(said.f_bfree)
            .saturating_mul(said.f_frsize);
        let free = said.f_bavail.saturating_mul(said.f_frsize);
        Ok(Disk {
            used,
            size: used.saturating_add(free),
        })
    }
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
        (self.account == account || self.account == quest.account)
            && self.group == quest.group
            && self.mode & 0o002 == 0
    }
}

/// Why a piece of a path wasn't opened.
#[derive(Debug)]
pub enum Unopened {
    /// It is a link.
    Link,
    /// Nothing is there.
    Missing,
    /// It is neither a link nor what was asked for, a folder or a
    /// plain file.
    Other,
    /// Its system said why.
    Failed(io::Error),
}

impl From<io::Error> for Unopened {
    fn from(error: io::Error) -> Self {
        Self::Failed(error)
    }
}

/// A folder opened through no link, which what lies in it is opened
/// within by its bare name.
#[derive(Debug)]
pub struct Folder(fs::File);

/// How a folder is opened: to be read, as a folder, and never
/// through a link.
const AS_A_FOLDER: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

impl Folder {
    /// The folder at `path`, which its machine's own configuration
    /// names: the one path opened by more than a bare name.
    ///
    /// # Errors
    ///
    /// When it can't be opened as a folder.
    pub fn at(path: &Path) -> io::Result<Self> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        let opened = rustix::fs::open(path, flags, Mode::empty())?;
        Ok(Self(fs::File::from(opened)))
    }

    /// The folder `name` within this one.
    ///
    /// # Errors
    ///
    /// When `name` is a link, isn't there or is no folder.
    pub fn within(&self, name: &str) -> Result<Self, Unopened> {
        match rustix::fs::openat(&self.0, name, AS_A_FOLDER, Mode::empty()) {
            Ok(opened) => Ok(Self(fs::File::from(opened))),
            Err(error) => Err(self.unopened(name, error.into())),
        }
    }

    /// The folder `name` within this one, made where nothing is
    /// there, for its group to work in, and passing its group on to
    /// what is laid in it where this folder does: a quest's scratch
    /// does on a machine, so a part is its group's to take away. The
    /// bit that passes a group on is never set where the folder
    /// above lacks it, which some systems refuse and which would
    /// pass on no other group than the part gets without it.
    ///
    /// # Errors
    ///
    /// As [`Self::within`], and when it can't be made.
    pub fn made_within(&self, name: &str) -> Result<Self, Unopened> {
        match self.within(name) {
            Err(Unopened::Missing) => {}
            found => return found,
        }
        let worked = Mode::from_raw_mode(0o770);
        match rustix::fs::mkdirat(&self.0, name, worked) {
            // Another stream made it between the look and the make.
            Ok(()) | Err(rustix::io::Errno::EXIST) => {}
            Err(error) => return Err(Unopened::Failed(error.into())),
        }
        let made = self.within(name)?;
        // A make takes its mode less the umask, so its group's write
        // is set on what was opened, beside the bit the folder above
        // passed down to it.
        let owned = made.owned()?;
        if owned.account == rustix::process::geteuid().as_raw() {
            let passed_on = if owned.mode & 0o2000 == 0 {
                Mode::empty()
            } else {
                Mode::from_raw_mode(0o2000)
            };
            rustix::fs::fchmod(&made.0, worked | passed_on).map_err(io::Error::from)?;
        }
        Ok(made)
    }

    /// Who owns this folder.
    ///
    /// # Errors
    ///
    /// When it can't be asked.
    pub fn owned(&self) -> io::Result<Owned> {
        let said = self.0.metadata()?;
        Ok(Owned {
            account: said.uid(),
            group: said.gid(),
            mode: said.mode(),
        })
    }

    /// The plain file `name` within this folder, opened to be read,
    /// never waiting on a pipe's writer.
    ///
    /// # Errors
    ///
    /// When `name` is a link, isn't there or is no plain file.
    pub fn file(&self, name: &str) -> Result<fs::File, Unopened> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        self.plain(name, flags, Mode::empty())
    }

    /// The plain file `name` within this folder, opened to be added
    /// to at its end and made where nothing is there, its owner's to
    /// write and its group's to read. A file that bears another name
    /// too is none: a session may lay a name here for a file of its
    /// machine's that it may not write, and a part is never added to
    /// one.
    ///
    /// # Errors
    ///
    /// When `name` is a link or no plain file, bears another name as
    /// well, or can't be made.
    pub fn staged(&self, name: &str) -> Result<fs::File, Unopened> {
        let flags = OFlags::WRONLY
            | OFlags::APPEND
            | OFlags::CREATE
            | OFlags::NOFOLLOW
            | OFlags::NONBLOCK
            | OFlags::CLOEXEC;
        let laid = Mode::from_raw_mode(0o640);
        let file = self.plain(name, flags, laid)?;
        let said = file.metadata()?;
        if said.nlink() != 1 {
            return Err(Unopened::Other);
        }
        // A file made takes its mode less the umask.
        if said.uid() == rustix::process::geteuid().as_raw() {
            rustix::fs::fchmod(&file, laid).map_err(io::Error::from)?;
        }
        Ok(file)
    }

    /// `name` within this folder opened by `flags`, where what was
    /// opened is a plain file.
    fn plain(&self, name: &str, flags: OFlags, mode: Mode) -> Result<fs::File, Unopened> {
        let opened = match rustix::fs::openat(&self.0, name, flags, mode) {
            Ok(opened) => fs::File::from(opened),
            Err(error) => return Err(self.unopened(name, error.into())),
        };
        if opened.metadata()?.is_file() {
            Ok(opened)
        } else {
            Err(Unopened::Other)
        }
    }

    /// Why `name` within this folder wasn't opened, where opening it
    /// failed with `error`: looked at once more, through no link, to
    /// say which.
    fn unopened(&self, name: &str, error: io::Error) -> Unopened {
        match rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(said) if FileType::from_raw_mode(said.st_mode) == FileType::Symlink => {
                Unopened::Link
            }
            Err(rustix::io::Errno::NOENT) => Unopened::Missing,
            Ok(_) if error.kind() == io::ErrorKind::NotADirectory => Unopened::Other,
            _ => Unopened::Failed(error),
        }
    }

    /// Gives the file `from` within this folder the name `to` there,
    /// in place of whatever bore it, and syncs it under that name,
    /// opened through no link, so the name outlasts a loss of power.
    /// The folder is never synced: a session renames files into it,
    /// and its sync would empty each of those not synced first.
    ///
    /// # Errors
    ///
    /// When its system refuses the rename, or the file can't be
    /// opened or synced under its name, which it bears all the same.
    pub fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        rustix::fs::renameat(&self.0, from, &self.0, to)?;
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let named = rustix::fs::openat(&self.0, to, flags, Mode::empty())?;
        fs::File::from(named).sync_all()
    }

    /// Takes the file `name` out of this folder, if it is there.
    ///
    /// # Errors
    ///
    /// When its system refuses.
    pub fn remove(&self, name: &str) -> io::Result<()> {
        match rustix::fs::unlinkat(&self.0, name, AtFlags::empty()) {
            Ok(()) | Err(rustix::io::Errno::NOENT) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    /// The name of each thing in this folder.
    ///
    /// # Errors
    ///
    /// When it can't be listed.
    pub fn names(&self) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in rustix::fs::Dir::read_from(&self.0)? {
            let name = entry?.file_name().to_string_lossy().into_owned();
            if name != "." && name != ".." {
                names.push(name);
            }
        }
        Ok(names)
    }

    /// When the file `name` within this folder was last written to,
    /// through no link; none where it can't be told.
    #[must_use]
    pub fn written(&self, name: &str) -> Option<std::time::SystemTime> {
        self.file(name).ok()?.metadata().ok()?.modified().ok()
    }
}

/// A lock held on a file until this is dropped, which lets it go
/// itself and leaves that to no closing of the file: a lock is its
/// open file's, and a process this one starts holds a copy of every
/// file it has open until that process runs its program, so one let
/// go only by closing would stay held as long as such a copy lives,
/// and whoever asks for it next in that time would find it taken.
#[derive(Debug)]
pub struct Lock(OwnedFd);

impl AsFd for Lock {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // Nothing is left to do where it fails: the file closes next,
        // which lets the lock go once no copy of it is left.
        let _ = rustix::fs::flock(&self.0, FlockOperation::Unlock);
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
    use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(i32::try_from(OFlags::NOFOLLOW.bits()).unwrap_or_default())
        .open(folder.join(name))?;
    match rustix::fs::flock(&file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(Some(Lock(OwnedFd::from(file)))),
        Err(rustix::io::Errno::WOULDBLOCK) => Ok(None),
        Err(error) => Err(error.into()),
    }
}
