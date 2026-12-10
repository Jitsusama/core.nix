//! What a size walk counts once and how it ends: the links and shared
//! extents a size has taken in already, what faults had it leave out,
//! and the walk's own word that it was told to stop.

use rustix::fs::Dev;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::io;
use std::os::fd::OwnedFd;

/// How a size walk ends without a size: told to stop, or failed at its
/// own folder. A stop is this word and never an error's kind, since the
/// kernel answers a call it interrupted with the kind a stop once ended
/// as. On 10 December a Mac's guard had begun its measure of what holds
/// the disk 3,153 times and finished none, each cut short some six
/// seconds in with no hold standing and nothing telling it to stop: a
/// call beneath the walk answered interrupted, the measure took that for
/// a hold beginning, and the fullest disk had nothing said of what held
/// it.
#[derive(Debug)]
pub enum Ended {
    Stopped,
    Failed(io::Error),
}

impl From<io::Error> for Ended {
    fn from(error: io::Error) -> Ended {
        Ended::Failed(error)
    }
}

/// What a size has counted already: files with several links, by device
/// and inode, and shared extents, by where they lie on the disk; and
/// what faults had it leave out, how many names and the first of them
/// with what its call answered.
#[derive(Default)]
pub struct Counted {
    pub(super) inodes: HashSet<(Dev, u64)>,
    extents: HashSet<u64>,
    faults: u64,
    first: Option<String>,
}

impl Counted {
    /// Whether a size counted here left out what a fault kept it from
    /// reading, so it is short by what lies there and says nothing of
    /// what the next would find. A name gone since its folder was listed
    /// is none, and neither is what this account may not read: that is
    /// left out by every walk until its mode or owner changes, and the
    /// change stamps its subvolume as a write does.
    #[must_use]
    pub fn missed(&self) -> bool {
        self.faults > 0
    }

    /// How many names faults had sizes counted here leave out, and the
    /// first of them with what its call answered, or none where none did.
    #[must_use]
    pub fn faults(&self) -> Option<(u64, &str)> {
        self.first.as_deref().map(|first| (self.faults, first))
    }

    /// Notes that a size left `name` out for `error`, where it's a fault.
    pub(crate) fn miss(&mut self, name: &OsStr, error: &io::Error) {
        let kind = error.kind();
        if kind == io::ErrorKind::NotFound || kind == io::ErrorKind::PermissionDenied {
            return;
        }
        self.faults += 1;
        if self.first.is_none() {
            self.first = Some(format!("{}: {error}", name.to_string_lossy()));
        }
    }

    /// How many of a file's bytes lie in shared extents counted already,
    /// counting those that aren't yet.
    pub(super) fn again(&mut self, file: &OwnedFd) -> u64 {
        crate::pool::shared_extents(file)
            .into_iter()
            .filter(|&(physical, _)| !self.extents.insert(physical))
            .map(|(_, length)| length)
            .sum()
    }
}

/// What the folder `name` beneath a walk adds to its size: its bytes, or
/// nothing where a call failed in it, which `counted` notes as a miss,
/// one the kernel answers interrupted as any other. Only a stop ends the
/// walk above it.
pub(super) fn beneath(
    within: Result<u64, Ended>,
    name: &OsStr,
    counted: &mut Counted,
) -> Result<u64, Ended> {
    match within {
        Ok(bytes) => Ok(bytes),
        Err(Ended::Stopped) => Err(Ended::Stopped),
        Err(Ended::Failed(error)) => {
            counted.miss(name, &error);
            Ok(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Counted, Ended, beneath};
    use std::ffi::OsStr;
    use std::io::{Error, ErrorKind};

    #[test]
    fn a_name_gone_or_refused_is_no_miss_and_a_fault_is() {
        let mut counted = Counted::default();
        let name = OsStr::new("target");
        // A build replaces its files under a walk, and what went takes no
        // room now.
        counted.miss(name, &Error::from(ErrorKind::NotFound));
        assert!(!counted.missed(), "a name gone since its folder was listed");
        counted.miss(name, &Error::from(ErrorKind::PermissionDenied));
        assert!(!counted.missed(), "a folder this account may not read");
        assert_eq!(counted.faults(), None, "neither is a fault to say");
        counted.miss(name, &Error::from_raw_os_error(libc::EIO));
        assert!(counted.missed(), "a read the disk failed");
        counted.miss(OsStr::new("later"), &Error::from(ErrorKind::NotFound));
        assert!(counted.missed(), "a miss stays one whatever follows");
        counted.miss(OsStr::new("later"), &Error::from_raw_os_error(libc::EINTR));
        let (faults, first) = counted.faults().expect("two faults were noted");
        assert_eq!(faults, 2, "each fault is counted, and no refusal");
        assert!(
            first.starts_with("target: ") && first.contains("os error 5"),
            "the first fault isn't said by its name and what its call answered: {first}"
        );
    }

    // The kernel answers a call it interrupted with the kind a stop once
    // ended as. Beneath a walk it is a fault like any other: the folder
    // is left out and the walk goes on, where a measure that took it for
    // a stop began again at every step and finished none.
    #[test]
    fn a_call_answered_interrupted_beneath_a_walk_is_a_miss_and_only_a_stop_ends_it() {
        let mut counted = Counted::default();
        let name = OsStr::new("Caches");
        let interrupted = Ended::Failed(Error::from_raw_os_error(libc::EINTR));
        let added = beneath(Err(interrupted), name, &mut counted);
        assert!(
            matches!(added, Ok(0)),
            "an interrupted call beneath a walk ended it: {added:?}"
        );
        let said = counted
            .faults()
            .map(|(faults, first)| (faults, first.to_owned()));
        assert!(
            matches!(&said, Some((1, first)) if first.starts_with("Caches: ")),
            "the folder an interrupted call left out wasn't noted as a miss: {said:?}"
        );
        let mut whole = Counted::default();
        let added = beneath(Ok(7), name, &mut whole);
        assert!(
            matches!(added, Ok(7)),
            "a folder sized adds its bytes: {added:?}"
        );
        let stopped = beneath(Err(Ended::Stopped), name, &mut whole);
        assert!(
            matches!(stopped, Err(Ended::Stopped)),
            "a stop beneath didn't end the walk above it: {stopped:?}"
        );
        assert!(!whole.missed(), "a stop or a size was noted as a miss");
    }
}
