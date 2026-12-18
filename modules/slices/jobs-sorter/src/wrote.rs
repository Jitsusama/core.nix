//! Says which files in a directory were written, made, moved or removed
//! since it was last asked, by name, so what reads a folder of files that
//! seldom change reads only those the kernel names.
//!
//! Two looks read files to find them as they were. The cache watch read
//! each piece's `memory.high` and `memory.events` every second, 280 reads
//! for 140 pieces, and those two change only when a ceiling is written or
//! a piece meets its own. And every fifth pass asked each of the mesh's
//! presence files when it was written, 533 of them on 18 December, to
//! read again the hundred that were. The kernel says a file written
//! through the filesystem, and a cgroup's file it changes itself where
//! its documentation says a file modified event is generated, as of
//! `memory.events`, to whoever watches the directory it is in (inotify),
//! with its name: on Linux 7.3 on 18 December a `memory.high` written
//! under app.slice was said to a watch of its cgroup's directory.
//!
//! What the kernel said of a directory is kept until it is taken, once.
//! Where the kernel dropped what it had to say for want of room, or the
//! directory was removed, nothing can be named, and the taker reads
//! everything as it did before; so does one of a directory that had more
//! than [`MOST`] names to say, so what nobody takes is bounded.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString, c_int};
use std::fs::File;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::census::stirs::{
    CREATE, DELETE, DELETE_SELF, IGNORED, MOVED_FROM, MOVED_TO, ONLYDIR, OVERFLOW, drained, told,
    watched,
};

/// A file was written.
const MODIFY: u32 = 0x2;
/// A file opened for writing was closed.
const CLOSE_WRITE: u32 = 0x8;

/// How many names are kept of one directory before it is said whole.
pub const MOST: usize = 4096;

/// The directories watched, and the files the kernel has named in each
/// since it was last taken.
#[derive(Debug)]
pub struct Wrote {
    events: File,
    /// Each directory's names, or none once they can't all be named.
    said: HashMap<c_int, Option<HashSet<OsString>>>,
}

impl Wrote {
    /// One watching nothing yet, or none on a kernel that gives no watch,
    /// as with too many open.
    pub fn new() -> Option<Self> {
        Some(Self {
            events: told()?,
            said: HashMap::new(),
        })
    }

    /// Watches `dir` for a file written, made, moved or removed in it and
    /// says what to take its names by, or none when it can't be watched.
    /// One newly watched can't be named until it is first taken, since
    /// what was written before the watch was never said.
    pub fn watch(&mut self, dir: &Path) -> Option<c_int> {
        let mask =
            MODIFY | CLOSE_WRITE | CREATE | DELETE | MOVED_FROM | MOVED_TO | DELETE_SELF | ONLYDIR;
        let watched = watched(&self.events, dir, mask)?;
        self.said.entry(watched).or_insert(None);
        Some(watched)
    }

    /// Reads what the kernel has said since the last drain.
    pub fn drain(&mut self) {
        let mut said = Vec::new();
        drained(&self.events, |watched, mask, name| {
            said.push((watched, mask, OsStr::from_bytes(name).to_owned()));
        });
        for (watched, mask, name) in said {
            self.note(watched, mask, name);
        }
    }

    /// Keeps what one event says: `name` in the directory the kernel
    /// names `watched`, with its `mask`.
    fn note(&mut self, watched: c_int, mask: u32, name: OsString) {
        if mask & OVERFLOW != 0 {
            for names in self.said.values_mut() {
                *names = None;
            }
        } else if mask & (IGNORED | DELETE_SELF) != 0 {
            // A directory removed is watched no longer, and another may be
            // named as it was.
            self.said.remove(&watched);
        } else if let Some(names) = self.said.get_mut(&watched) {
            match names {
                Some(kept) if kept.len() < MOST => {
                    kept.insert(name);
                }
                // What nobody takes isn't kept without end.
                _ => *names = None,
            }
        }
    }

