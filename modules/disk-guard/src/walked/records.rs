//! One answer of macOS's `getattrlistbulk`, read record by record: each
//! says which of the attributes asked for it holds, and holds those in
//! the order the kernel packs them, four bytes to a boundary. It is read
//! by what each record says it returned and never by what was asked, so
//! a filesystem that keeps no clones, and says nothing of them, reads as
//! one whose files share nothing.
//!
//! Kept apart from the call that fills the buffer, which only a Mac can
//! make, so a case holds the reading on any machine.

use super::{Entry, Kind};
use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::OsStringExt;

/// The common attributes asked for: which attributes came back, the
/// name, what the entry is, its number and what reading it failed with.
pub const COMMON: u32 = RETURNED | NAME | OBJTYPE | FILEID | ERROR;
/// A file's own: how many names it has and the bytes it takes.
pub const FILE: u32 = LINKCOUNT | ALLOCSIZE;
/// The extended common ones, asked for in the fork group's place: what
/// the file holds alone, which clone it is of and how many copies
/// stand.
pub const EXTENDED: u32 = PRIVATESIZE | CLONEID | COPIES;

const RETURNED: u32 = 0x8000_0000;
const NAME: u32 = 0x1;
const OBJTYPE: u32 = 0x8;
const FILEID: u32 = 0x0200_0000;
const ERROR: u32 = 0x2000_0000;
const LINKCOUNT: u32 = 0x1;
const ALLOCSIZE: u32 = 0x4;
const PRIVATESIZE: u32 = 0x8;
const CLONEID: u32 = 0x100;
const COPIES: u32 = 0x1000;

/// What the kernel calls a regular file and a folder.
const REGULAR: u32 = 1;
const FOLDER: u32 = 2;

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
    /// bytes from the reference itself, up to their first nought.
    fn name(&mut self) -> Option<OsString> {
        let from = self.at;
        let offset = self.take().map(i32::from_ne_bytes)?;
        let length = usize::try_from(self.word()?).ok()?;
        let start = from.checked_add(usize::try_from(offset).ok()?)?;
        let held = self.bytes.get(start..start.checked_add(length)?)?;
        let name = held.split(|byte| *byte == 0).next().unwrap_or_default();
        Some(OsString::from_vec(name.to_vec()))
    }

    fn entry(&mut self) -> Option<Entry> {
        let [common, _volume, _folder, file, extended] =
            [(); 5].map(|()| self.word().unwrap_or_default());
        let has = |group: u32, attribute: u32| group & attribute != 0;
        let error = has(common, ERROR).then(|| self.word()).flatten();
        let name = if has(common, NAME) {
            self.name()?
        } else {
            OsString::new()
        };
        let kind = has(common, OBJTYPE).then(|| self.word()).flatten();
        let id = has(common, FILEID).then(|| self.long()).flatten();
        let links = has(file, LINKCOUNT).then(|| self.word()).flatten();
        let allocated = has(file, ALLOCSIZE).then(|| self.size()).flatten();
        let private = has(extended, PRIVATESIZE).then(|| self.size()).flatten();
        let clone = has(extended, CLONEID).then(|| self.long()).flatten();
        let copies = has(extended, COPIES).then(|| self.word()).flatten();
        let kind = match (error.filter(|error| *error != 0), kind) {
            (Some(error), _) => Kind::Unread(i32::try_from(error).unwrap_or(i32::MAX)),
            (None, Some(REGULAR)) => Kind::File,
            (None, Some(FOLDER)) => Kind::Folder,
            (None, _) => Kind::Other,
        };
        Some(Entry {
            name,
            kind,
            id: id.unwrap_or_default(),
            links: links.unwrap_or(1),
            allocated: allocated.unwrap_or_default(),
            private,
            // A file that is the one copy of its clone shares nothing.
            clone: clone.filter(|_| copies.is_none_or(|copies| copies > 1)),
        })
    }
}

/// The `count` records `buffer` opens with, each an entry of the folder
/// asked of. One that runs past the buffer, or names itself from
/// outside its own bytes, fails the whole answer.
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
        entries.push(record.entry().ok_or_else(cut)?);
        at = end;
    }
    Ok(entries)
}
