//! The disk a machine's node shares with another account, where it
//! is another than its home's: how it is measured, how the size of a
//! disk and what is free of it are read, and how such a disk another
//! machine's node said is read.

use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, Instant};

use rustix::fs::{Mode, OFlags, StatVfs};
use serde::Serialize;

use super::Sources;

pub(super) mod in_time;

/// The reads of a work disk that are out
/// ([`in_time::Reads::within`]).
static OUT: in_time::Reads<Option<WorkDisk>> = in_time::Reads::none();

/// How long a machine's own measure waits for a read of its work
/// disk ([`Sources::here`]): a second, where a disk that answers
/// does so in far less. Its reading of the link its sessions'
/// harness stands at is waited for as long, so this second is that
/// one's too; a node's look at that link as it starts has a second
/// of its own (`WITHIN` in `built_from/at_start.rs`).
pub(super) const WITHIN: Duration = Duration::from_secs(1);

/// The disk of the data home a machine's node looks in for a queue's
/// record another account keeps ([`super::Sources::found_queue`]),
/// said only where the system numbers it another disk than the one
/// its account's home is on. A worker machine's node and its worker
/// share that data home, so there it is the disk the worker writes
/// on; nothing here reads where a session works, so a machine whose
/// sessions work on a third disk says nothing of that one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WorkDisk {
    /// Its size, in bytes.
    pub size: u64,
    /// How much of it the node's account may still write, in bytes.
    pub free: u64,
}

impl WorkDisk {
    /// A disk of `size` bytes with `free` of them to write, or none
    /// where that is no disk to fill: one of no size, as a system
    /// says of what holds no file, and one with more free than it
    /// holds.
    fn whole((size, free): (u64, u64)) -> Option<Self> {
        (size > 0 && free <= size).then_some(Self { size, free })
    }

    /// The work disk of a machine measured from `sources`: the disk
    /// of the data home it looks for a record in
    /// ([`Sources::found_queue`]), where that is another than its
    /// home's, read within the wait they name
    /// ([`Sources::reads_within`]), a second on a machine.
    pub(super) fn read(sources: &Sources) -> Option<Self> {
        Self::read_by(sources, folder)
    }

    /// [`Self::read`], the data home opened by `open` where that is
    /// another than the system's own way ([`folder`]).
    pub(super) fn read_by(
        sources: &Sources,
        open: impl FnOnce(&Path) -> rustix::io::Result<File> + Send + 'static,
    ) -> Option<Self> {
        let record = sources.found_queue.as_deref();
        Self::read_within(&sources.home, record, open, sources.reads_within)
    }

    /// The disk of the data home `record` is looked for in, where it
    /// is another than `home`'s: none where no record is looked for,
    /// where one disk holds both, and where either can't be read.
    ///
    /// `record` lies in a folder of that data home, which the other
    /// account makes and may put a link in place of, so it is the
    /// data home that is read, wherever a link at its own name leads,
    /// and nothing above it: where it doesn't stand, as while a disk
    /// mounted above it isn't mounted, none is said, never the disk
    /// beneath. It is opened once, only as a folder, so a pipe laid
    /// at its name holds nobody, and both what numbers its disk and
    /// that disk's size are read of what was opened. All of it is
    /// read within `within` or none is said
    /// ([`in_time::Reads::within`]), so a disk that doesn't answer
    /// holds each measure made of it at once that long, and no
    /// measure after them while a read of theirs is out.
    pub(super) fn read_within(
        home: &Path,
        record: Option<&Path>,
        open: impl FnOnce(&Path) -> rustix::io::Result<File> + Send + 'static,
        within: Duration,
    ) -> Option<Self> {
        let (home, shared) = (home.to_owned(), record?.parent()?.parent()?.to_owned());
        let folder = shared.clone();
        let read = move || Self::apart(&home, &shared, open);
        let asked = (within, Instant::now());
        OUT.within("this machine's work disk", &folder, asked, read)?
    }

    /// The disk of `shared`, a data home opened by `open`, where it
    /// is another than `home`'s.
    fn apart(
        home: &Path,
        shared: &Path,
        open: impl FnOnce(&Path) -> rustix::io::Result<File>,
    ) -> Option<Self> {
        let homes = home.metadata().ok()?.dev();
        let shared = open(shared).ok()?;
        let apart = shared.metadata().ok()?.dev() != homes;
        Self::whole(apart.then(|| counted(rustix::fs::fstatvfs(&shared)))??)
    }
}

/// What stands at `name`, opened once and only as a folder.
fn folder(name: &Path) -> rustix::io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    rustix::fs::open(name, flags, Mode::empty()).map(File::from)
}

/// The size of the disk holding `folder` and how much of it is free to
/// the account that asks, which leaves out what only root may write.
pub(super) fn of(folder: &Path) -> Option<(u64, u64)> {
    counted(rustix::fs::statvfs(folder))
}

/// The size and the free space, in bytes, that a system's answer of
/// a disk counts in blocks.
fn counted(disk: rustix::io::Result<StatVfs>) -> Option<(u64, u64)> {
    let disk = disk.ok()?;
    Some((
        disk.f_blocks.checked_mul(disk.f_frsize)?,
        disk.f_bavail.checked_mul(disk.f_frsize)?,
    ))
}

/// A machine's work disk as its record says it, which is as the disk
/// says itself: both counts under one key, left out by the record
/// where there is none.
pub(super) fn serialize<S: serde::Serializer>(
    disk: &impl Serialize,
    to: S,
) -> Result<S::Ok, S::Error> {
    disk.serialize(to)
}

/// What another node said of a machine's work disk, or none where it
/// says no size and no free space as counts, or says them of no disk
/// to fill ([`WorkDisk::whole`]): so a newer node's word costs its
/// record only this, never the whole machine, and the log is told
/// ([`super::known_here::misshapen`]). A word that can't be read at
/// all is none said too, where [`crate::heard::word`] reads it apart.
pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<WorkDisk>, D::Error> {
    let said = crate::heard::misread::word("work_disk", said)?;
    let count = |key: &str| said.get(key).and_then(serde_json::Value::as_u64);
    let disk = count("size").zip(count("free")).and_then(WorkDisk::whole);
    if disk.is_none() {
        crate::heard::misread::lost("work_disk", &said);
        super::known_here::misshapen("a machine's work disk", &said, "reads as none said");
    }
    Ok(disk)
}
