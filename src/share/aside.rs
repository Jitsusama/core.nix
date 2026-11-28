//! Moving this machine's own copy of a quest's record or scratch folder
//! aside before the other end's copy takes its place, so nothing it held
//! is lost.
//!
//! A copy moves into mycelium's own folder where it can, and beside itself
//! where that folder is on another filesystem ([`aside`]). What moves it is
//! a [`Mover`], so a test can fail a move as a machine's filesystems would.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::ended::beside;

/// What moves a folder from one name to another. One implementation asks
/// the machine's filesystems; a test gives its own.
pub trait Mover: Send + Sync {
    /// Moves `from` to `to`, as `rename(2)` does.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
}

/// The machine's own filesystems.
pub struct Filesystem;

impl Mover for Filesystem {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }
}

/// Moves `folder` to `kept`, under `root`, by `mover`, answering where it
/// went. Where that fails, the folders made for `kept` are taken away
/// again as far up as they are empty, short of `root`; and where it
/// failed for crossing filesystems, `folder` moves beside itself instead,
/// under a name starting with a dot and stamped `stamp` ([`beside`]),
/// which [`may_name`](super::tree::may_name) never shares. Any other
/// failure is answered as it is, with `folder` where it was.
pub fn aside(
    folder: &Path,
    kept: &Path,
    root: &Path,
    stamp: &str,
    mover: &dyn Mover,
) -> io::Result<PathBuf> {
    let made = kept.parent().unwrap_or(kept);
    fs::create_dir_all(made)?;
    let error = match mover.rename(folder, kept) {
        Ok(()) => return Ok(kept.to_owned()),
        Err(error) => error,
    };
    for empty in made
        .ancestors()
        .take_while(|at| *at != root && at.starts_with(root))
    {
        if fs::remove_dir(empty).is_err() {
            break;
        }
    }
    if error.kind() != io::ErrorKind::CrossesDevices {
        return Err(error);
    }
    let name = folder
        .file_name()
        .ok_or_else(|| io::Error::other(format!("{} names no folder", folder.display())))?;
    let beside_itself = folder.with_file_name(beside(&name.to_string_lossy(), stamp));
    mover.rename(folder, &beside_itself)?;
    Ok(beside_itself)
}

/// A [`Mover`] for tests, failing the moves a test says.
#[cfg(test)]
pub mod fake {
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};

    use super::Mover;

    /// Moves as the filesystem does, but for a move from under `from` into
    /// `into` while `errno` holds an error the kernel gives, which that
    /// move fails with; 0 fails none. Each such move is counted in `tries`.
    #[derive(Clone)]
    pub struct Failing {
        /// Where a move fails from.
        pub from: PathBuf,
        /// Where a move fails to.
        pub into: PathBuf,
        /// The error a move there fails with, as the kernel numbers it.
        pub errno: Arc<AtomicI32>,
        /// How many moves there were tried.
        pub tries: Arc<AtomicUsize>,
    }

    impl Failing {
        /// One failing each move from under `from` into `into` with
        /// `errno`.
        pub fn moving(from: &Path, into: &Path, errno: rustix::io::Errno) -> Self {
            Self {
                from: from.to_owned(),
                into: into.to_owned(),
                errno: Arc::new(AtomicI32::new(errno.raw_os_error())),
                tries: Arc::new(AtomicUsize::new(0)),
            }
        }

        /// Fails no move from now on.
        pub fn pass(&self) {
            self.errno.store(0, Ordering::SeqCst);
        }

        /// How many such moves were tried.
        pub fn tried(&self) -> usize {
            self.tries.load(Ordering::SeqCst)
        }
    }

    impl Mover for Failing {
        fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
            if from.starts_with(&self.from) && to.starts_with(&self.into) {
                self.tries.fetch_add(1, Ordering::SeqCst);
                let errno = self.errno.load(Ordering::SeqCst);
                if errno != 0 {
                    return Err(io::Error::from_raw_os_error(errno));
                }
            }
            std::fs::rename(from, to)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::Failing;
    use super::*;
    use crate::share::ended::is_beside;
    use crate::share::tree::may_name;

    const QUEST: &str = "QEST-20261013-4UHC5Q";

    #[test]
    fn a_copy_that_cant_cross_filesystems_moves_aside_beside_itself() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("scratch").join(QUEST).join("notes");
        fs::create_dir_all(&folder).expect("made");
        fs::write(folder.join("old.md"), "kestrel's own\n").expect("written");
        let state = dir.path().join("state");
        let root = state.join("before-share");
        let stamp = "20261127T000000Z";
        let kept = root.join(stamp).join(QUEST).join("scratch/notes");
        // Another quest's copy moved aside in the same second stays.
        let neighbour = root.join(stamp).join("QEST-20261026-IZH11J/record");
        fs::create_dir_all(&neighbour).expect("made");
        fs::write(neighbour.join("README.md"), "# Other\n").expect("written");
        // As the kernel says it, so the mapping to the kind the move reads
        // is pinned too.
        let across = Failing::moving(dir.path(), &state, rustix::io::Errno::XDEV);

        let moved = aside(&folder, &kept, &root, stamp, &across).expect("moved");

        assert_eq!(
            moved,
            folder.with_file_name(format!(".notes.before-share-{stamp}")),
            "beside itself"
        );
        assert!(
            is_beside(&moved.file_name().expect("named").to_string_lossy()),
            "under a name the sweep keeps"
        );
        assert_eq!(
            fs::read_to_string(moved.join("old.md")).expect("kept"),
            "kestrel's own\n",
            "where nothing it held is lost"
        );
        assert!(
            !folder.exists(),
            "its place is free for the other end's copy"
        );
        let name = moved.file_name().expect("named").to_string_lossy();
        assert!(!may_name(&name), "and the copy aside is never shared");
        assert!(
            !root.join(stamp).join(QUEST).exists(),
            "no empty folder is left in mycelium's own"
        );
        assert_eq!(
            fs::read_to_string(neighbour.join("README.md")).expect("kept"),
            "# Other\n",
            "but one holding another's copy stays"
        );

        let again = dir.path().join("scratch").join(QUEST).join("bench");
        fs::create_dir_all(&again).expect("made");
        let kept = root.join(stamp).join(QUEST).join("scratch/bench");
        let moved = aside(&again, &kept, &root, stamp, &Filesystem).expect("moved");
        assert_eq!(
            moved, kept,
            "one on the same filesystem goes into mycelium's own"
        );
    }

    #[test]
    fn a_copy_that_cant_move_aside_for_any_other_reason_stays_where_it_is() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch").join(QUEST);
        let folder = scratch.join("notes");
        fs::create_dir_all(&folder).expect("made");
        fs::write(folder.join("old.md"), "kestrel's own\n").expect("written");
        let root = dir.path().join("state/before-share");
        let stamp = "20261127T000000Z";
        let kept = root.join(stamp).join(QUEST).join("scratch/notes");
        let refused = Failing::moving(dir.path(), &root, rustix::io::Errno::ACCESS);

        let error = aside(&folder, &kept, &root, stamp, &refused).expect_err("refused");

        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{error}");
        assert_eq!(
            fs::read_to_string(folder.join("old.md")).expect("kept"),
            "kestrel's own\n",
            "the copy stays where it was"
        );
        let beside: Vec<_> = fs::read_dir(&scratch)
            .expect("read")
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(beside, ["notes"], "with nothing moved beside it");
        assert!(
            !root.join(stamp).exists(),
            "and no folder made for it is left"
        );
        assert!(root.exists(), "short of mycelium's own");
    }
}
