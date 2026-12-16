//! What tells one written ledger's file from another without reading it.

use std::fs;
use std::os::unix::fs::MetadataExt as _;

/// What tells one written whole of a ledger from another without
/// reading it: the file's inode, size and change time. What moved of
/// a ledger since is added to a file beside it, told by that file's
/// inode and length ([`super::since`]). Every whole is written to a
/// new file and renamed into place, by this process or any other, so a
/// write gives the path an inode it didn't have just before. Only a
/// filesystem that hands a freed inode straight back, such as ext4, could
/// show two writes as one: another process writing the ledger twice
/// within the tick of the clock it was last read or kept in, the second
/// given back the inode the first freed and of the length read. This
/// process keeps what it writes itself as read, so its own writes never
/// count among the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stamp {
    device: u64,
    inode: u64,
    len: u64,
    changed: (i64, i64),
}

impl Stamp {
    pub(super) fn of(metadata: &fs::Metadata) -> Self {
        Self {
            device: metadata.dev(),
            inode: metadata.ino(),
            len: metadata.len(),
            changed: (metadata.ctime(), metadata.ctime_nsec()),
        }
    }
}
