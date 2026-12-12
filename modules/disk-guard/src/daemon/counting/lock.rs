//! The lock a count reads under, where its machine names one: a file
//! whatever else reads the disk hard by night locks too, so neither
//! reads beside the other. It is the kernel's `flock`, which goes with
//! the count's thread however that ends, a guard that died included.

use std::fs::File;
use std::io;
use std::os::unix::fs::OpenOptionsExt;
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

/// Asks for the lock on the file at `path`, without waiting for it.
/// The file is opened to read, never made, never through a link and
/// never waited on: its folder is its account's to write, which may
/// leave there a pipe that never answers or a link to another's file,
/// and the machine's guard makes nothing in an account's folder.
pub(super) fn ask(path: &Path) -> Result<Under, Busy> {
    let opened = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path);
    let file = match opened {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Under::Absent),
        Err(error) => return Ok(Under::Refused(error)),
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

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::fs::{FlockOperation, flock};

    fn is(asked: &Result<Under, Busy>) -> &'static str {
        match asked {
            Ok(Under::Held(_)) => "held",
            Ok(Under::Absent) => "absent",
            Ok(Under::Refused(_)) => "refused",
            Err(Busy) => "busy",
        }
    }

    #[test]
    fn a_lock_is_held_until_dropped_and_busy_while_another_holds_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("walk.lock");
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
        drop(held);
        let asked = flock(&other, FlockOperation::NonBlockingLockExclusive);
        assert_eq!(asked, Ok(()), "let go as it is dropped");
    }

    #[test]
    fn what_is_no_file_or_a_link_is_refused_and_never_waited_on() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("folder");
        std::fs::create_dir(&folder).unwrap();
        assert_eq!(is(&ask(&folder)), "refused", "a folder");
        let file = dir.path().join("file");
        std::fs::write(&file, "").unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert_eq!(is(&ask(&link)), "refused", "a link to a file");
        // A pipe nobody writes: opened to read and waited on, it would
        // never answer.
        let pipe = dir.path().join("pipe");
        let mode = rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR;
        rustix::fs::mkfifoat(rustix::fs::CWD, &pipe, mode).unwrap();
        assert_eq!(is(&ask(&pipe)), "refused", "a pipe");
    }
}
