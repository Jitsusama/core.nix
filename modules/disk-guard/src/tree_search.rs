//! What a Btrfs tree search gives of a filesystem's own trees: every item
//! of one tree in the order of its keys, which is how the account counts
//! a disk without opening a file or listing a folder. A subvolume's tree
//! holds each file's names, with the folder each lies in, and the runs of
//! the disk its parts are kept in; the tree of roots holds each
//! subvolume, the folder it lies in and the transaction that last
//! changed it. Searching asks for root, so the machine's guard does it.
//!
//! The items read here are parsed from the bytes the kernel returns: a
//! header in the machine's own order, then the item as the disk keeps it,
//! little-endian. The searches themselves are proved by the VM test; the
//! parsing by buffers built as the kernel builds them.

use crate::runs::Part;
use std::ffi::OsString;

/// What a count takes of the commit it asked for before its stamp: a
/// disk the kernel has made read-only refuses one and has nothing
/// pending, so its stamp can't move under the count and that is as a
/// commit made; any other failure is said as the commit's, since it
/// ends the count.
///
/// # Errors
///
/// When the commit failed otherwise.
pub fn commit_ended(done: std::io::Result<()>) -> std::io::Result<()> {
    match done {
        Err(error) if error.raw_os_error() == Some(libc::EROFS) => Ok(()),
        Err(error) => Err(std::io::Error::other(format!(
            "committing the disk's trees before it is counted: {error}"
        ))),
        Ok(()) => Ok(()),
    }
}

/// What a count does about a commit not back in its second, or one not
/// asked at all, since an earlier commit the guard asked for is still
/// out, on whichever disk.
///
/// Where the count is `idle`, at idle priority as the guard's by night
/// is, it is left: `sync` commits in its caller's own time, and every
/// writer on the disk would wait behind a commit whose thread the
/// machine's load keeps from the processor. The count goes on, and
/// stands down if a stamp lands under it. A commit left so waits in
/// the kernel, where nothing ends its thread: a guard told to stop
/// meanwhile is held until it lands, within the disk's commit interval
/// (`crate::linux`), since only the sync this leaves out would free it.
///
/// A count asked by hand, at its caller's priority, has `sync` commit
/// then, which writes files' data out too and frees the one waiting.
///
/// # Errors
///
/// When `sync` was asked and failed.
pub fn late_commit(idle: bool, sync: impl FnOnce() -> std::io::Result<()>) -> std::io::Result<()> {
    if idle {
        return Ok(());
    }
    sync()
}

/// A name of a file in a folder: the key's offset is the folder.
pub const INODE_REF: u32 = 12;
/// A name that didn't fit beside the others: the folder is in the item.
pub const INODE_EXTREF: u32 = 13;
/// A part of a file, and the run of the disk it's kept in.
pub const EXTENT_DATA: u32 = 108;
/// A tree's root: in the tree of roots, one for each subvolume.
pub const ROOT_ITEM: u32 = 132;
/// Where a subvolume lies: the key's offset is the subvolume it lies in.
pub const ROOT_BACKREF: u32 = 144;

/// The tree of roots.
pub const ROOTS: u64 = 1;
/// The filesystem's first subvolume, which every other lies in.
pub const FIRST: u64 = 5;
/// The first id a subvolume made later is given, and the inode of every
/// subvolume's top folder.
pub const TOP: u64 = 256;
/// The last id a subvolume may have; the ids past it are Btrfs's own.
const LAST: u64 = u64::MAX - 256;
/// The tree the kernel moves the disk's runs through: a balance, or any
/// other relocation of a block of the disk, makes a file in it before
/// it moves a run.
pub const MOVES: u64 = u64::MAX - 8;

/// A search result's header: transid, objectid and offset, each a u64,
/// then the item's type and length, each a u32.
const HEADER: usize = 32;

/// An item's key: trees keep their items in the order of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub objectid: u64,
    pub kind: u32,
    pub offset: u64,
}

impl Key {
    /// The first key any tree could hold.
    pub const LEAST: Key = Key {
        objectid: 0,
        kind: 0,
        offset: 0,
    };
    /// The last key any tree could hold.
    pub const MOST: Key = Key {
        objectid: u64::MAX,
        kind: 255,
        offset: u64::MAX,
    };

    /// The key straight after this one, or none after the last. An item's
    /// type is a byte on the disk, so it carries at 255.
    #[must_use]
    pub fn next(self) -> Option<Key> {
        if let Some(offset) = self.offset.checked_add(1) {
            return Some(Key { offset, ..self });
        }
        if self.kind < Key::MOST.kind {
            return Some(Key {
                kind: self.kind + 1,
                offset: 0,
                ..self
            });
        }
        Some(Key {
            objectid: self.objectid.checked_add(1)?,
            kind: 0,
            offset: 0,
        })
    }
}

