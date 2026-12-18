//! A record of the presence or the leases folder told to a store's
//! readers once each time it changes, however many of its watch's
//! events name it.
//!
//! A whole write stages its file and renames it into place, and a
//! watch tells of the rename twice: by the name the file took, and
//! by both its names. A reader told at each judges every session
//! again, or reads the living ones whole, twice a write, for one
//! change.
//!
//! So the watch keeps the stamp it last told each record at, and
//! tells of a record only where an event finds it at another. The
//! stamp holds the file's inode with its length and times
//! ([`Stamp`]): a whole write is a new inode, so two within one
//! tick of the clock are two stamps. A record gone, or one that
//! can't be looked at, is told and nothing is kept of it, so what
//! is kept names no more than the records of the two folders; a
//! staged name is no record and is never asked of. A watch that may
//! have missed a change lets go of all it kept
//! ([`Once::forgets`]), and every record is told again at its next
//! event.
//!
//! Not told apart: a file written in place to the very length
//! within one tick of the clock after an event told of it, which no
//! look reads otherwise either ([`Stamp`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::super::folder::{Stamp, stamp_at};

/// The stamp a store's watch last told each record at, by its path.
#[derive(Debug, Default)]
pub(super) struct Once(BTreeMap<PathBuf, Stamp>);

impl Once {
    /// Whether the record at `path`, which an event of the watch
    /// names, stands otherwise than it was last told: at another
    /// stamp, at one where none is kept, or not as a plain file
    /// that can be looked at. The stamp found is kept as told.
    pub(super) fn anew(&mut self, path: &Path) -> bool {
        // A file that can't be looked at may have changed in any
        // way, so it is told as one gone is, each time.
        let Some(stamp) = stamp_at(path).ok().flatten() else {
            self.0.remove(path);
            return true;
        };
        self.0.insert(path.to_owned(), stamp) != Some(stamp)
    }

    /// Lets go of every stamp kept, as a watch that may have missed
    /// a change asks: each record is told at its next event.
    pub(super) fn forgets(&mut self) {
        self.0.clear();
    }
}
