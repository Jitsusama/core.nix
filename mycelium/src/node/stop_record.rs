//! The two names the record of the machines a stop reached is kept
//! under, and how keeping it ends short.
//!
//! A build after this one keeps the record under a later name. This
//! one reads that where it stands and its own where it doesn't, and
//! writes its own alone, taking the later away after each write: a
//! node from before this build knows its own name alone, so one
//! started again on the same state folder still reads what this one
//! kept.

use std::io;
use std::path::{Path, PathBuf};

/// The name a build after this one keeps the record of `file`
/// under, `starts.stopped.machines` beside it.
fn later(file: &Path) -> PathBuf {
    file.with_extension("machines")
}

/// How a write of the record ended short.
pub(super) enum Unkept {
    /// The record couldn't be written down, or taken away where
    /// nothing was left to keep.
    Unwritten(io::Error),
    /// It was written down, and the file under its later name, at
    /// this path, couldn't be taken away: a node started again reads
    /// that one in its place.
    Stands(PathBuf, io::Error),
}

impl From<io::Error> for Unkept {
    fn from(error: io::Error) -> Self {
        Self::Unwritten(error)
    }
}

/// The lines of the record `file` names, as a node starts: those
/// kept under its later name where that stands, those under its own
/// where it doesn't, and none where neither does.
///
/// # Errors
///
/// The file that couldn't be read, by its path, and why. One under
/// the later name is never passed over for the other: that one is
/// older, and a resume by it could let go what the person has since
/// stopped by name.
pub(super) fn read(file: &Path) -> Result<Option<String>, String> {
    let (from, read) = match std::fs::read_to_string(later(file)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            (file.to_owned(), std::fs::read_to_string(file))
        }
        read => (later(file), read),
    };
    match read {
        Ok(lines) => Ok(Some(lines)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", from.display())),
    }
}

/// Takes `file` away where it stands.
pub(super) fn gone(file: &Path) -> io::Result<()> {
    match std::fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Takes away the file under the later name of `file`, once `file`
/// is written or gone: left standing, it would be read at the next
/// start in place of what was written since. The record's own name
/// goes first, so no moment holds no record; a node stopped between
/// the two reads the later once more, older by that one write.
pub(super) fn later_gone(file: &Path) -> Result<(), Unkept> {
    let later = later(file);
    gone(&later).map_err(|error| Unkept::Stands(later, error))
}