/// One item a search gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item<'a> {
    pub key: Key,
    pub body: &'a [u8],
}

/// A little-endian u64 at `at` of `bytes`, or none where they end first.
fn le64(bytes: &[u8], at: usize) -> Option<u64> {
    let found = bytes.get(at..at.checked_add(8)?)?;
    Some(u64::from_le_bytes(found.try_into().ok()?))
}

/// A little-endian u16 at `at` of `bytes`, as a length.
fn le16(bytes: &[u8], at: usize) -> Option<usize> {
    let found = bytes.get(at..at.checked_add(2)?)?;
    Some(usize::from(u16::from_le_bytes(found.try_into().ok()?)))
}

/// The items in a search's result buffer, which holds `count` of them. A
/// buffer cut short ends the list where it's cut.
#[must_use]
pub fn items(buffer: &[u8], count: u32) -> Vec<Item<'_>> {
    let native = |at: usize| -> Option<u64> {
        let found = buffer.get(at..at.checked_add(8)?)?;
        Some(u64::from_ne_bytes(found.try_into().ok()?))
    };
    let native32 = |at: usize| -> Option<u32> {
        let found = buffer.get(at..at.checked_add(4)?)?;
        Some(u32::from_ne_bytes(found.try_into().ok()?))
    };
    let mut found = Vec::new();
    let mut at = 0usize;
    for _ in 0..count {
        let (Some(objectid), Some(offset), Some(kind), Some(length)) = (
            native(at + 8),
            native(at + 16),
            native32(at + 24),
            native32(at + 28),
        ) else {
            break;
        };
        let start = at + HEADER;
        let Some(body) = buffer.get(start..start.saturating_add(length as usize)) else {
            break;
        };
        let key = Key {
            objectid,
            kind,
            offset,
        };
        found.push(Item { key, body });
        at = start + body.len();
    }
    found
}

impl Item<'_> {
    /// The run of the disk a part of a file is kept in, as where it
    /// starts and how long it is on the disk, whatever the part reads of
    /// it: the whole run is held while any part names it. None for data
    /// kept in the tree itself, a hole, or any other item.
    #[must_use]
    pub fn run(&self) -> Option<(u64, u64)> {
        /// An item's kind, at this byte of it: 0 is data kept inline.
        const KIND_AT: usize = 20;
        if self.key.kind != EXTENT_DATA || *self.body.get(KIND_AT)? == 0 {
            return None;
        }
        let (at, bytes) = (le64(self.body, 21)?, le64(self.body, 29)?);
        (at != 0).then_some((at, bytes))
    }

    /// What this part of a file reads of its run, where that is less
    /// than all of it: a part of a file rewritten leaves the rest of its
    /// run read and the whole of it held. None where it reads the whole
    /// run, or the item says a length this guard keeps no number for,
    /// which no run a file is written in has.
    #[must_use]
    pub fn part(&self) -> Option<Part> {
        /// How an item's run is kept, at this byte of it: 0 is as it
        /// was written, anything else compressed.
        const KEPT_AS_AT: usize = 16;
        let (read, from, bytes) = (
            le64(self.body, 8)?,
            le64(self.body, 37)?,
            le64(self.body, 45)?,
        );
        // A run kept as written is as long read as it is kept, so its
        // length on the disk is taken whatever the item says it reads
        // as. One that says it shorter would have a file that reads
        // only its start read it whole, and what it keeps past that
        // go uncounted; one that says it longer would have a run read
        // whole told as read in part.
        let of = if *self.body.get(KEPT_AS_AT)? == 0 {
            le64(self.body, 29)?
        } else {
            read
        };
        if from == 0 && bytes >= of {
            return None;
        }
        Some(Part {
            from: u32::try_from(from).ok()?,
            bytes: u32::try_from(bytes).ok()?,
            of: u32::try_from(of).ok()?,
        })
    }

    /// The folder a name of this item's file lies in, and the name: the
    /// first where the item holds several. None for any other item.
    #[must_use]
    pub fn named(&self) -> Option<(u64, OsString)> {
        use std::os::unix::ffi::OsStringExt;
        let (folder, length_at) = match self.key.kind {
            INODE_REF => (self.key.offset, 8),
            INODE_EXTREF => (le64(self.body, 0)?, 16),
            _ => return None,
        };
        let length = le16(self.body, length_at)?;
        let name = self.body.get(length_at + 2..length_at + 2 + length)?;
        Some((folder, OsString::from_vec(name.to_vec())))
    }

    /// The subvolume this item is the root of, where it is one that
    /// still stands: one being deleted has no references left.
    #[must_use]
    pub fn root(&self) -> Option<Root> {
        let id = self.key.objectid;
        let subvolume = id == FIRST || (TOP..=LAST).contains(&id);
        if self.key.kind != ROOT_ITEM || !subvolume {
            return None;
        }
        let references = self.body.get(216..220)?;
        if u32::from_le_bytes(references.try_into().ok()?) == 0 {
            return None;
        }
        Some(Root {
            id,
            generation: le64(self.body, 160)?,
            at: le64(self.body, 176)?,
            tree_bytes: le64(self.body, 192)?,
        })
    }

    /// The stamp of the tree runs are moved through, where this item is
    /// its root: the transaction it last changed in and where its top
    /// block lies, as a subvolume's stamp is.
    #[must_use]
    pub fn moves(&self) -> Option<(u64, u64)> {
        if self.key.kind != ROOT_ITEM || self.key.objectid != MOVES {
            return None;
        }
        Some((le64(self.body, 160)?, le64(self.body, 176)?))
    }

    /// Where the subvolume this item is of lies: the subvolume and the
    /// folder in it, and its name there. None for any other item.
    #[must_use]
    pub fn lies_in(&self) -> Option<Lies> {
        use std::os::unix::ffi::OsStringExt;
        if self.key.kind != ROOT_BACKREF {
            return None;
        }
        let length = le16(self.body, 16)?;
        let name = self.body.get(18..18 + length)?;
        Some(Lies {
            tree: self.key.offset,
            folder: le64(self.body, 0)?,
            name: OsString::from_vec(name.to_vec()),
        })
    }
}

