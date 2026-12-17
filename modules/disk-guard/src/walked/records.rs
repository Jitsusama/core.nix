//! One answer of macOS's `getattrlistbulk`, read record by record: each
//! says which of the attributes asked for it holds, and holds those in
//! the order the kernel packs them, four bytes to a boundary. It is read
//! by what each record says it returned and never by what was asked, so
//! a filesystem that keeps no clones, and says nothing of them, reads as
//! one whose files share nothing. A record that ends before what it
//! says it returned, or is named by no plain name, fails its whole
//! answer, and an entry that doesn't say what a count needs of it is
//! one that couldn't be read: neither is ever a file that holds nothing.
//! A folder says besides whether it is kept elsewhere and whether
//! something is mounted on it, so a walk opens neither: listing the one
//! would fetch it, and opening the other could wait on a server that is
//! gone.
//!
//! Kept apart from the call that fills the buffer, which only a Mac can
//! make, so a case holds the reading on any machine.

use super::{Entry, Kind};
use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::OsStringExt;

/// The common attributes asked for: which attributes came back, the
/// name, what the entry is, its flags, its number and what reading it
/// failed with.
pub const COMMON: u32 = RETURNED | NAME | OBJTYPE | FLAGS | FILEID | ERROR;
/// A folder's own: whether something is mounted on it.
pub const FOLDERS: u32 = MOUNTED;
/// A file's own: how many names it has and the bytes it takes.
pub const FILE: u32 = LINKCOUNT | ALLOCSIZE;
/// The extended common ones, asked for in the fork group's place: what
/// the file holds alone, which clone it is of and how many copies
/// stand.
pub const EXTENDED: u32 = PRIVATESIZE | CLONEID | COPIES;

const RETURNED: u32 = 0x8000_0000;
const NAME: u32 = 0x1;
const OBJTYPE: u32 = 0x8;
const FLAGS: u32 = 0x0004_0000;
const FILEID: u32 = 0x0200_0000;
const ERROR: u32 = 0x2000_0000;
const LINKCOUNT: u32 = 0x1;
const ALLOCSIZE: u32 = 0x4;
const PRIVATESIZE: u32 = 0x8;
const CLONEID: u32 = 0x100;
const COPIES: u32 = 0x1000;
const MOUNTED: u32 = 0x4;

/// The flag of an entry whose content is kept elsewhere and fetched
/// when it is opened, as a cloud's folder not yet brought down is.
pub(super) const DATALESS: u32 = 0x4000_0000;
/// What a folder's mount status says: a filesystem is mounted on it,
/// or one would be at its first opening.
const MOUNT_POINT: u32 = 0x1;
const TRIGGER: u32 = 0x2;

/// What the kernel calls a regular file and a folder.
const REGULAR: u32 = 1;
const FOLDER: u32 = 2;

/// The error an entry is said to have failed with where its record
/// leaves out what a count needs of it: its kind or, for a file, its
/// number and the bytes it takes.
const UNSAID: i32 = libc::ENOTSUP;

/// A record that ends before what it says it holds, or names itself
/// from outside its own bytes or by no plain name.
struct Cut;

