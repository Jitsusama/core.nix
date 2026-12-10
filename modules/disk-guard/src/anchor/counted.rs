//! What a size walk counts once and how it ends: the links and shared
//! extents a size has taken in already, what faults had it leave out,
//! and the walk's own word that it was told to stop.

use super::Dir;
use rustix::fs::Dev;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

/// How a size walk ends with no size: told to stop, or failed at its
/// own folder. A stop is this word and never an error's kind, since the
/// kernel answers a call it interrupted with the kind a stop once ended
/// as. On 10 December a Mac's guard had begun its measure of what holds
/// the disk 3,153 times and finished none, each cut short some six
/// seconds in with no hold standing and nothing telling it to stop: a
/// call beneath the walk answered interrupted, the measure took that for
/// a hold beginning, and the fullest disk had nothing said of what held
/// it.
#[derive(Debug)]
pub enum NoSize {
    Stopped,
    Failed(io::Error),
}

impl From<io::Error> for NoSize {
    fn from(error: io::Error) -> NoSize {
        NoSize::Failed(error)
    }
}

/// Whether what a call answered is a fault: anything but a name gone
/// since its folder was listed, as a build replaces its files under a
/// walk and what went takes no room now, and what this account may not
/// read, which every walk leaves out until its mode or owner changes.
#[must_use]
pub fn fault(error: &io::Error) -> bool {
    !matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied
    )
}

/// What a size has counted already: files with several links, by device
/// and inode, and shared extents, by where they lie on the disk; and
/// what faults had it leave out, how many names and the first of them,
/// by its path beneath the walk, with what its call answered.
#[derive(Default)]
pub struct Counted {
    pub(super) inodes: HashSet<(Dev, u64)>,
    extents: HashSet<u64>,
    faults: u64,
    first: Option<(PathBuf, String)>,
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
    /// first of them with what its call answered, or none where none
    /// did. The name is where it lies beneath its walk, quoted, since
    /// anything that writes beneath a place names its folders: one
    /// holding a line break stays on the line that says it.
    #[must_use]
    pub fn faults(&self) -> Option<(u64, String)> {
        let (path, answered) = self.first.as_ref()?;
        Some((self.faults, format!("{}: {answered}", crate::quoted(path))))
    }

    /// Notes that a size left `name` out for `error`, where it's a fault.
    pub(crate) fn miss(&mut self, name: &OsStr, error: &io::Error) {
        if !fault(error) {
            return;
        }
        self.faults += 1;
        if self.first.is_none() {
            self.first = Some((PathBuf::from(name), error.to_string()));
        }
    }

