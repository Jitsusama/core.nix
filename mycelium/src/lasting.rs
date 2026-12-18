//! A file's name made to outlast a loss of power with no sync of the
//! folder it lies in.
//!
//! A folder's sync writes down every name renamed into the folder
//! since its file system last committed, whoever renamed it, and a
//! file among them whose bytes its writer never synced comes back
//! empty where the machine stops before the next commit. The folders
//! the node writes in take such names from writers it knows nothing
//! of. A file's own sync writes down the name the file bears and
//! nothing of the files beside it. So what is written aside, synced
//! and renamed into its place is synced once more there, by its name,
//! and its folder is left to the file system's own time.

use std::fs;
use std::io;
use std::path::Path;

/// Syncs the file standing as `file`, opened again by that name to
/// be read, once what wrote it is closed: the name a rename gave it,
/// one where nothing stood too, then outlasts a loss of power, and so
/// does a file made under its name and never synced.
///
/// # Errors
///
/// When it can't be opened or synced. What it holds stands all the
/// same, and its name is left to the file system's next commit.
pub(crate) fn named(file: &Path) -> io::Result<()> {
    fs::File::open(file)?.sync_all()
}
