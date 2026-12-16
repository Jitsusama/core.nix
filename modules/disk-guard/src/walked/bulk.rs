//! A Mac's folders, read with `getattrlistbulk`: one call answers for
//! many entries of a folder at once, with what each file takes of the
//! disk, what of that it holds alone and which clone it is a copy of,
//! which no stat says. Nothing of a file is opened or read.

use super::{Entry, Folders, Walked, records};
use crate::accounting::Counted;
use crate::config::Class;
use rustix::fs::{Mode, OFlags};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io;
use std::os::fd::{AsRawFd, OwnedFd};
use std::path::{Component, Path};
use std::ptr;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// A Mac's folders.
struct Bulk;

/// One held open, and the filesystem it is on.
struct Folder {
    fd: OwnedFd,
    device: u64,
}

/// A folder is opened to be listed, and never through a link: whoever
/// owns a folder on the way could aim one anywhere.
const LISTED: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// The room one answer is given: a few hundred entries' worth.
const ROOM: usize = 64 * 1024;

fn held(fd: OwnedFd) -> io::Result<Folder> {
    let device = u64::from(rustix::fs::fstat(&fd)?.st_dev.cast_unsigned());
    Ok(Folder { fd, device })
}

impl Folders for Bulk {
    type Folder = Folder;

    fn root(&self, path: &Path) -> io::Result<Folder> {
        // A folder at a time from the top, so that no link on the way
        // is followed either.
        let mut at = rustix::fs::open("/", LISTED, Mode::empty())?;
        for part in path.components() {
            if let Component::Normal(name) = part {
                at = rustix::fs::openat(&at, name, LISTED, Mode::empty())?;
            }
        }
        held(at)
    }

    fn open(&self, parent: &Folder, name: &OsStr) -> io::Result<Folder> {
        held(rustix::fs::openat(&parent.fd, name, LISTED, Mode::empty())?)
    }

    fn device(&self, folder: &Folder) -> u64 {
        folder.device
    }

    fn list(&self, folder: &Folder) -> io::Result<Vec<Entry>> {
        let mut asked = libc::attrlist {
            bitmapcount: libc::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: records::COMMON,
            volattr: 0,
            dirattr: 0,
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
        }
    }
}

/// Counts the disk `path` is on by walking each of `declared`'s roots
/// that lie on it, as `who`: none where `stop` said to stop before the
/// walk's end. A class with no root on this disk is another disk's.
pub fn disk(
    path: &Path,
    declared: &BTreeMap<String, Class>,
    who: &str,
    stop: &dyn Fn() -> bool,
) -> io::Result<Option<Counted>> {
    let began = Instant::now();
    let disk = crate::pool::pool(path)?;
    // A root whose disk can't be said is walked, and says there why it
    // can't be read.
    let elsewhere = |root: &Path| crate::pool::pool(root).is_ok_and(|on| on != disk);
    let here: BTreeMap<String, Class> = declared
        .iter()
        .map(|(name, class)| {
            let mut class = class.clone();
            class.roots.retain(|root| !elsewhere(root));
            (name.clone(), class)
        })
        .filter(|(name, class)| !class.roots.is_empty() || declared[name].roots.is_empty())
        .collect();
    let Some(Walked {
        classes,
        notes,
        files,
        roots,
        read,
    }) = super::count(&Bulk, &here, who, stop)
    else {
        return Ok(None);
    };
    Ok(Some(Counted {
        disk,
        at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |since| since.as_secs_f64()),
        classes,
        between: 0,
        unread: None,
        runs: files,
        subvolumes: roots,
        read,
        seconds: began.elapsed().as_secs_f64(),
        disk_read: None,
        kept_bytes: 0,
        notes,
    }))
}