/// A subvolume's root, as the tree of roots keeps it once a transaction
/// that changed the subvolume is committed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Root {
    pub id: u64,
    /// The last transaction that changed anything in it.
    pub generation: u64,
    /// Where its tree's top block is, which moves with every change.
    pub at: u64,
    /// What its tree's blocks take: about what a whole search of it reads.
    pub tree_bytes: u64,
}

/// Where a subvolume lies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lies {
    pub tree: u64,
    pub folder: u64,
    pub name: OsString,
}

#[cfg(target_os = "linux")]
pub use search::Search;

#[cfg(target_os = "linux")]
mod search {
    use super::{INODE_EXTREF, INODE_REF, Item, Key, MOVES, ROOT_ITEM, ROOTS, items};
    use crate::places::{Entry, Subvolume, Trees};
    use std::cell::RefCell;
    use std::ffi::OsString;
    use std::io;
    use std::os::fd::{AsRawFd, OwnedFd};

    /// `BTRFS_IOC_TREE_SEARCH_V2`, `_IOWR(0x94, 17)` on a 112-byte header.
    const TREE_SEARCH_V2: libc::c_ulong = 0xC070_9411;
    /// The search key's fields, then the buffer's size, before the buffer.
    const KEY: usize = 104;
    const ARGS: usize = KEY + 8;
    /// Where the search key keeps how many items to give, and then gave.
    const ITEMS_AT: usize = 64;

    /// Searches of one filesystem's trees, through a folder on it.
    pub struct Search {
        dir: OwnedFd,
        /// The buffer a folder is asked where it lies through, kept
        /// between asks: a count asks it of every folder a file lies in.
        small: RefCell<Vec<u8>>,
    }

    /// The room one item is asked through: more than any one item,
    /// which a tree's 16 KiB block has to hold.
    const SMALL: usize = 20 << 10;

    impl Search {
        /// Through the folder `dir`, held open to read: what a count
        /// hands over, having found its disk by that one handle.
        pub fn held(dir: OwnedFd) -> Search {
            let small = RefCell::new(vec![0u8; ARGS + SMALL]);
            Search { dir, small }
        }

        /// The disk the folder searched through is on, by the handle
        /// held.
        pub fn disk(&self) -> io::Result<u64> {
            crate::linux::pool_held(&self.dir)
        }

        /// Asks the kernel for at most `limit` items of `tree` from
        /// `from` to `to` into `args`, a header and its buffer, and gives
        /// how many it wrote. Only root may search.
        fn ask(
            &self,
            args: &mut [u8],
            tree: u64,
            (from, to): (Key, Key),
            limit: u32,
        ) -> io::Result<u32> {
            let room = args.len() - ARGS;
            args[..ARGS].fill(0);
            let mut put = |at: usize, value: u64| {
                args[at..at + 8].copy_from_slice(&value.to_ne_bytes());
            };
            put(0, tree);
            put(8, from.objectid);
            put(16, to.objectid);
            put(24, from.offset);
            put(32, to.offset);
            put(48, u64::MAX);
            put(KEY, room as u64);
            args[56..60].copy_from_slice(&from.kind.to_ne_bytes());
            args[60..64].copy_from_slice(&to.kind.to_ne_bytes());
            args[ITEMS_AT..ITEMS_AT + 4].copy_from_slice(&limit.to_ne_bytes());
            // SAFETY: args is the header and buffer the ioctl reads and
            // writes, sized as its buffer-size field says.
            let done =
                unsafe { libc::ioctl(self.dir.as_raw_fd(), TREE_SEARCH_V2, args.as_mut_ptr()) };
            if done < 0 {
                return Err(io::Error::last_os_error());
            }
            let count = args[ITEMS_AT..ITEMS_AT + 4].try_into().unwrap_or_default();
            Ok(u32::from_ne_bytes(count))
        }

