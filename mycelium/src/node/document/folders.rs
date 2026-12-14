//! How a quest's store, its folders and its files are opened for an
//! answer: each from the folder holding it, as what it is, and never
//! through a link.

use std::fs;
use std::path::Path;

use rustix::fs::{Mode, OFlags};
use rustix::io::Errno;

/// `found`, or none where the name isn't what was looked for there:
/// absent, a link or no folder. Any other failure says the store can't
/// be read now, which is no word on what it holds: so of a name this
/// account may not open, which the index passes over and its hypha may
/// still name, having only measured it.
pub(super) fn if_there<T>(found: Result<T, Errno>) -> Result<Option<T>, Errno> {
    match found {
        Ok(found) => Ok(Some(found)),
        Err(Errno::NOENT | Errno::NOTDIR | Errno::LOOP | Errno::MLINK | Errno::NAMETOOLONG) => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// How a folder is opened: as a folder and never through a link.
pub(super) const AS_FOLDER: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// The store at `path`, opened as the index opens it: wherever its
/// owner's path leads, since that path is the owner's own word; every
/// name below it is opened from the folder holding it. None only where
/// nothing is there: a store that is there and is no folder, or isn't
/// this account's to read, can't be read, which says nothing of what
/// it holds.
pub(super) fn root_at(path: &Path) -> Result<Option<fs::File>, Errno> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    match rustix::fs::open(path, flags, Mode::empty()) {
        Ok(root) => Ok(Some(fs::File::from(root))),
        Err(Errno::NOENT) => Ok(None),
        Err(error) => Err(error),
    }
}

/// The folder named `name` in `folder`, or none when it is a link or no
/// folder.
pub(super) fn folder_in(folder: &fs::File, name: &str) -> Result<Option<fs::File>, Errno> {
    let opened = rustix::fs::openat(folder, name, AS_FOLDER, Mode::empty());
    Ok(if_there(opened)?.map(fs::File::from))
}

/// The folder at `path` below `folder`, each name of the path opened
/// from the folder holding it and never through a link; none where a
/// name of it is no folder there, is empty, or is a folder's own `.`
/// or `..`.
pub(super) fn folder_below(folder: &fs::File, path: &str) -> Result<Option<fs::File>, Errno> {
    let mut at: Option<fs::File> = None;
    for part in path.split('/') {
        if matches!(part, "" | "." | "..") {
            return Ok(None);
        }
        let Some(next) = folder_in(at.as_ref().unwrap_or(folder), part)? else {
            return Ok(None);
        };
        at = Some(next);
    }
    Ok(at)
}

/// The regular file named `name` in `folder`, opened never through a
/// link and without waiting on a writer, or none when it isn't one.
pub(super) fn file_in(folder: &fs::File, name: &str) -> Result<Option<fs::File>, Errno> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let Some(opened) = if_there(rustix::fs::openat(folder, name, flags, Mode::empty()))? else {
        return Ok(None);
    };
    let file = fs::File::from(opened);
    let regular = file.metadata().is_ok_and(|meta| meta.file_type().is_file());
    Ok(regular.then_some(file))
}
