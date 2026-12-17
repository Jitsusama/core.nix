//! Work a node has in hand that is no session, counted with the
//! sessions its machine holds running ([`super::running`]): a
//! carried session's scratch parts being sent by the bulk road.
//!
//! A machine that says it holds nothing is one a link is let rest
//! with and one that may be stopped, and a session whose parts are
//! still crossing has ended there, so nothing else would say the
//! machine is busy. The count is read by the node and by each end of
//! a link that comes in, which is a process of its own, so it is kept
//! where both read: a mark a piece of work, in a folder of the holds'
//! own folder, locked by the node for as long as the work lasts. A
//! mark whose lock is free counts nothing: its node ended with no
//! time to take it away, and the next mark laid takes it away.

use std::fs;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use rustix::fs::{FlockOperation, OFlags};

/// The folder, within the folder of holds, the marks lie in.
const FOLDER: &str = "in-hand";

/// How many marks this process has laid, so each has a name of its
/// own.
static LAID: AtomicU64 = AtomicU64::new(0);

/// Held while a mark is laid, so no mark this process is still
/// laying is found free by another it lays and taken away.
static LAYING: Mutex<()> = Mutex::new(());

/// A piece of work counted as in hand, until this is dropped.
#[derive(Debug)]
pub struct InHand {
    mark: PathBuf,
    lock: OwnedFd,
}

impl Drop for InHand {
    fn drop(&mut self) {
        // Taken away before its lock goes, so nothing finds it free
        // and still there; the lock is let go by name, since a
        // process begun meanwhile holds a copy of the open file until
        // it runs its program.
        let _ = fs::remove_file(&self.mark);
        let _ = rustix::fs::flock(&self.lock, FlockOperation::Unlock);
    }
}

/// The file `path`, opened through no link and locked for this
/// process alone, made where `made`; none where another holds its
/// lock or it isn't there.
fn locked(path: &Path, made: bool) -> io::Result<Option<OwnedFd>> {
    let opened = fs::OpenOptions::new()
        .write(true)
        .create(made)
        .mode(0o600)
        .custom_flags(i32::try_from(OFlags::NOFOLLOW.bits()).unwrap_or_default())
        .open(path);
    let file = match opened {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    match rustix::fs::flock(&file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(Some(OwnedFd::from(file))),
        Err(rustix::io::Errno::WOULDBLOCK) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// The names in `folder`, none where it can't be listed.
fn names(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).into_iter().flatten();
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

/// Counts one piece of work as in hand among what is held in `dir`,
/// until what is returned is dropped. Each mark there that nothing
/// holds, as a node that ended left it, is taken away first.
///
/// # Errors
///
/// When the mark can't be laid: the work is then counted by nothing.
pub fn laid(dir: &Path) -> io::Result<InHand> {
    let folder = dir.join(FOLDER);
    let _laying = LAYING.lock().unwrap_or_else(PoisonError::into_inner);
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)?;
    for left in names(&folder) {
        let left = folder.join(left);
        if let Ok(Some(free)) = locked(&left, false) {
            let _ = fs::remove_file(&left);
            drop(free);
        }
    }
    let name = format!(
        "{}-{}",
        std::process::id(),
        LAID.fetch_add(1, Ordering::Relaxed)
    );
    // Locked under a name no count reads and then named as a mark, so
    // a mark is never there to be read before its lock is held.
    let aside = folder.join(format!(".{name}"));
    let lock = locked(&aside, true)?
        .ok_or_else(|| io::Error::other("another holds the lock of a mark not yet laid"))?;
    let mark = folder.join(name);
    if let Err(error) = fs::rename(&aside, &mark) {
        let _ = fs::remove_file(&aside);
        return Err(error);
    }
    Ok(InHand { mark, lock })
}

/// How many pieces of work are in hand among what is held in `dir`:
/// the marks there whose lock a running node holds. It writes
/// nothing, and where no work was ever in hand it looks for one
/// folder and finds none.
#[must_use]
pub fn counted(dir: &Path) -> u32 {
    let folder = dir.join(FOLDER);
    let held = |name: &String| {
        if name.starts_with('.') {
            return false;
        }
        let opened = fs::OpenOptions::new()
            .read(true)
            .custom_flags(i32::try_from(OFlags::NOFOLLOW.bits()).unwrap_or_default())
            .open(folder.join(name));
        // A lock shared with every other count, so two that read at
        // once never read each other as work in hand.
        opened.is_ok_and(|file| {
            rustix::fs::flock(&file, FlockOperation::NonBlockingLockShared)
                == Err(rustix::io::Errno::WOULDBLOCK)
        })
    };
    u32::try_from(names(&folder).iter().filter(|name| held(name)).count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::{FOLDER, counted, laid};

    #[test]
    fn work_in_hand_is_counted_from_its_mark_until_it_is_dropped() {
        let dir = tempfile::tempdir().expect("a folder of holds");
        assert_eq!(counted(dir.path()), 0, "work is counted where none began");

        let first = laid(dir.path()).expect("a mark is laid");
        let second = laid(dir.path()).expect("a second is laid");
        assert_eq!(
            (counted(dir.path()), counted(dir.path())),
            (2, 2),
            "two pieces of work in hand are counted otherwise, or a count moved the next"
        );

        drop(first);
        assert_eq!(
            counted(dir.path()),
            1,
            "a piece of work that ended is still counted"
        );
        drop(second);
        assert_eq!(
            counted(dir.path()),
            0,
            "work is counted once all of it ended"
        );
        let left = std::fs::read_dir(dir.path().join(FOLDER)).expect("the marks' folder");
        assert_eq!(left.count(), 0, "a mark outlived its work");
    }

    // A node killed where it stands takes no mark away. Its lock went
    // with it, so its mark counts nothing, and the next piece of work
    // begun takes it away.
    #[test]
    fn a_mark_nothing_holds_counts_nothing_and_goes_as_the_next_is_laid() {
        let dir = tempfile::tempdir().expect("a folder of holds");
        let folder = dir.path().join(FOLDER);
        std::fs::create_dir_all(&folder).expect("the marks' folder");
        std::fs::write(folder.join("4242-0"), "").expect("a mark a node left");
        assert_eq!(
            counted(dir.path()),
            0,
            "a mark whose node ended is counted as work in hand"
        );

        let work = laid(dir.path()).expect("a mark is laid");

        assert_eq!(counted(dir.path()), 1, "the work begun isn't counted alone");
        assert!(
            !folder.join("4242-0").exists(),
            "the mark a node left stayed as the next was laid"
        );
        drop(work);
    }
}