        /// Gives `each` every item of `tree` from `from` to `to`, in
        /// order, through a buffer of `room` bytes at a time, until it
        /// answers false.
        pub fn each(
            &self,
            tree: u64,
            (from, to): (Key, Key),
            room: usize,
            each: &mut dyn FnMut(&Item) -> io::Result<bool>,
        ) -> io::Result<()> {
            let mut args = vec![0u8; ARGS + room];
            let mut from = from;
            loop {
                let count = self.ask(&mut args, tree, (from, to), u32::MAX)?;
                let found = items(&args[ARGS..], count);
                let Some(last) = found.last().map(|item| item.key) else {
                    return Ok(());
                };
                for item in &found {
                    if !each(item)? {
                        return Ok(());
                    }
                }
                match last.next() {
                    Some(next) if next <= to => from = next,
                    _ => return Ok(()),
                }
            }
        }
    }

    /// The room a whole subvolume is searched through at a time.
    const WHOLE: usize = 256 << 10;

    impl Trees for Search {
        fn subvolumes(&self) -> io::Result<Vec<Subvolume>> {
            let mut found: Vec<Subvolume> = Vec::new();
            self.each(ROOTS, (Key::LEAST, Key::MOST), SMALL, &mut |item| {
                if let Some(root) = item.root() {
                    found.push(Subvolume { root, lies: None });
                } else if let Some(lies) = item.lies_in()
                    && let Some(last) = found.last_mut()
                    && last.root.id == item.key.objectid
                {
                    // A subvolume's root comes straight before where it
                    // lies, in the order of their keys.
                    last.lies = Some(lies);
                }
                Ok(true)
            })?;
            Ok(found)
        }

        fn moves(&self) -> io::Result<(u64, u64)> {
            let root = |offset: u64| Key {
                objectid: MOVES,
                kind: ROOT_ITEM,
                offset,
            };
            let mut args = self.small.borrow_mut();
            let count = self.ask(&mut args, ROOTS, (root(0), root(u64::MAX)), 1)?;
            let found = items(&args[ARGS..], count);
            found.first().and_then(Item::moves).ok_or_else(|| {
                io::Error::other(
                    "the disk has no tree its runs are moved through, so a count \
                     couldn't tell whether one was",
                )
            })
        }

        /// Commits the transaction under way, where there is one, and
        /// waits for it, as every commit the guard asks for is waited
        /// for (`crate::linux::commit_now`): a second, on a thread of
        /// its own, so a commit held up behind another doesn't hold
        /// the count. A commit writes the disk's trees alone, far less
        /// than a sync of the disk. What follows one not back by then,
        /// or not asked, is `late_commit`'s to say.
        fn settle(&self) -> io::Result<()> {
            let dir = &self.dir;
            let idle = crate::commands::at_idle();
            let late = || super::late_commit(idle, || crate::linux::sync_filesystem(dir));
            super::commit_ended(crate::linux::commit_now(dir, late))
        }

        fn folder_of(&self, tree: u64, inode: u64) -> io::Result<Option<(u64, OsString)>> {
            let names = |kind: u32, offset: u64| Key {
                objectid: inode,
                kind,
                offset,
            };
            let span = (names(INODE_REF, 0), names(INODE_EXTREF, u64::MAX));
            // The first name alone: any of a file's names lies under
            // the same root, but for a link across two, which is rare.
            let mut args = self.small.borrow_mut();
            let count = self.ask(&mut args, tree, span, 1)?;
            Ok(items(&args[ARGS..], count).first().and_then(Item::named))
        }

        fn scan(
            &self,
            tree: u64,
            each: &mut dyn FnMut(Entry) -> io::Result<bool>,
        ) -> io::Result<()> {
            self.each(tree, (Key::LEAST, Key::MOST), WHOLE, &mut |item| {
                let inode = item.key.objectid;
                if let Some((folder, name)) = item.named() {
                    let name = &name;
                    each(Entry::Named {
                        inode,
                        folder,
                        name,
                    })
                } else if let Some((at, bytes)) = item.run() {
                    let part = item.part();
                    each(Entry::Run {
                        inode,
                        at,
                        bytes,
                        part,
                    })
                } else {
                    Ok(true)
                }
            })
        }
    }
}
