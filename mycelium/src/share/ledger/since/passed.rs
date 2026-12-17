//! What is said and kept of the lines of a ledger that a read passes
//! over: the log told once a whole of those an older mycelium's whole
//! orphaned, and the one file a quest keeps of lines passed over
//! because one of them doesn't read, and what the log is told of
//! those the node's journal keeps.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use super::super::stamp::Stamp;
use super::{Lines, beside, journal, lines_at};

/// The whole each ledger's passed lines were last said under
/// ([`over`]), by its path.
static TOLD: LazyLock<Mutex<HashMap<PathBuf, Stamp>>> = LazyLock::new(Mutex::default);

/// Says once a whole that `lines` lines of the ledger at `path`,
/// whose whole is stamped `json` and names no number, are passed
/// over.
pub(super) fn over(path: &Path, json: &Stamp, lines: usize) {
    let mut told = TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    if lines == 0 || told.insert(path.to_owned(), *json) == Some(*json) {
        return;
    }
    drop(told);
    let quest = path.file_stem().unwrap_or_default().to_string_lossy();
    let passed = if lines == 1 {
        "the 1 line kept since the whole before it is passed over and what it held is".to_owned()
    } else {
        format!(
            "the {lines} lines kept since the whole before it are passed over and what they \
             held is"
        )
    };
    said!(
        "{quest}: a mycelium older than the one that keeps a ledger's changes in lines \
         beside it wrote this ledger whole, so {passed} lost on this machine"
    );
}

/// Where the one file of lines passed over that a quest keeps
/// stands, for the ledger at `path`.
pub(super) fn kept_aside(path: &Path) -> PathBuf {
    path.with_extension("passed")
}

/// Moves the file of lines of the ledger at `path`, read as `lines`
/// with some passed over that no whole is known to hold, to the one
/// such file its quest keeps ([`kept_aside`]), in place of any kept
/// before, and says so with how many were passed over: the ledger
/// is written whole without them, and a hand can still read what
/// they held. A file that isn't the one read, or can't be moved, is
/// taken away and nothing is said of it.
pub(super) fn set_aside(path: &Path, lines: Lines) {
    let kept = kept_aside(path);
    let read = (lines_at(path).ok().flatten()).is_some_and(|(inode, _)| inode == lines.inode);
    if !read || fs::rename(beside(path), &kept).is_err() {
        let _ = fs::remove_file(beside(path));
        return;
    }
    let quest = path.file_stem().unwrap_or_default().to_string_lossy();
    let (passed, stood) = match lines.aside {
        1 => ("it is passed over".to_owned(), "it"),
        more => (
            format!("it and the {} after it are passed over", more - 1),
            "they",
        ),
    };
    said!(
        "{quest}: a line kept of this ledger's changes doesn't read, so {passed}; the ledger \
         is written whole again, and the file {stood} stood in is kept as {}",
        kept.display()
    );
}

/// Keeps `lines`, those the node's journal held of the ledger at
/// `path` that a read passed over, as the one file of lines passed
/// over that its quest keeps ([`kept_aside`]), in place of any kept
/// before, and says so: the ledger is written whole without them,
/// and a hand can still read what they held. Where they can't be
/// read or kept so, the log says where they stand still.
pub(super) fn from_journal(path: &Path, lines: io::Result<Vec<u8>>) {
    let kept = kept_aside(path);
    let quest = path.file_stem().unwrap_or_default().to_string_lossy();
    let written = lines.and_then(|lines| fs::write(&kept, lines));
    let stand = if written.is_ok() {
        format!("are kept as {}", kept.display())
    } else {
        let journal = journal::beside(path);
        format!("stand in {} until it is turned", journal.display())
    };
    said!(
        "{quest}: a line the node's journal keeps of this ledger's changes doesn't read, or \
         the line before it is missing, so it and each line after it are passed over; the \
         ledger is written whole again, and they {stand}"
    );
}

/// Lets go of what this process kept of what it said of the ledger
/// at `path`, once that ledger is there no longer.
pub(super) fn let_go(path: &Path) {
    TOLD.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(path);
}
