//! A folder other accounts may write in, closed by one of this account's
//! alone. There a file's name and words say nothing of who put it there:
//! an account that may write in the folder can lay a file under any
//! name, or take one of this account's out of the way and put it back
//! once it says something else. So each file this account writes there
//! is written again as a copy, under the same name, in a folder of its
//! own, and the copy is what it reads back: what stands in the shared
//! folder under a name it keeps a copy of is never read. A file there
//! stays a plain file of one name, as every end of the mesh takes one,
//! so an end that keeps no copies reads and writes the folder as before.
//!
//! A file with no copy is taken only where it is a plain file of one
//! name, this account's own, and bears the mark of its kind, which
//! whoever closes the folder says: one an end that keeps no copies
//! wrote still reads, and another account's never does. That leaves an
//! account that may write such a file in place, or give it another
//! name the mark allows, able to: it closes once no end writes without
//! a copy.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Seek};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use rustix::fs::{AtFlags, Mode};

use super::{Folder, Kind, whole, wide};

/// What closes a folder other accounts may write in.
#[derive(Debug)]
pub(super) struct Closing {
    /// The folder of this account's alone that keeps a copy of each
    /// file it writes there.
    own: Arc<Folder>,
    /// Whether a file with no copy, of the name and words given, bears
    /// the mark of the kind the folder holds.
    marked: fn(&str, &[u8]) -> bool,
}

/// That a file in a closed folder is none this account vouches for.
#[derive(Debug)]
struct Laid(String);

impl std::fmt::Display for Laid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?} is no file of this node's account's that says what its kind does",
            self.0
        )
    }
}

impl std::error::Error for Laid {}

/// That the file `name` in a closed folder is none this account
/// vouches for: refused as one it may not open is.
fn laid(name: &str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, Laid(name.to_owned()))
}

/// That the copy of `name` couldn't be written among this account's
/// own, for `error`: told as the copy's, never as the shared folder's.
fn uncopied(name: &str, error: &io::Error) -> io::Error {
    let why = format!("this node's own copy of {name} couldn't be written: {error}");
    io::Error::new(error.kind(), why)
}

/// Whether a file or folder of the owner and mode given is this
/// account's. A test runs as one account, so in a test's build one
/// any may execute or search, which nothing the mesh keeps here is,
/// is taken as the next account's: the comparison that turns
/// another's away is then the one a test meets.
fn this_accounts(owner: u32, mode: u64) -> bool {
    let anothers = cfg!(test) && mode & 0o001 != 0;
    owner.wrapping_add(u32::from(anothers)) == rustix::process::geteuid().as_raw()
}

