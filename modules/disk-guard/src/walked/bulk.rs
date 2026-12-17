//! A Mac's reading of a folder, with `getattrlistbulk`: one call
//! answers for many entries of a folder at once, with what each file
//! takes of the disk, what of that it holds alone and which clone it is
//! a copy of, which no stat says. Nothing of a file is opened or read,
//! and a folder says in the same answer whether it is kept elsewhere or
//! mounted on, so neither is opened to learn it.

use super::opened::Folder;
use super::{Entry, records};
use std::ffi::OsStr;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

/// What a walk says of its figures here.
pub(super) const SAYS: &str = super::ONCE;

/// The filesystem a folder is on, by what the kernel said of it.
pub(super) fn device(said: &rustix::fs::Stat) -> u64 {
    u64::from(said.st_dev.cast_unsigned())
}

/// The disk what is mounted on `name` in `folder` shares its room
/// with, by the mounts the kernel lists. The kernel names a mount by
/// its own spelling of the path, so the folder's is asked of the
/// kernel too: a root declared in another case than the disk's, or by
/// another of a volume's names, is spelled as it was declared.
pub(super) fn mounted(folder: &Folder, name: &OsStr) -> io::Result<Option<u64>> {
    let within = rustix::fs::getpath(&folder.fd)?;
    let within = Path::new(OsStr::from_bytes(within.as_bytes()));
    crate::pool::container_mounted(&within.join(name))
}

/// The room one answer is given: a few hundred entries' worth.
const ROOM: usize = 64 * 1024;

/// Every entry of `folder`, where it holds no more than `room`: asked
/// after each answer, so a few hundred past it are read at the most.
pub(super) fn list(folder: &Folder, room: usize) -> io::Result<Vec<Entry>> {
    let mut asked = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: records::COMMON,
        volattr: 0,
        dirattr: records::FOLDERS,
        fileattr: records::FILE,
        forkattr: records::EXTENDED,
    };
    let mut answer = vec![0_u8; ROOM];
    let mut entries = Vec::new();
    loop {
        // SAFETY: the kernel reads the list asked for, which lives
        // past the call, and writes at most the buffer's length
        // into the buffer.
        let count = unsafe {
            libc::getattrlistbulk(
                folder.fd.as_raw_fd(),
                ptr::from_mut(&mut asked).cast(),
                answer.as_mut_ptr().cast(),
                answer.len(),
                u64::from(libc::FSOPT_ATTR_CMN_EXTENDED),
            )
        };
        match usize::try_from(count) {
            Err(_) => return Err(io::Error::last_os_error()),
            Ok(0) => return Ok(entries),
            Ok(count) => entries.extend(records::read(&answer, count)?),
        }
        if entries.len() > room {
            return Err(super::wide(room));
        }
    }
}
