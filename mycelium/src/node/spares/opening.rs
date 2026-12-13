//! How the folder of a run asked from another machine is opened, and
//! what is asked of it once open, before it is judged.

use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

/// Why a folder asked for isn't judged, with what the kernel said.
pub(super) enum Unjudged {
    /// It didn't open, for a fault other than the kernel's may-not
    /// at an opening by path alone, which says the node's account
    /// was stopped on its way there; or once open the kernel named
    /// no path for it.
    Shut(io::Error),
    /// The node's account may not enter it: the kernel said so as it
    /// was opened by its path alone, or of the folder once open.
    Barred(io::Error),
    /// It opened, and whether the node's account may enter it
    /// couldn't be asked.
    Unasked(io::Error),
}

impl Unjudged {
    /// Why a folder that didn't open isn't judged, as `fault` failed
    /// the opening: barred where the kernel says the node's account
    /// may not and the folder is opened `by_path_alone`, which asks
    /// nothing of the folder itself, so the account was stopped on its
    /// way there; shut for any other fault, and for every fault of an
    /// opening to read, which is refused so at a folder its account
    /// may enter and may not read.
    pub(super) fn unopened(fault: rustix::io::Errno, by_path_alone: bool) -> Self {
        if fault == rustix::io::Errno::ACCESS && by_path_alone {
            Self::Barred(fault.into())
        } else {
            Self::Shut(fault.into())
        }
    }

    /// Why an opened folder isn't judged, where asking whether the
    /// node's account may enter it failed as `fault`: barred where the
    /// kernel says it may not, and unasked for any other fault, which
    /// says nothing of who may enter.
    fn asked(fault: rustix::io::Errno) -> Self {
        if fault == rustix::io::Errno::ACCESS {
            Self::Barred(fault.into())
        } else {
            Self::Unasked(fault.into())
        }
    }

    /// What refuses the run `asker` asked of `machine` in `folder`,
    /// the folder said as it was asked: the node's log and a command
    /// that prints the answer each escape what they write. Each says
    /// first what its asker can do, and ends on who is told where that
    /// fails ([`crate::acts::TELLS`]). Asking again is taught where it
    /// may mend, and not for a folder the node's account may not
    /// enter; a folder whose opening to read is refused is said as
    /// one that can't be opened, asking again taught with it, and
    /// the folder a run may name instead is one that account can do
    /// with what the opening needs ([`CAN`]).
    pub(super) fn refusal(&self, machine: &str, folder: &Path, asker: &str) -> String {
        let (folder, tells) = (folder.display(), crate::acts::TELLS);
        let named = format!(
            "run that may name its folder may name one {machine}'s node can {CAN}, and \
             --folder /var/empty names one"
        );
        match self {
            Self::Shut(error) => format!(
                "{asker} asked to run in {folder}, which can't be opened to be judged: \
                 {error}. Asked again it is opened anew; a {named}. Where neither mends it, \
                 {tells}"
            ),
            Self::Unasked(error) => format!(
                "{asker} asked to run in {folder}, and whether {machine}'s node may enter it \
                 couldn't be asked: {error}. Asked again it is opened and asked anew; a \
                 {named}. Where neither mends it, {tells}"
            ),
            Self::Barred(error) => format!(
                "{asker} asked to run in {folder}, which {machine}'s node may not enter: \
                 {error}. A {named}; asked again as it was, it is refused so until that \
                 node's account may enter {folder}, which is for whoever keeps {machine} to \
                 bring about: {tells}"
            ),
        }
    }
}

/// How a folder is opened to be judged and entered: by its path alone,
/// which asks nothing of the folder itself. A worker machine's node
/// may enter its worker's home and may not read it, and judging reads
/// nothing in the folder; whether it may enter is asked once open.
#[cfg(not(target_os = "macos"))]
pub(super) const OPENED_AS: rustix::fs::OFlags = rustix::fs::OFlags::PATH;

/// How a folder is opened to be judged and entered on a Mac: to read,
/// its kernel having no `O_PATH`. Its node runs as the person, so the
/// home a run that names no folder begins in is its own.
#[cfg(target_os = "macos")]
pub(super) const OPENED_AS: rustix::fs::OFlags = rustix::fs::OFlags::RDONLY;

/// Whether a folder is opened by its path alone ([`OPENED_AS`]), as
/// it is everywhere but on a Mac.
const BY_PATH_ALONE: bool = cfg!(not(target_os = "macos"));

/// What the node's account must be able to do of a folder for it to
/// open and be entered, as a refusal says it of the folder a run may
/// name instead: one opened to read must be read as well.
pub(super) const CAN: &str = if BY_PATH_ALONE {
    "enter"
} else {
    "enter and read"
};

/// `folder`, opened, and the path the opened folder has: what the run
/// enters and what it is judged by, one and the same. The opened
/// folder is asked whether the node's account, by the ids it acts
/// with, may enter it: the run's process enters it as that account,
/// before any launcher runs it as another.
pub(super) fn opened(folder: &Path) -> Result<(OwnedFd, PathBuf), Unjudged> {
    opened_asking(folder, |opened| {
        use rustix::fs::{Access, AtFlags};
        rustix::fs::accessat(opened, ".", Access::EXEC_OK, AtFlags::EACCESS)
    })
}

/// As [`opened`], where `ask` answers whether the node's account may
/// enter the opened folder: a fault of the asking is one no folder a
/// case can make brings about but the kernel's may-not.
pub(super) fn opened_asking(
    folder: &Path,
    ask: impl FnOnce(&OwnedFd) -> rustix::io::Result<()>,
) -> Result<(OwnedFd, PathBuf), Unjudged> {
    use rustix::fs::{Mode, OFlags};
    let flags = OPENED_AS | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let opened = rustix::fs::open(folder, flags, Mode::empty())
        .map_err(|fault| Unjudged::unopened(fault, BY_PATH_ALONE))?;
    ask(&opened).map_err(Unjudged::asked)?;
    let real = path_of(&opened).map_err(Unjudged::Shut)?;
    Ok((opened, real))
}

/// The path the kernel has for `opened`, an open folder.
#[cfg(target_os = "macos")]
pub(super) fn path_of(opened: &OwnedFd) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    let path = rustix::fs::getpath(opened)?;
    Ok(PathBuf::from(std::ffi::OsString::from_vec(
        path.into_bytes(),
    )))
}

/// The path the kernel has for `opened`, an open folder.
#[cfg(not(target_os = "macos"))]
pub(super) fn path_of(opened: &OwnedFd) -> io::Result<PathBuf> {
    use std::fs;
    use std::os::fd::AsRawFd;
    fs::read_link(format!("/proc/self/fd/{}", opened.as_raw_fd()))
}