impl Folder {
    /// The folder at `path`, made if it is missing, for this account
    /// alone: another account's is refused, since what it holds is
    /// taken as this account's own word, and one of this account's
    /// made before with more than its own bits is given its own alone,
    /// so no other account reads or lists what it keeps.
    pub fn own_at(path: &Path) -> io::Result<Self> {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)?;
        let folder = Self::open(path, &[])?;
        let found = rustix::fs::fstat(&folder.0)?;
        if !this_accounts(found.st_uid, wide(found.st_mode)) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} isn't this account's own", path.display()),
            ));
        }
        if Mode::from_raw_mode(found.st_mode).intersects(Mode::RWXG | Mode::RWXO) {
            rustix::fs::fchmod(&folder.0, Mode::RWXU)?;
        }
        Ok(folder)
    }

    /// This folder, closed by `own`, a folder of this account's alone
    /// ([`Self::own_at`]): each file written here is written there
    /// too and read back from there, and a file with no copy there
    /// is read, touched and taken away only where it is this
    /// account's and `marked`, given its name and what it holds, says
    /// it bears the mark of the kind this folder holds. Anything else
    /// of a name is refused as a file this account may not open is.
    #[must_use]
    pub fn closed_by(self, own: Arc<Self>, marked: fn(&str, &[u8]) -> bool) -> Self {
        Self(self.0, Some(Closing { own, marked }))
    }

    /// Whether a folder of this account's alone closes this one.
    pub const fn closed(&self) -> bool {
        self.1.is_some()
    }

    /// Whether `error` refused a file in a closed folder as none this
    /// account vouches for.
    pub fn laid(error: &io::Error) -> bool {
        matches!(error.get_ref(), Some(inner) if inner.is::<Laid>())
    }

    /// The folder that keeps this one's copies, where it is closed.
    pub(super) fn copied(&self) -> Option<&Self> {
        self.1.as_ref().map(|closing| &*closing.own)
    }

    /// The name of each file written here that a copy is kept of; none
    /// where nothing closes the folder. A write left staged is none.
    pub fn copies(&self) -> io::Result<Vec<String>> {
        let Some(own) = self.copied() else {
            return Ok(Vec::new());
        };
        let copies = own.names()?.into_iter();
        Ok(copies
            .filter(|(name, kind)| *kind == Kind::File && !name.ends_with(".mycelium.tmp"))
            .map(|(name, _)| name)
            .collect())
    }

    /// What the copy kept of `name` holds, whatever stands here under
    /// the name; none where no copy is kept.
    pub fn kept(&self, name: &str) -> io::Result<Option<Vec<u8>>> {
        self.copied().map_or(Ok(None), |own| own.read(name))
    }

    /// `names`, this folder's listing, with each copy kept: a plain
    /// file of its name, whatever stands here under it or doesn't.
    pub(super) fn with_copies(
        &self,
        mut names: Vec<(String, Kind)>,
    ) -> io::Result<Vec<(String, Kind)>> {
        let mut copies: BTreeSet<String> = self.copies()?.into_iter().collect();
        if copies.is_empty() {
            return Ok(names);
        }
        for (name, kind) in &mut names {
            if copies.remove(name.as_str()) {
                *kind = Kind::File;
            }
        }
        names.extend(copies.into_iter().map(|copy| (copy, Kind::File)));
        Ok(names)
    }

    /// Writes `bytes` as `name` in this closed folder and as its copy
    /// in `own`. Both are staged before either is placed, so a want of
    /// room or of descriptors in either folder fails the write with
    /// nothing replaced. The copy is placed first: whoever is told of
    /// the file placed here then reads the copy that goes with it,
    /// never the one before. A copy standing that can't be opened to
    /// be put back fails the write the same way, nothing placed: read
    /// as none standing, it would be let go. Where the file here
    /// can't be placed, the
    /// copy is put back as it stood, or let go where none stood, so
    /// none stands for words this account was told it didn't write,
    /// and the words before, which it was told it wrote, read still:
    /// whoever puts a folder under the name takes no copy away.
    pub(super) fn write_copied(&self, own: &Self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let copy = own
            .staged(name, bytes)
            .map_err(|error| uncopied(name, &error))?;
        let staged = self
            .staged(name, bytes)
            .inspect_err(|_| own.unstaged(&copy))?;
        // The copy as it stands, held open to be put back, with the
        // new one placed over it.
        let replaced = own
            .opened(name)
            .inspect_err(|_| own.unstaged(&copy))
            .and_then(|before| own.placed(&copy, name).map(|()| before));
        let before = match replaced {
            Ok(before) => before,
            Err(error) => {
                self.unstaged(&staged);
                return Err(uncopied(name, &error));
            }
        };
        self.placed(&staged, name)
            .inspect_err(|_| own.put_back(name, before))
    }

    /// Puts `before`, the file `name` in this folder as it stood, back
    /// with the time it bore, the words written over it having failed;
    /// or takes the file away, where none stood or it can't be put
    /// back.
    fn put_back(&self, name: &str, before: Option<fs::File>) {
        let back = before.and_then(|file| {
            let at = file.metadata().and_then(|found| found.modified()).ok()?;
            let bytes = whole(&file, name).ok()?;
            self.write_whole(name, &bytes).ok()?;
            let _ = self.touch(name, at);
            Some(())
        });
        if back.is_none() {
            let _ = self.remove(name);
        }
    }

    /// The plain file `name` in this closed folder that no copy is
    /// kept of, and what it holds, read once, where this account
    /// vouches for it: it is this account's and bears its kind's
    /// mark. None where no file is there; any other file of the name
    /// is refused ([`laid`]), and another account's before it is
    /// opened, whatever else it is. One of this account's that is no
    /// plain file of one name, or holds more than any file here does,
    /// is refused the same: another account that may write here can
    /// give one a second name or write on to its end.
    pub(super) fn vouched(&self, name: &str) -> io::Result<Option<(fs::File, Vec<u8>)>> {
        let Some(closing) = &self.1 else {
            return Ok(None);
        };
        match rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(found) if !this_accounts(found.st_uid, wide(found.st_mode)) => {
                return Err(laid(name));
            }
            Ok(_) => {}
            Err(rustix::io::Errno::NOENT) => return Ok(None),
            Err(error) => return Err(error.into()),
        }
        // What it is, not what couldn't be done with it, is laid.
        let as_laid = |error: io::Error| match error.kind() {
            io::ErrorKind::InvalidData => laid(name),
            _ => error,
        };
        let Some(mut file) = self.opened(name).map_err(as_laid)? else {
            return Ok(None);
        };
        let found = file.metadata()?;
        if !this_accounts(found.uid(), found.mode().into()) {
            return Err(laid(name));
        }
        let bytes = whole(&file, name).map_err(as_laid)?;
        if !(closing.marked)(name, &bytes) {
            return Err(laid(name));
        }
        file.rewind()?;
        Ok(Some((file, bytes)))
    }

    /// Sets when the file this account vouches for as `name` in this
    /// closed folder was last written to `at`: its copy, and the file
    /// here where that is this account's still, since an end that
    /// keeps no copies reads the time from there. With a copy kept,
    /// another's file standing here is left as it is.
    pub(super) fn touch_vouched(&self, name: &str, at: SystemTime) -> io::Result<()> {
        let copied = match self.copied().map(|own| own.touch(name, at)) {
            Some(Err(error)) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            touched => matches!(touched, Some(Ok(()))),
        };
        if !copied {
            let Some((file, _)) = self.vouched(name)? else {
                return Err(io::Error::from(io::ErrorKind::NotFound));
            };
            return file.set_modified(at);
        }
        let ours = |file: &fs::File| {
            (file.metadata()).is_ok_and(|found| this_accounts(found.uid(), found.mode().into()))
        };
        match self.opened(name) {
            Ok(Some(file)) if ours(&file) => file.set_modified(at),
            _ => Ok(()),
        }
    }

    /// Whether what stands here as `name` is this account's; nothing
    /// there is no one's.
    pub fn ours(&self, name: &str) -> bool {
        rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW)
            .is_ok_and(|found| this_accounts(found.st_uid, wide(found.st_mode)))
    }
}