/// One record, read from its start.
struct Record<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Record<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let taken = self.bytes.get(self.at..self.at.checked_add(N)?)?;
        self.at += N;
        taken.try_into().ok()
    }

    fn word(&mut self) -> Option<u32> {
        self.take().map(u32::from_ne_bytes)
    }

    fn long(&mut self) -> Option<u64> {
        self.take().map(u64::from_ne_bytes)
    }

    /// A size, which the kernel counts signed: one below nought is
    /// none.
    fn size(&mut self) -> Option<u64> {
        let signed = self.take().map(i64::from_ne_bytes)?;
        Some(u64::try_from(signed).unwrap_or_default())
    }

    /// The name a reference at the record's place points to: so many
    /// bytes from the reference itself, up to their first nought. One
    /// that is empty, a dot or two, or holds a slash names no entry of
    /// its folder.
    fn name(&mut self) -> Option<OsString> {
        let from = self.at;
        let offset = self.take().map(i32::from_ne_bytes)?;
        let length = usize::try_from(self.word()?).ok()?;
        let start = from.checked_add(usize::try_from(offset).ok()?)?;
        let held = self.bytes.get(start..start.checked_add(length)?)?;
        let name = held.split(|byte| *byte == 0).next().unwrap_or_default();
        let plain = !matches!(name, b"" | b"." | b"..") && !name.contains(&b'/');
        plain.then(|| OsString::from_vec(name.to_vec()))
    }

    /// What `read` gives of an attribute: none where the record
    /// didn't return it, and the record cut where it says it did and
    /// ends before it.
    fn returned<T>(
        &mut self,
        returned: bool,
        read: fn(&mut Self) -> Option<T>,
    ) -> Result<Option<T>, Cut> {
        if returned {
            read(self).map(Some).ok_or(Cut)
        } else {
            Ok(None)
        }
    }

    fn entry(&mut self) -> Result<Entry, Cut> {
        let mut groups = [0_u32; 5];
        for group in &mut groups {
            *group = self.word().ok_or(Cut)?;
        }
        let [common, _volume, folder, file, extended] = groups;
        let has = |group: u32, attribute: u32| group & attribute != 0;
        let error = self.returned(has(common, ERROR), Self::word)?;
        // Asked of every entry, and what an entry is counted or opened
        // by.
        let name = self.returned(has(common, NAME), Self::name)?.ok_or(Cut)?;
        let kind = self.returned(has(common, OBJTYPE), Self::word)?;
        let flags = self.returned(has(common, FLAGS), Self::word)?;
        let id = self.returned(has(common, FILEID), Self::long)?;
        let mounts = self.returned(has(folder, MOUNTED), Self::word)?;
        let links = self.returned(has(file, LINKCOUNT), Self::word)?;
        let allocated = self.returned(has(file, ALLOCSIZE), Self::size)?;
        let private = self.returned(has(extended, PRIVATESIZE), Self::size)?;
        let clone = self.returned(has(extended, CLONEID), Self::long)?;
        let copies = self.returned(has(extended, COPIES), Self::word)?;
        let kind = match (error.filter(|error| *error != 0), kind) {
            (Some(error), _) => Kind::Unread(i32::try_from(error).unwrap_or(i32::MAX)),
            (None, Some(REGULAR)) if id.is_some() && allocated.is_some() => Kind::File,
            (None, Some(REGULAR) | None) => Kind::Unread(UNSAID),
            (None, Some(FOLDER)) if mounts.is_some_and(|said| said & MOUNT_POINT != 0) => {
                Kind::Mounted
            }
            // Kept elsewhere, or mounted at its first opening: neither
            // holds anything of this disk, and a listing would bring
            // the one down and mount the other.
            (None, Some(FOLDER))
                if flags.is_some_and(|flags| flags & DATALESS != 0)
                    || mounts.is_some_and(|said| said & TRIGGER != 0) =>
            {
                Kind::Other
            }
            (None, Some(FOLDER)) => Kind::Folder,
            (None, Some(_)) => Kind::Other,
        };
        Ok(Entry {
            name,
            kind,
            id: id.unwrap_or_default(),
            links: links.unwrap_or(1),
            allocated: allocated.unwrap_or_default(),
            private,
            // A file that is the one copy of its clone shares nothing
            // with a copy of it.
            clone: clone.filter(|_| copies.is_none_or(|copies| copies > 1)),
        })
    }
}

/// The `count` records `buffer` opens with, each an entry of the folder
/// asked of. One that runs past the buffer, ends before what it says
/// it returned, or names itself from outside its own bytes or by no
/// plain name, fails the whole answer.
pub fn read(buffer: &[u8], count: usize) -> io::Result<Vec<Entry>> {
    let cut = || io::Error::new(io::ErrorKind::InvalidData, "a record ran past its answer");
    let mut entries = Vec::with_capacity(count);
    let mut at = 0_usize;
    for _ in 0..count {
        let length = buffer
            .get(at..at.saturating_add(4))
            .and_then(|bytes| bytes.try_into().ok())
            .map(u32::from_ne_bytes)
            .and_then(|length| usize::try_from(length).ok())
            .filter(|length| *length >= 4)
            .ok_or_else(cut)?;
        let end = at.checked_add(length).ok_or_else(cut)?;
        let bytes = buffer.get(at..end).ok_or_else(cut)?;
        let mut record = Record { bytes, at: 4 };
        entries.push(record.entry().map_err(|Cut| cut())?);
        at = end;
    }
    Ok(entries)
}