    /// Notes that the first fault lies beneath the folder `name`, where
    /// it was noted since `noted` faults were and none had been: each
    /// folder a walk comes back up through says so, and the fault is
    /// named by its path beneath the walk, where a leaf's name alone
    /// would be one of hundreds beneath a home.
    fn under(&mut self, noted: u64, name: &OsStr) {
        if noted == 0
            && let Some((path, _)) = &mut self.first
        {
            *path = Path::new(name).join(&*path);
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

/// What the folder `name` beneath a walk adds to its size, `entry`
/// being what opening it gave and `size` what walks it: its bytes, or
/// nothing where a call failed in it, which `counted` notes as a miss,
/// one the kernel answers interrupted as any other. Only a stop ends
/// the walk above it.
pub(super) fn beneath(
    entry: io::Result<Option<Dir>>,
    name: &OsStr,
    counted: &mut Counted,
    size: impl FnOnce(&Dir, &mut Counted) -> Result<u64, NoSize>,
) -> Result<u64, NoSize> {
    let noted = counted.faults;
    let within = match entry {
        Ok(Some(folder)) => size(&folder, counted),
        // A folder on another filesystem is no part of this one's size.
        Ok(None) => Ok(0),
        Err(error) => Err(error.into()),
    };
    match within {
        Ok(bytes) => {
            counted.under(noted, name);
            Ok(bytes)
        }
        Err(NoSize::Stopped) => Err(NoSize::Stopped),
        Err(NoSize::Failed(error)) => {
            counted.miss(name, &error);
            Ok(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Counted, Dir, NoSize, beneath};
    use std::ffi::OsStr;
    use std::io::{Error, ErrorKind};

    fn interrupted() -> Error {
        Error::from_raw_os_error(libc::EINTR)
    }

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
        counted.miss(OsStr::new("later"), &interrupted());
        let (faults, first) = counted.faults().expect("two faults were noted");
        assert_eq!(faults, 2, "each fault is counted, and no refusal");
        assert!(
            first.starts_with("\"target\": ") && first.contains("os error 5"),
            "the first fault isn't said by its name and what its call answered: {first}"
        );
    }

    // Anything that writes beneath a place names its folders, and the
    // name of one a fault left out is said in the guard's log: a line
    // break in it would begin a line that reads as the guard's own, at
    // the priority its writer picked.
    #[test]
    fn a_name_that_would_begin_a_line_of_its_own_is_said_on_the_line_that_names_it() {
        let mut counted = Counted::default();
        counted.miss(OsStr::new("x\n<3>disk-guard: all is lost"), &interrupted());
        let (_, first) = counted.faults().expect("a fault was noted");
        assert!(
            !first.contains('\n') && first.starts_with("\"x\\n<3>disk-guard: all is lost\": "),
            "a name's line break isn't escaped where it is said: {first:?}"
        );
    }

    // The kernel answers a call it interrupted with the kind a stop once
    // ended as. Beneath a walk it is a fault like any other: the folder
    // is left out and the walk goes on, where a measure that took it for
    // a stop began again at every step and finished none.
    #[test]
    fn a_call_answered_interrupted_beneath_a_walk_is_a_miss_and_only_a_stop_ends_it() {
        assert!(
            matches!(NoSize::from(interrupted()), NoSize::Failed(_)),
            "what a call answered, interrupted or not, was taken for a stop"
        );
        let unwalked = |_: &Dir, _: &mut Counted| panic!("a folder that didn't open was walked");
        let mut counted = Counted::default();
        let name = OsStr::new("Caches");
        let added = beneath(Err(interrupted()), name, &mut counted, unwalked);
        assert!(
            matches!(added, Ok(0)),
            "a folder whose open was interrupted ended the walk: {added:?}"
        );
        let said = counted.faults();
        assert!(
            matches!(&said, Some((1, first)) if first.starts_with("\"Caches\": ")),
            "the folder an interrupted call left out wasn't noted as a miss: {said:?}"
        );
        let place = tempfile::tempdir().expect("the case has a folder");
        let open = || Dir::open(place.path()).map(Some);
        let mut whole = Counted::default();
        let failed = |_: &Dir, _: &mut Counted| Err(NoSize::Failed(interrupted()));
        let added = beneath(open(), name, &mut whole, failed);
        assert!(
            matches!(added, Ok(0)) && whole.missed(),
            "a folder whose listing was interrupted ended the walk or is no miss: {added:?}"
        );
        let mut whole = Counted::default();
        let added = beneath(open(), name, &mut whole, |_, _| Ok(7));
        assert!(
            matches!(added, Ok(7)),
            "a folder sized adds its bytes: {added:?}"
        );
        let other = beneath(Ok(None), name, &mut whole, unwalked);
        assert!(matches!(other, Ok(0)), "a folder on another disk adds none");
        let stopped = beneath(open(), name, &mut whole, |_, _| Err(NoSize::Stopped));
        assert!(
            matches!(stopped, Err(NoSize::Stopped)),
            "a stop beneath didn't end the walk above it: {stopped:?}"
        );
        assert!(!whole.missed(), "a stop or a size was noted as a miss");
    }

    // A fault several folders down is one of hundreds by its own name
    // beneath a home. Each folder the walk comes back up through puts
    // its name before the first fault's, and before no later one's.
    #[test]
    fn the_first_fault_is_named_by_its_path_beneath_the_walk() {
        let place = tempfile::tempdir().expect("the case has a folder");
        let open = || Dir::open(place.path()).map(Some);
        let mut counted = Counted::default();
        let within = |_: &Dir, counted: &mut Counted| {
            let deeper = |_: &Dir, counted: &mut Counted| {
                counted.miss(OsStr::new("Caches"), &interrupted());
                Ok(5)
            };
            beneath(open(), OsStr::new("Support"), counted, deeper)
        };
        let added = beneath(open(), OsStr::new("Library"), &mut counted, within);
        assert!(
            matches!(added, Ok(5)),
            "the folders above a fault add their bytes"
        );
        let later = |_: &Dir, counted: &mut Counted| {
            counted.miss(OsStr::new("deps"), &Error::from_raw_os_error(libc::EIO));
            Ok(1)
        };
        let added = beneath(open(), OsStr::new("src"), &mut counted, later);
        assert!(
            matches!(added, Ok(1)),
            "a folder after the first fault adds its bytes"
        );
        let said = counted.faults();
        assert!(
            matches!(&said, Some((2, first)) if first.starts_with("\"Library/Support/Caches\": ")),
            "the first fault isn't named by its path beneath the walk: {said:?}"
        );
    }
}
