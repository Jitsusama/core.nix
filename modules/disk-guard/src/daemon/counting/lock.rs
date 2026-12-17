//! The lock a count reads under, where its machine names one: a file
//! whatever else reads the disk hard by night locks too, so neither
//! reads beside the other. It is the kernel's `flock`, which goes with
//! the count's thread however that ends, a guard that died included.

use rustix::fs::{Mode, OFlags};
use std::fs::File;
use std::io;
use std::path::Path;

/// What a pass reads under, having asked for the lock on a file.
pub(super) enum Under {
    /// The lock, held until this is dropped.
    Held(File),
    /// No lock, no file being there: its folder is an account's
    /// runtime one, gone while the account is signed out, and a night
    /// with nobody signed in has nothing to read beside.
    Absent,
    /// No lock, what is there being none to hold, and why.
    Refused(io::Error),
}

impl Drop for Under {
    fn drop(&mut self) {
        // Let go by name, not by the file closing: a process the guard
        // began in that instant holds a copy of the file until it runs
        // its command, and would hold the lock with it.
        if let Under::Held(file) = self {
            let _ = rustix::fs::flock(&*file, rustix::fs::FlockOperation::Unlock);
        }
    }
}

/// Another holds the lock now.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Busy;

/// Why a lock whose path is a link, or passes through one, isn't
/// held: said in the guard's words, since the kernel's own name only
/// a count of links, and a Mac's `/tmp` and `/var` are links.
const LINKED: &str = "it is a link or is reached through one: name the file by its real path";

/// Asks for the lock on the file at `path`, without waiting for it.
/// The file is opened to read, never made, through no link anywhere
/// along its path and never waited on: its folder is its account's to
/// write, which may leave there a pipe that never answers, or a link,
/// as the file or as a folder above it, to a file others lock, which
/// the machine's guard would then hold against them. The guard makes
/// nothing in an account's folder.
pub(super) fn ask(path: &Path) -> Result<Under, Busy> {
    let file = match unlinked(path) {
        Ok(file) => File::from(file),
        Err(rustix::io::Errno::NOENT) => return Ok(Under::Absent),
        Err(rustix::io::Errno::LOOP) => return Ok(Under::Refused(io::Error::other(LINKED))),
        Err(error) => return Ok(Under::Refused(error.into())),
    };
    match file.metadata() {
        Ok(found) if found.is_file() => {}
        Ok(_) => return Ok(Under::Refused(io::Error::other("it is no file"))),
        Err(error) => return Ok(Under::Refused(error)),
    }
    match rustix::fs::flock(&file, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(Under::Held(file)),
        Err(rustix::io::Errno::WOULDBLOCK) => Err(Busy),
        Err(error) => Ok(Under::Refused(error.into())),
    }
}

/// Opens the file at `path` to read, through no link anywhere along
/// its path and without waiting on it, as Linux refuses a link.
#[cfg(target_os = "linux")]
fn unlinked(path: &Path) -> rustix::io::Result<rustix::fd::OwnedFd> {
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let no_link = rustix::fs::ResolveFlags::NO_SYMLINKS;
    rustix::fs::openat2(rustix::fs::CWD, path, flags, Mode::empty(), no_link)
}

/// Opens the file at `path` to read, through no link anywhere along
/// its path and without waiting on it, as macOS refuses a link.
#[cfg(target_os = "macos")]
fn unlinked(path: &Path) -> rustix::io::Result<rustix::fd::OwnedFd> {
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOFOLLOW_ANY;
    rustix::fs::open(path, flags, Mode::empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::fs::{FlockOperation, flock};
    use std::os::unix::ffi::OsStrExt;

    fn is(asked: &Result<Under, Busy>) -> &'static str {
        match asked {
            Ok(Under::Held(_)) => "held",
            Ok(Under::Absent) => "absent",
            Ok(Under::Refused(_)) => "refused",
            Err(Busy) => "busy",
        }
    }

    /// A folder to lock in, spelled through no link, as a lock's
    /// path must be: a run's temporary folder may be a link.
    fn folder() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().canonicalize().unwrap();
        (dir, real)
    }

    #[test]
    fn a_lock_is_held_until_dropped_and_busy_while_another_holds_it() {
        let (_dir, real) = folder();
        let path = real.join("walk.lock");
        assert_eq!(is(&ask(&path)), "absent", "with no file there");
        assert!(!path.exists(), "and none is made");
        std::fs::write(&path, "").unwrap();
        let other = File::open(&path).unwrap();
        flock(&other, FlockOperation::LockExclusive).unwrap();
        assert_eq!(is(&ask(&path)), "busy", "while another holds it");
        flock(&other, FlockOperation::Unlock).unwrap();
        let held = ask(&path);
        assert_eq!(is(&held), "held", "once it is let go");
        let asked = flock(&other, FlockOperation::NonBlockingLockExclusive);
        assert_eq!(
            asked,
            Err(rustix::io::Errno::WOULDBLOCK),
            "held from another"
        );
        // A copy of the held file, as a process the guard begins in
        // that instant holds until it runs its command: the lock goes
        // as the pass ends all the same.
        let Ok(Under::Held(file)) = &held else {
            unreachable!("held, by the line above");
        };
        let copy = file.try_clone().unwrap();
        drop(held);
        let asked = flock(&other, FlockOperation::NonBlockingLockExclusive);
        assert_eq!(asked, Ok(()), "let go as it is dropped, a copy still open");
        drop(copy);
    }

    #[test]
    fn what_is_no_file_or_a_link_is_refused_and_never_waited_on() {
        let (_dir, real) = folder();
        let folder = real.join("folder");
        std::fs::create_dir(&folder).unwrap();
        assert_eq!(is(&ask(&folder)), "refused", "a folder");
        let file = folder.join("file");
        std::fs::write(&file, "").unwrap();
        assert_eq!(is(&ask(&file)), "held", "a file, through no link");
        let link = real.join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert_eq!(is(&ask(&link)), "refused", "a link to a file");
        // A link in a folder's place, which the account that owns the
        // lock's folder can make there, leads to another's file.
        let aside = real.join("aside");
        std::os::unix::fs::symlink(&folder, &aside).unwrap();
        assert_eq!(
            is(&ask(&aside.join("file"))),
            "refused",
            "a file through a link in a folder's place"
        );
        assert_eq!(
            is(&ask(&aside.join("none"))),
            "refused",
            "nothing, through one"
        );
        let said = |asked: &Result<Under, Busy>| match asked {
            Ok(Under::Refused(error)) => error.to_string(),
            other => is(other).to_owned(),
        };
        assert_eq!(
            (said(&ask(&link)), said(&ask(&aside.join("file")))),
            (LINKED.to_owned(), LINKED.to_owned()),
            "a link and a path through one weren't said as that, in the guard's words"
        );
        // A pipe nobody writes: opened to read and waited on, it would
        // never answer.
        let pipe = real.join("pipe");
        let named = std::ffi::CString::new(pipe.as_os_str().as_bytes()).unwrap();
        // SAFETY: it reads a path that ends in a nought, and makes a
        // pipe there.
        let made = unsafe { libc::mkfifo(named.as_ptr(), 0o600) };
        assert_eq!(made, 0, "the pipe wasn't made");
        assert_eq!(is(&ask(&pipe)), "refused", "a pipe");
    }
}
