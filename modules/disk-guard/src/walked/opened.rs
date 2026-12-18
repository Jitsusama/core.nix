//! This machine's own folders, opened a folder at a time and never
//! through a link, and the count of a disk that walks them. What a
//! folder holds is read as the machine's kind reads it: a Mac's in
//! `bulk`, a Linux machine's in `stat`.

#[cfg(target_os = "macos")]
use super::bulk as reader;
#[cfg(target_os = "linux")]
use super::stat as reader;
use super::{Entry, Folders, Walked};
use crate::accounting::Counted;
use crate::config::Class;
use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io;
use std::os::fd::OwnedFd;
use std::path::{Component, Path};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// This machine's folders.
struct Here;

/// One held open, the filesystem it is on and its number there.
pub(super) struct Folder {
    pub(super) fd: OwnedFd,
    pub(super) device: u64,
    id: u64,
}

/// A folder is opened to be listed, and never through a link: whoever
/// owns a folder on the way could aim one anywhere.
const LISTED: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

fn held(fd: OwnedFd) -> io::Result<Folder> {
    let said = rustix::fs::fstat(&fd)?;
    #[cfg(target_os = "macos")]
    reader::here(&said)?;
    Ok(Folder {
        fd,
        device: reader::device(&said),
        id: said.st_ino,
    })
}

/// What opening `name` in `within` as a folder failed with: for a link
/// a kernel may say only that it is no folder, as it says of a file, so
/// a link is asked after and said as one.
fn unopened(within: &OwnedFd, name: &OsStr, error: rustix::io::Errno) -> io::Error {
    let found = rustix::fs::statat(within, name, AtFlags::SYMLINK_NOFOLLOW);
    let linked =
        found.is_ok_and(|found| FileType::from_raw_mode(found.st_mode) == FileType::Symlink);
    if linked {
        io::Error::from_raw_os_error(libc::ELOOP)
    } else {
        reader::told(error)
    }
}

impl Folders for Here {
    type Folder = Folder;

    fn root(&self, path: &Path) -> io::Result<Folder> {
        crate::pool::unserved(path)?;
        // A folder at a time from the top, so that no link on the way
        // is followed either.
        let mut at = rustix::fs::open("/", LISTED, Mode::empty())?;
        for part in path.components() {
            if let Component::Normal(name) = part {
                at = rustix::fs::openat(&at, name, LISTED, Mode::empty())
                    .map_err(|error| unopened(&at, name, error))?;
            }
        }
        held(at)
    }

    fn open(&self, parent: &Folder, name: &OsStr) -> io::Result<Folder> {
        held(rustix::fs::openat(&parent.fd, name, LISTED, Mode::empty()).map_err(reader::told)?)
    }

    fn device(&self, folder: &Folder) -> u64 {
        folder.device
    }

    fn id(&self, folder: &Folder) -> u64 {
        folder.id
    }

    fn disk(&self, folder: &Folder) -> io::Result<u64> {
        crate::pool::pool_held(&folder.fd)
    }

    fn list(&self, folder: &Folder, room: usize) -> io::Result<Vec<Entry>> {
        reader::list(folder, room)
    }

    #[cfg(target_os = "macos")]
    fn mounted(&self, parent: &Folder, name: &OsStr) -> io::Result<Option<u64>> {
        reader::mounted(parent, name)
    }

    fn says(&self) -> &'static str {
        reader::SAYS
    }
}

