//! How the folder of a run asked from another machine is opened, and
//! what is asked of it once open, before it is judged.

use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

/// Why a folder asked for isn't judged, with what the kernel said.
pub(super) enum Unjudged {
    /// It didn't open, or once open the kernel named no path for it.
    Shut(io::Error),
    /// It opened, and the node's account may not enter it.
    Barred(io::Error),
}

/// How a folder is opened to be judged and entered: by its path alone,
/// which asks nothing of the folder itself. A worker machine's node
/// may enter its worker's home and may not read it, and judging reads
/// nothing in the folder; whether it may enter is asked once open.
#[cfg(not(target_os = "macos"))]
const OPENED_AS: rustix::fs::OFlags = rustix::fs::OFlags::PATH;

/// How a folder is opened to be judged and entered on a Mac: to read,
/// its kernel having no `O_PATH`. Its node runs as the person, so the
/// home a run that names no folder begins in is its own.
#[cfg(target_os = "macos")]
const OPENED_AS: rustix::fs::OFlags = rustix::fs::OFlags::RDONLY;

/// `folder`, opened, and the path the opened folder has: what the run
/// enters and what it is judged by, one and the same. The opened
/// folder is asked whether the node's account, by the ids it acts
/// with, may enter it: the run's process enters it as that account,
/// before any launcher runs it as another.
pub(super) fn opened(folder: &Path) -> Result<(OwnedFd, PathBuf), Unjudged> {
    use rustix::fs::{Access, AtFlags, Mode, OFlags};
    let flags = OPENED_AS | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let opened = rustix::fs::open(folder, flags, Mode::empty())
        .map_err(|error| Unjudged::Shut(error.into()))?;
    rustix::fs::accessat(&opened, ".", Access::EXEC_OK, AtFlags::EACCESS)
        .map_err(|error| Unjudged::Barred(error.into()))?;
    let real = path_of(&opened).map_err(Unjudged::Shut)?;
    Ok((opened, real))
}

/// The path the kernel has for `opened`, an open folder.
#[cfg(target_os = "macos")]
fn path_of(opened: &OwnedFd) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    let path = rustix::fs::getpath(opened)?;
    Ok(PathBuf::from(std::ffi::OsString::from_vec(
        path.into_bytes(),
    )))
}

/// The path the kernel has for `opened`, an open folder.
#[cfg(not(target_os = "macos"))]
fn path_of(opened: &OwnedFd) -> io::Result<PathBuf> {
    use std::fs;
    use std::os::fd::AsRawFd;
    fs::read_link(format!("/proc/self/fd/{}", opened.as_raw_fd()))
}
