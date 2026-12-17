//! A Linux machine's reading of a folder on a disk that keeps no trees
//! a count could read, as ext4 keeps none: its names listed, and each
//! asked of by name through the folder held open, never past a link.
//! Nothing of a file is opened or read.

use super::opened::Folder;
use super::{Entry, Kind};
use rustix::fs::{AtFlags, FileType};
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

/// The entry `name` is, by what the kernel `said` of it, in a folder on
/// the filesystem `device`: none for a name gone since the folder
/// listed it, which holds nothing, where one that can't be asked of is
/// said as unread. A folder's names and what each holds are two asks
/// here, and a disk in use loses names between them.
fn entry(name: &OsStr, said: rustix::io::Result<rustix::fs::Stat>, device: u64) -> Option<Entry> {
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
        Err(Errno::NOENT) => return None,
        Err(error) => {
            entry.kind = Kind::Unread(error.raw_os_error());
            return Some(entry);
        }
    };
    entry.kind = match FileType::from_raw_mode(said.st_mode) {
        // What is mounted here from another filesystem holds none of
        // this one's bytes, and a folder so mounted is never opened:
        // an open would mount what waits to be, and would wait on a
        // mount whose server is gone as long as the mount does.
        FileType::Directory if said.st_dev == device => Kind::Folder,
        FileType::RegularFile if said.st_dev == device => Kind::File,
        _ => Kind::Other,
    };
    entry.id = said.st_ino;
    entry.links = u32::try_from(said.st_nlink).unwrap_or(u32::MAX);
    entry.allocated = u64::try_from(said.st_blocks)
        .unwrap_or(0)
        .saturating_mul(BLOCK);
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
        let said = rustix::fs::statat(&folder.fd, name, AtFlags::SYMLINK_NOFOLLOW);
        entries.extend(entry(
            OsStr::from_bytes(name.to_bytes()),
            said,
            folder.device,
        ));
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::{Kind, entry};
    use rustix::io::Errno;
    use std::ffi::OsStr;

    #[test]
    fn a_name_gone_since_its_folder_listed_it_is_no_entry() {
        let name = OsStr::new("gone");
        let kind = |said| entry(name, Err(said), 1).map(|entry| entry.kind);
        assert_eq!(
            (kind(Errno::NOENT), kind(Errno::ACCESS)),
            (None, Some(Kind::Unread(libc::EACCES))),
            "a name gone since is nothing, and one that can't be asked of is unread"
        );
    }

    #[test]
    fn a_folder_another_filesystem_is_mounted_on_is_none_to_open() {
        let said = rustix::fs::stat("/proc").unwrap();
        let kind = |device| entry(OsStr::new("proc"), Ok(said), device).map(|entry| entry.kind);
        assert_eq!(
            (kind(said.st_dev), kind(said.st_dev + 1)),
            (Some(Kind::Folder), Some(Kind::Other)),
            "a folder on the filesystem walked is one to walk, and one on another is passed by"
        );
    }
}
