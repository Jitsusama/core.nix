//! A Linux machine's reading of a folder on a disk that keeps no trees
//! a count could read, as ext4 keeps none: its names listed, and each
//! asked of by name through the folder held open, never past a link.
//! Nothing of a file is opened or read.

use super::opened::Folder;
use super::{Entry, Kind};
use rustix::fs::{AtFlags, FileType, Statx, StatxFlags};
use rustix::io::Errno;
use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt;

/// What an open failed with, as the kernel says it.
pub(super) fn told(error: rustix::io::Errno) -> io::Error {
    error.into()
}

/// What a walk says of its figures here. No stat says which files
/// share bytes, so nothing is laid once but a file's own names.
pub(super) const SAYS: &str = "each class holds what a walk of its roots met, a file of \
                               several names counted at the first: where the filesystem \
                               lets two files share bytes, as ext4 doesn't, they are \
                               counted in each, and what deleting a class would give \
                               back isn't said";

/// The filesystem a folder is on, by what the kernel said of it.
pub(super) fn device(said: &rustix::fs::Stat) -> u64 {
    said.st_dev
}

/// What the kernel counts a file's blocks in, whatever its filesystem's
/// own are.
const BLOCK: u64 = 512;

/// How a name is asked of: never through a link, mounting nothing
/// that waits there to be mounted, and of what the kernel has in
/// hand, so that a name another filesystem is mounted on, or would be
/// at its first opening, is answered without asking that filesystem's
/// server, which may be gone. `fstatat` mounts no such folder and
/// `statx` does unless told not to: asked without that, each night's
/// walk mounted every such folder its roots hold, and waited on each
/// whose server was gone. A disk of the machine's own answers the
/// same either way.
const ASKED: AtFlags = AtFlags::SYMLINK_NOFOLLOW
    .union(AtFlags::NO_AUTOMOUNT)
    .union(AtFlags::STATX_DONT_SYNC);

/// What is asked of a name: its kind, its number, how many names it
/// has and the blocks it holds.
const WANTED: StatxFlags = StatxFlags::TYPE
    .union(StatxFlags::INO)
    .union(StatxFlags::NLINK)
    .union(StatxFlags::BLOCKS);

/// The filesystem what the kernel `said` of a name is on, as a
/// folder's own is numbered.
fn on(said: &Statx) -> u64 {
    rustix::fs::makedev(said.stx_dev_major, said.stx_dev_minor)
}

/// The entry `name` is, by what the kernel `said` of it, in a folder on
/// the filesystem `device`: none for a name gone since the folder
/// listed it, which holds nothing, where one that can't be asked of is
/// said as unread. A folder's names and what each holds are two asks
/// here, and a disk in use loses names between them.
fn entry(name: &OsStr, said: &rustix::io::Result<Statx>, device: u64) -> Option<Entry> {
    let mut entry = Entry {
        name: name.to_owned(),
        kind: Kind::Other,
        id: 0,
        links: 1,
        allocated: 0,
        private: None,
        clone: None,
    };
    let said = match said {
        Ok(said) => said,
        // Met not at all, so a walk's note of the folders gone since
        // they were listed counts none of these: it says the least.
        Err(Errno::NOENT) => return None,
        Err(error) => {
            entry.kind = Kind::Unread(error.raw_os_error());
            return Some(entry);
        }
    };
    entry.kind = match FileType::from_raw_mode(said.stx_mode.into()) {
        // What is mounted here from another filesystem holds none of
        // this one's bytes, and a folder so mounted is never opened:
        // an open would mount what waits to be, and would wait on a
        // mount whose server is gone as long as the mount does.
        FileType::Directory if on(said) == device => Kind::Folder,
        FileType::RegularFile if on(said) == device => Kind::File,
        _ => Kind::Other,
    };
    entry.id = said.stx_ino;
    entry.links = said.stx_nlink;
    entry.allocated = said.stx_blocks.saturating_mul(BLOCK);
    Some(entry)
}

/// Every entry of `folder`, where it holds no more than `room`.
pub(super) fn list(folder: &Folder, room: usize) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for listed in rustix::fs::Dir::read_from(&folder.fd)? {
        let listed = listed?;
        let name = listed.file_name();
        if matches!(name.to_bytes(), b"." | b"..") {
            continue;
        }
        if entries.len() >= room {
            return Err(super::wide(room));
        }
        let said = rustix::fs::statx(&folder.fd, name, ASKED, WANTED);
        entries.extend(entry(
            OsStr::from_bytes(name.to_bytes()),
            &said,
            folder.device,
        ));
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::{ASKED, Kind, WANTED, entry, on};
    use rustix::io::Errno;
    use std::ffi::OsStr;

    #[test]
    fn a_name_gone_since_its_folder_listed_it_is_no_entry() {
        let name = OsStr::new("gone");
        let kind = |said| entry(name, &Err(said), 1).map(|entry| entry.kind);
        assert_eq!(
            (kind(Errno::NOENT), kind(Errno::ACCESS)),
            (None, Some(Kind::Unread(libc::EACCES))),
            "a name gone since is nothing, and one that can't be asked of is unread"
        );
    }

    #[test]
    fn a_folder_another_filesystem_is_mounted_on_is_none_to_open() {
        let said = rustix::fs::statx(rustix::fs::CWD, "/proc", ASKED, WANTED).unwrap();
        let kind = |device| entry(OsStr::new("proc"), &Ok(said), device).map(|entry| entry.kind);
        let folder = rustix::fs::stat("/proc").unwrap().st_dev;
        assert_eq!(
            on(&said),
            folder,
            "a name's filesystem isn't numbered as a folder's own is"
        );
        assert_eq!(
            (kind(folder), kind(folder + 1)),
            (Some(Kind::Folder), Some(Kind::Other)),
            "a folder on the filesystem walked is one to walk, and one on another is passed by"
        );
    }
}