    /// The files named in the directory `watched` names since it was last
    /// taken, or none where they can't all be named: it was never taken,
    /// the kernel dropped what it said, the directory has gone or there
    /// were more than [`MOST`].
    pub fn take(&mut self, watched: c_int) -> Option<HashSet<OsString>> {
        self.said.get_mut(&watched)?.replace(HashSet::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;
    use std::fs;

    /// One watching a folder of the case's own, taken once so it names
    /// what is written from here on: itself, the folder and what to take
    /// its names by.
    fn watching(name: &str) -> (Wrote, crate::tests::OwnDir, c_int) {
        let mut wrote = Wrote::new().expect("a watch");
        let dir = own_dir(name);
        let watched = wrote.watch(&dir.0).expect("the folder watched");
        assert_eq!(wrote.take(watched), None, "nothing was said before it");
        (wrote, dir, watched)
    }

    fn names(named: &[&str]) -> HashSet<OsString> {
        named.iter().map(OsString::from).collect()
    }

    #[test]
    fn a_file_written_made_moved_or_removed_is_named_once() {
        let (mut wrote, dir, watched) = watching("wrote-named");
        wrote.drain();
        assert_eq!(
            wrote.take(watched),
            Some(names(&[])),
            "nothing was written yet"
        );
        fs::write(dir.0.join("made"), "1").unwrap();
        fs::write(dir.0.join("beside"), "1").unwrap();
        fs::rename(dir.0.join("beside"), dir.0.join("moved")).unwrap();
        assert_eq!(
            wrote.take(watched),
            Some(names(&[])),
            "nothing was drained yet"
        );
        wrote.drain();
        assert_eq!(
            wrote.take(watched),
            Some(names(&["made", "beside", "moved"]))
        );
        wrote.drain();
        assert_eq!(wrote.take(watched), Some(names(&[])), "each is named once");
        fs::write(dir.0.join("made"), "2").unwrap();
        fs::remove_file(dir.0.join("moved")).unwrap();
        wrote.drain();
        assert_eq!(wrote.take(watched), Some(names(&["made", "moved"])));
    }

    #[test]
    fn a_file_written_through_a_name_in_another_folder_is_not_named() {
        let (mut wrote, dir, watched) = watching("wrote-elsewhere");
        let other = own_dir("wrote-elsewhere-other");
        fs::write(dir.0.join("file"), "1").unwrap();
        fs::hard_link(dir.0.join("file"), other.0.join("file")).unwrap();
        wrote.drain();
        wrote.take(watched);
        fs::write(other.0.join("file"), "2").unwrap();
        wrote.drain();
        assert_eq!(wrote.take(watched), Some(names(&[])));
    }

    #[test]
    fn a_folder_removed_or_never_watched_names_nothing() {
        let (mut wrote, dir, watched) = watching("wrote-gone");
        fs::remove_dir_all(&dir.0).unwrap();
        wrote.drain();
        assert_eq!(wrote.take(watched), None, "the folder has gone");
        assert_eq!(wrote.take(watched + 1), None, "nothing is watched by it");
        assert_eq!(wrote.watch(&dir.0), None, "no folder is there to watch");
    }

    #[test]
    fn what_the_kernel_dropped_or_more_names_than_are_kept_names_nothing_once() {
        let (mut wrote, _dir, watched) = watching("wrote-dropped");
        wrote.note(-1, OVERFLOW, OsString::new());
        assert_eq!(wrote.take(watched), None, "the kernel dropped some");
        assert_eq!(
            wrote.take(watched),
            Some(names(&[])),
            "it is named again after"
        );
        for name in 0..=MOST {
            wrote.note(watched, MODIFY, OsString::from(name.to_string()));
        }
        assert_eq!(wrote.take(watched), None, "too many to keep");
        wrote.note(watched, MODIFY, OsString::from("one"));
        assert_eq!(wrote.take(watched), Some(names(&["one"])));
    }
}