/// Counts the disk the open folder `on` is on, which `path` named, by
/// walking each of `declared`'s roots that lie on it, as `who`, laying
/// the swap files the kernel lists (`swaps`) to none: none where `stop`
/// said to stop before the walk's end, and where `ended` says the
/// count was told to end, what it had read until then, said as not
/// whole with what went unread (`super::until`). The disk is held for the walk
/// beneath the `state` folder, as a count of a disk's trees holds its
/// own, so two counts of one disk never walk it together and the
/// second is answered that one is under way. The disk is the handle's, so
/// whoever asked what kind of disk that is asked of the one walked,
/// whatever `path` has come to name since. A class with no root on
/// this disk is another disk's, and a disk no class has a root on isn't
/// counted: a walk of nothing learns nothing, and kept it would read as
/// a count made. On a Mac the thread that asks is left fetching
/// nothing for good, since a walk reads what it meets by name: a count
/// is asked from a thread that does nothing else after.
pub fn disk(
    on: &OwnedFd,
    path: &Path,
    declared: &BTreeMap<String, Class>,
    swaps: &[std::path::PathBuf],
    state: &Path,
    who: &str,
    (stop, ended): (&dyn Fn() -> bool, &dyn Fn() -> bool),
) -> io::Result<Option<Counted>> {
    let began = Instant::now();
    #[cfg(target_os = "macos")]
    crate::macos::fetching::never()?;
    let disk = crate::pool::pool_held(on)?;
    // Held until this returns.
    let _held = crate::counting::alone(&state.join("account"), disk)?;
    let folders = super::Until::told(&Here, ended);
    let Some(Walked {
        classes,
        mut notes,
        files,
        roots,
        read,
        whole,
    }) = super::count(&folders, declared, swaps, disk, who, stop)
    else {
        return Ok(None);
    };
    // Said before what went unread, which it is the reason of.
    let ended = folders.ended();
    if ended {
        notes.insert(notes.len().min(1), super::ENDED.to_owned());
    }
    if roots == 0 {
        let said = format!(
            "no class declares a root on the disk {} is on, so a walk has nothing to count",
            path.display()
        );
        return Err(io::Error::new(io::ErrorKind::Unsupported, said));
    }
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
        walked_of: Some(topmost(path, disk)),
        whole,
        ended,
    }))
}

/// The topmost folder above `path` that is on `disk` with every
/// folder between them, or `path` where none is: what a walk's count
/// names its disk by. An account read as anyone finds the disk again
/// only through a path it can reach, and a root may lie in a folder
/// that only its owner opens.
fn topmost(path: &Path, disk: u64) -> std::path::PathBuf {
    let here = |above: &&Path| crate::pool::placed(above).is_ok_and(|on| on == Some(disk));
    let above = path.ancestors().skip(1).take_while(here).last();
    above.unwrap_or(path).to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::{Folders, Here};

    #[test]
    fn this_machine_s_folders_are_listed_only_in_the_room_given() {
        let dir = tempfile::tempdir().unwrap();
        let path = std::fs::canonicalize(dir.path()).unwrap();
        for name in ["a", "b", "c"] {
            std::fs::write(path.join(name), b"").unwrap();
        }
        let listed = |room| {
            let folder = Here.root(&path).unwrap();
            let listed = Here.list(&folder, room);
            listed
                .map(|entries| entries.len())
                .map_err(|wide| wide.to_string())
        };
        let wide = "it holds more entries than the 2 a walk had room left to list at once";
        assert_eq!(
            (listed(2), listed(3)),
            (Err(wide.to_owned()), Ok(3)),
            "a folder of three wasn't refused a listing in room for two with the room \
             said, or wasn't listed whole in room for three"
        );
    }

    // Only a Mac's kernel says which folder its listing calls mounted
    // on, so the reading is held on mounts every Mac has: its devices'
    // filesystem on `/dev`, a disk of its own, and its data volume, on
    // the root's disk. The data volume's folder is named in another
    // case than the disk's where the filesystem tells none apart,
    // since a mount is looked for by the kernel's spelling of it.
    #[cfg(target_os = "macos")]
    #[test]
    fn this_mac_s_listing_says_which_folder_is_mounted_on() {
        use crate::walked::Kind;
        use std::path::Path;
        let root = Here.root(Path::new("/")).unwrap();
        let listed = Here.list(&root, 4096).unwrap();
        let kind = |name: &str| {
            let named = listed.iter().find(|entry| entry.name == name);
            named.map(|entry| entry.kind)
        };
        let volumes = Here.root(Path::new("/SYSTEM/VOLUMES"));
        let volumes = volumes.or_else(|_| Here.root(Path::new("/System/Volumes")));
        let dir = tempfile::tempdir().unwrap();
        let path = std::fs::canonicalize(dir.path()).unwrap();
        std::fs::create_dir(path.join("plain")).unwrap();
        let unmounted = Here.root(&path).unwrap();
        assert_eq!(
            (
                (kind("dev"), kind("usr")),
                Here.mounted(&root, "dev".as_ref()).ok(),
                Here.mounted(&volumes.unwrap(), "Data".as_ref()).ok(),
                Here.mounted(&unmounted, "plain".as_ref()).is_err(),
            ),
            (
                (Some(Kind::Mounted), Some(Kind::Folder)),
                Some(None),
                Some(Some(Here.disk(&root).unwrap())),
                true,
            ),
            "the root's listing didn't say its devices' folder mounted on, or said it of \
             a plain folder; or the kernel's mounts weren't read as naming a disk of \
             its own there, or the root's own disk at the data volume; or a mount was \
             named on a folder nothing is mounted on"
        );
    }
}
