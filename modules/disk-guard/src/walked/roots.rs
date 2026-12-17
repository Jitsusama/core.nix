//! The roots a class declares, as a walk opens them: a folder held
//! open to be listed as its walk begins, and a file found through the
//! folder it is in.

use super::{Entry, Folders, Kind, known};
use std::io;
use std::path::Path;

/// A root as it opened: none where it lies on another disk.
pub(super) type Opened<F> = io::Result<Option<Root<F>>>;

/// What a root is.
pub(super) enum Root<F> {
    /// A folder, held open to be listed as its walk begins.
    Folder(F),
    /// A file, on the filesystem its folder is.
    File(u64, Entry),
}

impl<T> Root<T> {
    /// What it is by whatever name it is reached.
    pub(super) fn known<F: Folders<Folder = T>>(&self, folders: &F) -> (u64, u64) {
        match self {
            Self::Folder(folder) => known(folders, folder),
            Self::File(device, entry) => (*device, entry.id),
        }
    }
}

/// Why a root that is neither a folder nor a file isn't read: it holds
/// nothing a class was declared for.
const NEITHER: &str = "it is neither a folder nor a file";

/// Why a root isn't read that is no folder and that the folder it is
/// in doesn't list by the name declared: something is there, so it is
/// never said to hold nothing.
const UNLISTED: &str = "the folder it is in lists no such name, though something is \
                        there: declare it as the disk spells it";

/// Whether a root that doesn't open as a folder lies on the disk `on`:
/// it lies where it was declared, on the disk of the nearest folder
/// above it that opens, so a machine of several disks says a root that
/// is a link, a file or never made on one of them alone.
fn declared_on<F: Folders>(folders: &F, path: &Path, on: u64) -> io::Result<bool> {
    for above in path.ancestors().skip(1) {
        if let Ok(folder) = folders.root(above) {
            return Ok(folders.disk(&folder)? == on);
        }
    }
    Ok(true)
}

/// Opens the root `path`, a folder by itself and a file through the
/// folder it is in, which is listed in `room` to find it and let go:
/// none where it lies on another disk than `on`.
pub(super) fn root_of<F: Folders>(
    folders: &F,
    path: &Path,
    on: u64,
    room: usize,
) -> Opened<F::Folder> {
    let no_folder = match folders.root(path) {
        Ok(folder) if folders.disk(&folder)? != on => return Ok(None),
        Ok(folder) => return Ok(Some(Root::Folder(folder))),
        // A mount served from elsewhere is no disk of this machine's,
        // whichever disk the folder it is mounted on lies on.
        Err(error) if crate::pool::is_away(&error) => return Ok(None),
        Err(error) => error,
    };
    if !declared_on(folders, path, on)? {
        return Ok(None);
    }
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(no_folder);
    };
    if no_folder.kind() != io::ErrorKind::NotADirectory {
        return Err(no_folder);
    }
    let within = folders.root(parent)?;
    let found = folders
        .list(&within, room)?
        .into_iter()
        .find(|entry| entry.name == name);
    match found {
        None => Err(io::Error::other(UNLISTED)),
        Some(entry) if entry.kind == Kind::File => {
            Ok(Some(Root::File(folders.device(&within), entry)))
        }
        Some(Entry {
            kind: Kind::Unread(error),
            ..
        }) => Err(io::Error::from_raw_os_error(error)),
        Some(_) => Err(io::Error::other(NEITHER)),
    }
}
