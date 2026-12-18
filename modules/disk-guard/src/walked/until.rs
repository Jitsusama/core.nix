//! Folders read until their count is told to end. A walk stopped
//! keeps nothing, which is right for a count nobody waits for: the
//! next begins again. A count that ends at the time its machine gives
//! it would so keep nothing night after night on a machine whose
//! disks take longer than that, its rests included, and what it had
//! read is worth more than nothing to whoever reads the machine's
//! account. So a count told to end is not stopped: every folder it
//! has yet to open or list is refused it instead, with why, and the
//! walk runs out over what it already holds listed, which costs no
//! read; a folder being listed as the word comes is listed to its
//! end first. What it was refused it says by class as how many, and a
//! root not come to by the name its machine declared: never by where
//! the walk stood, which would tell whoever reads the count the name
//! of a folder deep in a tree they may not list. Its count isn't
//! whole, says it was ended, and is kept as what it is.

use super::{Entry, Folders, Most};
use std::cell::Cell;
use std::ffi::OsStr;
use std::io;
use std::path::Path;

/// What a count says, beside what it couldn't read, where it was
/// refused a folder because it was told to end.
pub const ENDED: &str = "this count was told to end before it had read all it was asked of, \
                         as at the end of the time its machine gives a count: it holds what \
                         was read until then, and each class holds more than is said";

/// Why a folder isn't opened or listed once its count was told to end.
#[derive(Debug)]
struct Ended;

impl std::fmt::Display for Ended {
    fn fmt(&self, said: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(said, "the count was told to end before it came to it")
    }
}

impl std::error::Error for Ended {}

/// The folders of `folders`, each opened and listed only until `ended`
/// says the count was told to end, and refused after.
pub struct Until<'a, F> {
    folders: &'a F,
    ended: &'a dyn Fn() -> bool,
    /// Whether a folder was refused yet: asked no more once one was.
    late: Cell<bool>,
}

impl<'a, F: Folders> Until<'a, F> {
    /// `folders`, read until `ended` says so: asked before each folder
    /// is opened or listed, and taken to say so ever after once it has.
    #[must_use]
    pub fn told(folders: &'a F, ended: &'a dyn Fn() -> bool) -> Self {
        Until {
            folders,
            ended,
            late: Cell::new(false),
        }
    }

    /// Nothing while the count goes on, and why a folder is refused
    /// once it was told to end.
    fn going(&self) -> io::Result<()> {
        if self.late.get() || (self.ended)() {
            self.late.set(true);
            return Err(io::Error::other(Ended));
        }
        Ok(())
    }
}

impl<F: Folders> Folders for Until<'_, F> {
    type Folder = F::Folder;

    // Every root is opened before any is walked, and held open: one
    // opened holds nothing listed, and is refused as its walk begins.
    fn root(&self, path: &Path) -> io::Result<Self::Folder> {
        self.folders.root(path)
    }

    fn open(&self, parent: &Self::Folder, name: &OsStr) -> io::Result<Self::Folder> {
        self.going()?;
        self.folders.open(parent, name)
    }

    fn device(&self, folder: &Self::Folder) -> u64 {
        self.folders.device(folder)
    }

    fn id(&self, folder: &Self::Folder) -> u64 {
        self.folders.id(folder)
    }

    fn disk(&self, folder: &Self::Folder) -> io::Result<u64> {
        self.folders.disk(folder)
    }

    fn list(&self, folder: &Self::Folder, room: usize) -> io::Result<Vec<Entry>> {
        self.going()?;
        self.folders.list(folder, room)
    }

    fn mounted(&self, parent: &Self::Folder, name: &OsStr) -> io::Result<Option<u64>> {
        self.folders.mounted(parent, name)
    }

    fn most(&self) -> Most {
        self.folders.most()
    }

    fn says(&self) -> &'static str {
        self.folders.says()
    }

    fn ended(&self) -> bool {
        self.late.get()
    }
}
