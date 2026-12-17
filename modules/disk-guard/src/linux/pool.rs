//! How Linux reads which Btrfs pool and subvolume a file lies on: by
//! statx where the kernel says a subvolume's id, through Btrfs's own
//! ioctl where it is older, and always through a handle held from the
//! first look, so a name taken meanwhile is never read twice.

use std::fmt::Write as _;
use std::io;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};

const BTRFS_SUPER_MAGIC: u64 = 0x9123_683e;

/// `BTRFS_IOC_FS_INFO`, `_IOR(0x94, 31, struct btrfs_ioctl_fs_info_args)`:
/// the filesystem's id, which names its sysfs directory. Any account may ask.
const BTRFS_IOC_FS_INFO: libc::c_ulong = 0x8400_941f;

/// Which filesystem `path` is on, as its free space is shared: on Btrfs
/// the pool, whose subvolumes each have a device number of their own,
/// and elsewhere the device. A pool's number has its top bit set, which
/// no device number has, so the two never meet. A pipe, a socket or a
/// device holds none of its disk's bytes, so its pool is its own device,
/// read without opening it: a pipe's open would wait for a writer, and a
/// device's driver would be asked what only Btrfs answers. On Btrfs that
/// device is a subvolume's, which is no watched disk's; elsewhere it is
/// its disk's, as for any file there. On Linux 6.10 or later a Btrfs
/// file or folder's pool is read from its filesystem's id and its
/// subvolume's, which Btrfs mixes in, without opening it to read, so no
/// lease or mode can hide it; before 6.10 Btrfs is asked through a
/// reading open, which a lease or a mode can still refuse. Read past any
/// link to it, such as a process's open file, as the kernel follows that
/// link, rather than by the name the link says, which may be gone or name
/// another mount namespace's file.
pub fn pool(path: &Path) -> io::Result<u64> {
    use rustix::fs::OFlags;
    // Found without opening it, which waits for nothing, and read only
    // through what was found, so nothing swapped in between is read: a
    // reading open would break a writer's lease or meet a mode that
    // refuses the guard, and either would leave a writer's file on no
    // disk, out of every freeze.
    let none = rustix::fs::Mode::empty();
    let held = rustix::fs::open(path, OFlags::PATH | OFlags::CLOEXEC, none)?;
    pool_of_held(&held, path, true)
}

/// The pool the open folder `held` is on, as `pool` gives one for a
/// path: what a search through a folder asks of the handle it holds, so
/// a name aimed elsewhere since says nothing of where it reads.
pub fn pool_held(held: &rustix::fd::OwnedFd) -> io::Result<u64> {
    pool_of_held(held, Path::new("."), true)
}

/// What `pool` reads of `held`, a handle to `path` opened without reading,
/// read through it alone. Asked whether the kernel names a file's
/// subvolume, and told not to, it reads as a kernel before 6.10 would
/// make it, so a case can drive that branch on any kernel.
fn pool_of_held(held: &rustix::fd::OwnedFd, path: &Path, ask_subvolume: bool) -> io::Result<u64> {
    use rustix::fs::FileType;
    let found = rustix::fs::fstat(held)?;
    let device = found.st_dev;
    let kind = FileType::from_raw_mode(found.st_mode);
    if !matches!(kind, FileType::Directory | FileType::RegularFile) {
        return Ok(device);
    }
    if !is_btrfs(&rustix::fs::fstatfs(held)?) {
        return Ok(device);
    }
    let subvolume = rustix::fs::StatxFlags::from_bits_retain(STATX_SUBVOL);
    let read = rustix::fs::statx(held, "", rustix::fs::AtFlags::EMPTY_PATH, subvolume)?;
    if !ask_subvolume || read.stx_mask & STATX_SUBVOL == 0 {
        // A kernel before 6.10 doesn't say a file's subvolume, so Btrfs
        // itself is asked, through a reading open.
        return btrfs_id_of(held, path).map(|id| pool_of(fsid_halves(id)));
    }
    let fsid = rustix::fs::fstatvfs(held)?.f_fsid;
    Ok(pool_of(statfs_halves(fsid, read.stx_subvol)))
}

/// What a path a machine declares as a class's root is on the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rooted {
    /// A file or folder on Btrfs: the pool it's on, the subvolume it's
    /// in and its inode there, which is how the filesystem's trees name
    /// it.
    At { pool: u64, tree: u64, inode: u64 },
    /// A link, or reached through one: whoever owns a folder on the way
    /// could aim it anywhere, so it is taken as no root at all.
    Linked,
    /// On another kind of filesystem.
    Elsewhere,
    /// On Btrfs under a kernel before 6.10, which doesn't say a file's
    /// subvolume.
    Unsaid,
}

/// A handle on `path` taken without opening it to read, and its kind:
/// None for a link and for a path through one, at which the kernel
/// stops with nothing beyond it asked after, or one named otherwise.
pub fn held_unlinked(
    path: &Path,
) -> io::Result<Option<(rustix::fd::OwnedFd, rustix::fs::FileType)>> {
    use rustix::fs::{CWD, FileType, Mode, OFlags, ResolveFlags};
    let flags = OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let no_link = ResolveFlags::NO_SYMLINKS;
    let held = match rustix::fs::openat2(CWD, path, flags, Mode::empty(), no_link) {
        Err(rustix::io::Errno::LOOP) => return Ok(None),
        held => held?,
    };
    let resolved = std::fs::read_link(format!("/proc/self/fd/{}", held.as_raw_fd()))?;
    let kind = FileType::from_raw_mode(rustix::fs::fstat(&held)?.st_mode);
    let linked = kind == FileType::Symlink || !resolved.components().eq(path.components());
    Ok((!linked).then_some((held, kind)))
}

/// What `path` is on the disk, read through one handle taken without
/// following a link or opening it to read, so nothing swapped in
/// between is read.
pub fn rooted(path: &Path) -> io::Result<Rooted> {
    use rustix::fs::{AtFlags, StatxFlags};
    let Some((held, _)) = held_unlinked(path)? else {
        return Ok(Rooted::Linked);
    };
    if !is_btrfs(&rustix::fs::fstatfs(&held)?) {
        return Ok(Rooted::Elsewhere);
    }
    let asked = StatxFlags::from_bits_retain(STATX_SUBVOL) | StatxFlags::INO;
    let read = rustix::fs::statx(&held, "", AtFlags::EMPTY_PATH, asked)?;
    if read.stx_mask & STATX_SUBVOL == 0 {
        return Ok(Rooted::Unsaid);
    }
    Ok(Rooted::At {
        pool: pool_of_held(&held, path, true)?,
        tree: read.stx_subvol,
        inode: read.stx_ino,
    })
}

/// A handle on `path` taken as `held_unlinked` takes one, and a folder
/// on its disk opened to read, which a search of the disk's trees goes
/// through: the path's own where it is a folder, opened again through
/// the handle and not by name. A file's is the folder it lies in, held
/// the same way first, with the file found beneath that handle by its
/// last name alone: so the folder searched is the one the file was
/// found in, whatever a name on the way is aimed at since. None for a
/// path that is a link or passes through one.
pub fn held_to_search(
    path: &Path,
) -> io::Result<Option<(rustix::fd::OwnedFd, rustix::fd::OwnedFd)>> {
    use rustix::fs::{FileType, Mode, OFlags};
    let opened = |held: &rustix::fd::OwnedFd| {
        let itself = format!("/proc/self/fd/{}", held.as_raw_fd());
        let reading = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        rustix::fs::open(itself, reading, Mode::empty())
    };
    let Some((held, kind)) = held_unlinked(path)? else {
        return Ok(None);
    };
    let (Some(above), Some(name)) = (path.parent(), path.file_name()) else {
        // The root folder, which has none above it.
        let folder = opened(&held)?;
        return Ok(Some((held, folder)));
    };
    if kind == FileType::Directory {
        let folder = opened(&held)?;
        return Ok(Some((held, folder)));
    }
    let Some((above, _)) = held_unlinked(above)? else {
        return Ok(None);
    };
    let flags = OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let held = rustix::fs::openat(&above, name, flags, Mode::empty())?;
    let kind = FileType::from_raw_mode(rustix::fs::fstat(&held)?.st_mode);
    if kind == FileType::Symlink {
        return Ok(None);
    }
    let folder = opened(&above)?;
    Ok(Some((held, folder)))
}

/// A Btrfs disk as one handle found it: its pool, its sysfs folder and
/// a folder on it to search its trees through.
pub struct HeldDisk {
    pub pool: u64,
    pub sysfs: PathBuf,
    pub folder: rustix::fd::OwnedFd,
}

/// The Btrfs disk `path` is on, found through one handle taken without
/// following a link, so the pool, the sysfs folder and the folder
/// searched are of one disk whatever a name on the way is aimed at
/// since. None where it's on another kind of filesystem, or there's no
/// sysfs to read. A path that is a link, or reached through one, is
/// refused: whoever owns a folder on the way could have root read a
/// disk the machine never declared. A file's folder is the one it was
/// found in (`held_to_search`), which the caller holds to the file's
/// own pool besides.
///
/// The disk's id is asked through that folder, held to read already,
/// and never by opening the path's own file: a file its writer holds a
/// lease on refuses a reading open, so whoever owns a root that is a
/// file could fail its disk's count each night. Under a kernel before
/// 6.10 the file's pool is asked through its folder too
/// (`btrfs_id_of`).
pub fn held_disk(path: &Path) -> io::Result<Option<HeldDisk>> {
    use crate::counting::said;
    // One that isn't there is none to count through, as a link is.
    let found = held_to_search(path).map_err(|error| said::unfound(path, error))?;
    let Some((held, folder)) = found else {
        return Err(said::linked(path));
    };
    let sysfs = Path::new(super::BTRFS_SYSFS);
    if !is_btrfs(&rustix::fs::fstatfs(&held)?) || !sysfs.exists() {
        return Ok(None);
    }
    // Said before the pools are compared: a pipe, a socket or a device
    // answers with its device alone, which is no folder's pool, and
    // would be told it lies on another disk.
    if !counted_kind(&held)? {
        return Err(said::neither(path));
    }
    let pool = pool_of_held(&held, path, true)?;
    if pool_held(&folder)? != pool {
        return Err(said::apart(path));
    }
    let sysfs = sysfs.join(fsid_named(fsid_asked(&folder)?));
    Ok(Some(HeldDisk {
        pool,
        sysfs,
        folder,
    }))
}

/// Whether `held` is a file or a folder, the two kinds a disk is
/// counted through and asked of.
fn counted_kind(held: &rustix::fd::OwnedFd) -> io::Result<bool> {
    use rustix::fs::FileType;
    let kind = FileType::from_raw_mode(rustix::fs::fstat(held)?.st_mode);
    Ok(matches!(kind, FileType::Directory | FileType::RegularFile))
}

/// The pool `path` is on where a count may go through it, read through
/// one handle taken without following a link: none for a path that is
/// a link or reached through one. One look, so no name aimed elsewhere
/// between two has a root lie on a disk it was never found on.
pub fn placed(path: &Path) -> io::Result<Option<u64>> {
    let Some((held, _)) = held_unlinked(path)? else {
        return Ok(None);
    };
    pool_of_held(&held, path, true).map(Some)
}

/// Whether `root`, a path on no disk or a link, lies where a count
/// reads: on a Btrfs disk whose trees are in reach, which is `sysfs`
/// being there, and on a disk of another kind where the night `walks`
/// one, by the nearest folder above it that is there and reached
/// through no link. Where a link leads is its owner's to say, as where
/// a folder above a root is aimed is, and a count follows neither, so
/// a root lies where the machine declared it and not where either
/// leads. True where no folder above answers, or the one that does
/// won't say its kind: a guard that can look at nothing takes each
/// root as lost, so its night isn't a silent one.
#[must_use]
pub fn lies_where_counted(root: &Path, sysfs: &Path, walks: bool) -> bool {
    let Some(held) = nearest_unlinked(root) else {
        return true;
    };
    let reads = |btrfs| if btrfs { sysfs.exists() } else { walks };
    rustix::fs::fstatfs(&held).map_or(true, |stats| reads(is_btrfs(&stats)))
}

/// The nearest folder above `root`, or `root` itself, that is there
/// and reached through no link, held without following one.
#[must_use]
pub fn nearest_unlinked(root: &Path) -> Option<rustix::fd::OwnedFd> {
    let held = |folder: &Path| Some(held_unlinked(folder).ok()??.0);
    root.ancestors().find_map(held)
}

/// Whether the filesystem behind the mount numbered `mount` is
/// read-only itself, as `mountinfo` has it in `/proc`: by the options
/// of the filesystem, the last on its line, and not the mount's own
/// before them, which a read-only view of a writable disk has, as a
/// machine's Nix store is mounted. The kernel writes `ro` or `rw` first
/// among them, and what follows holds names an account may choose, as
/// a subvolume's, so only the first is read. None where no line is
/// that mount's.
#[must_use]
pub fn filesystem_read_only(mountinfo: &str, mount: u64) -> Option<bool> {
    mountinfo.lines().find_map(|line| {
        // A mount's own fields, then ` - `, then its filesystem's: a
        // space within a path is written `\040`, so none holds ` - `.
        let (own, filesystems) = line.split_once(" - ")?;
        let numbered: u64 = own.split(' ').next()?.parse().ok()?;
        let options = filesystems.split(' ').nth(2)?;
        (numbered == mount).then(|| options.split(',').next() == Some("ro"))
    })
}

/// Whether the disk the open folder `held` is on is read-only itself,
/// whatever the mount it was reached through says. A folder that can
/// be written through answers for itself, with no read of `/proc`. One
/// that can't is on a read-only disk unless its mount's line says the
/// disk itself is writable: where the kernel doesn't name the mount or
/// the line isn't found, as in a sandbox with no `/proc` or while the
/// table changes under the read, it is taken as read-only, as the
/// folder says. A folder that won't say is taken as one that can be
/// written, which says nothing more of the count than was so.
#[must_use]
pub fn held_read_only(held: &rustix::fd::OwnedFd) -> bool {
    use rustix::fs::{AtFlags, StatVfsMountFlags, StatxFlags};
    let closed = rustix::fs::fstatvfs(held)
        .is_ok_and(|stats| stats.f_flag.contains(StatVfsMountFlags::RDONLY));
    let wanted = StatxFlags::MNT_ID;
    let line = || {
        let found = rustix::fs::statx(held, "", AtFlags::EMPTY_PATH, wanted).ok()?;
        if found.stx_mask & wanted.bits() == 0 {
            return None;
        }
        // Unread, the folder's own answer stands.
        let mountinfo = std::fs::read_to_string("/proc/self/mountinfo").ok()?;
        filesystem_read_only(&mountinfo, found.stx_mnt_id)
    };
    read_only_by(closed, &line)
}

/// What `held_read_only` answers by: whether the folder is `closed` to
/// writing, and what its mount's `line` says of the disk itself, asked
/// only of one that is.
fn read_only_by(closed: bool, line: &dyn Fn() -> Option<bool>) -> bool {
    closed && line().unwrap_or(true)
}

/// `STATX_SUBVOL`: asks statx for the Btrfs subvolume a file is in, since
/// Linux 6.10.
const STATX_SUBVOL: u32 = 0x8000;

/// A Btrfs filesystem's id folded to two halves, as its `statfs` folds it
/// before mixing in a subvolume: each big-endian word mixed by exclusive
/// or with the one two words on.
fn fsid_halves(id: [u8; 16]) -> [u32; 2] {
    let word = |at: usize| u32::from_be_bytes(id[at..at + 4].try_into().unwrap());
    [word(0) ^ word(8), word(4) ^ word(12)]
}

/// The halves `fsid_halves` gives, from a file's `statfs` fsid, packed low
/// half first, and the id of the subvolume it's in, which Btrfs mixes into
/// them so each subvolume reads apart.
fn statfs_halves(fsid: u64, subvolume: u64) -> [u32; 2] {
    let half = |bits: u64| u32::try_from(bits & u64::from(u32::MAX)).unwrap();
    [
        half(fsid) ^ half(subvolume >> 32),
        half(fsid >> 32) ^ half(subvolume),
    ]
}

/// A Btrfs pool's number from its folded id, with the top bit set. It is
/// the number the guard gave a pool when it read the id's two halves as
/// little-endian words, each byte-swapped back from the big-endian fold,
/// so a survey kept from before still names its disks.
fn pool_of([low, high]: [u32; 2]) -> u64 {
    (u64::from(low.swap_bytes()) | u64::from(high.swap_bytes()) << 32) | 1 << 63
}

/// Whether `path`, a directory beneath `parent` with a device number of
/// its own, is a Btrfs subvolume of the same pool, reached through the
/// same mount and writable, so a walk may go on into it as into any
/// directory. A mount is another filesystem, or this one seen again, and
/// a read-only snapshot can't be emptied; neither is entered. A kernel
/// that doesn't say which mount a path is on enters nothing.
pub fn subvolume_within(parent: &Path, path: &Path) -> bool {
    let btrfs = |dir: &Path| rustix::fs::statfs(dir).is_ok_and(|stats| is_btrfs(&stats));
    let mount = |dir: &Path| {
        let flags = rustix::fs::AtFlags::SYMLINK_NOFOLLOW;
        let wanted = rustix::fs::StatxFlags::MNT_ID;
        rustix::fs::statx(rustix::fs::CWD, dir, flags, wanted)
            .ok()
            .filter(|stat| stat.stx_mask & wanted.bits() != 0)
            .map(|stat| stat.stx_mnt_id)
    };
    btrfs(parent)
        && btrfs(path)
        && btrfs_id(parent).is_ok_and(|id| btrfs_id(path).is_ok_and(|other| other == id))
        && mount(parent).is_some_and(|id| mount(path) == Some(id))
        && rustix::fs::access(path, rustix::fs::Access::WRITE_OK).is_ok()
}

/// Whether `child`, a directory opened beneath `parent` with a device
/// number of its own, is a writable Btrfs subvolume reached through the
/// same mount: what `subvolume_within` asks of two paths, asked of open
/// directories, so nothing can be swapped in between. One mount is one
/// filesystem, so the pool needn't be asked. A kernel that doesn't say
/// which mount a directory is on lets nothing through.
pub fn subvolume_beneath(parent: &std::os::fd::OwnedFd, child: &std::os::fd::OwnedFd) -> bool {
    let writable = rustix::fs::accessat(
        child,
        ".",
        rustix::fs::Access::WRITE_OK,
        rustix::fs::AtFlags::empty(),
    );
    subvolume_on_the_mount(parent, child) && writable.is_ok()
}

/// Whether `child`, a directory opened beneath `parent` with a device
/// number of its own, is a Btrfs subvolume reached through the same
/// mount, whether or not it can be written. A kernel that doesn't say
/// which mount a directory is on says so of none.
pub fn subvolume_on_the_mount(parent: &std::os::fd::OwnedFd, child: &std::os::fd::OwnedFd) -> bool {
    let btrfs = |fd| rustix::fs::fstatfs(fd).is_ok_and(|stats| is_btrfs(&stats));
    let mount = |fd| {
        let wanted = rustix::fs::StatxFlags::MNT_ID;
        rustix::fs::statx(fd, "", rustix::fs::AtFlags::EMPTY_PATH, wanted)
            .ok()
            .filter(|stat| stat.stx_mask & wanted.bits() != 0)
            .map(|stat| stat.stx_mnt_id)
    };
    btrfs(parent) && btrfs(child) && mount(parent).is_some_and(|id| mount(child) == Some(id))
}

/// Whether a filesystem's statistics say it's Btrfs. The kernel's type is
/// signed, so its bits are read as the unsigned magic number they are.
pub fn is_btrfs(stats: &rustix::fs::StatFs) -> bool {
    stats.f_type.cast_unsigned() == BTRFS_SUPER_MAGIC
}

/// A Btrfs filesystem's id, as its sysfs directory is named.
pub(super) fn btrfs_fsid(path: &Path) -> io::Result<PathBuf> {
    Ok(fsid_named(btrfs_id(path)?))
}

/// A Btrfs filesystem's 16-byte `id` as its sysfs directory is named.
fn fsid_named(id: [u8; 16]) -> PathBuf {
    let hex = id.iter().fold(String::new(), |mut hex, byte| {
        // Writing to a String can't fail.
        _ = write!(hex, "{byte:02x}");
        hex
    });
    let fsid = format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    );
    PathBuf::from(fsid)
}

/// The sysfs directory of the Btrfs filesystem `path` is on, or none
/// where it's on another kind or there's no sysfs to read, as in a build
/// sandbox.
pub fn btrfs_sysfs(path: &Path) -> io::Result<Option<PathBuf>> {
    let sysfs = Path::new(super::BTRFS_SYSFS);
    if !is_btrfs(&rustix::fs::statfs(path)?) || !sysfs.exists() {
        return Ok(None);
    }
    Ok(Some(sysfs.join(btrfs_fsid(path)?)))
}

/// A Btrfs filesystem's 16-byte id, the same from every subvolume.
fn btrfs_id(path: &Path) -> io::Result<[u8; 16]> {
    use rustix::fs::OFlags;
    // Found without opening it for reading; btrfs_id_of opens it only through
    // this handle.
    let found = rustix::fs::open(
        path,
        OFlags::PATH | OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )?;
    btrfs_id_of(&found, path)
}

/// The 16-byte id of the Btrfs filesystem holding `found`, a handle
/// opened without reading, named `path` in what it says. Read through
/// that handle, so the file's name is never looked up again: a process's
/// open file may be closed and its number reused between two lookups.
/// Only the folder `path` names a file in is looked up by name once
/// more, and answers only where it has the file's own device number
/// (`folder_on_the_disk_of`), so whatever that name is aimed at since,
/// the disk said is the file's.
fn btrfs_id_of(found: &rustix::fd::OwnedFd, path: &Path) -> io::Result<[u8; 16]> {
    use rustix::fs::OFlags;
    let none = rustix::fs::Mode::empty();
    let kind = rustix::fs::FileType::from_raw_mode(rustix::fs::fstat(found)?.st_mode);
    if !counted_kind(found)? {
        return Err(crate::counting::said::neither(path));
    }
    // A file is asked through the folder `path` names it in, where that
    // is on the file's own disk: a file its writer holds a lease on
    // refuses a reading open, so whoever owns one could have the guard
    // fail to say which disk it is on.
    if kind == rustix::fs::FileType::RegularFile
        && let Some(folder) = folder_on_the_disk_of(found, path)
    {
        return fsid_asked(&folder);
    }
    // Opened only as a file or a folder, through the handle's own link, so
    // nothing swapped in under the name is opened: a pipe's open would wait
    // for a writer. A file a writer holds a lease on refuses the open at
    // once, rather than holding the guard while the lease breaks, though its
    // holder is still asked to break it.
    let again = format!("/proc/self/fd/{}", found.as_raw_fd());
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK;
    let fd = rustix::fs::open(again, flags, none)?;
    fsid_asked(&fd)
}

/// The folder `path` names the file `found` in, open to read, where it
/// is on the file's own disk: Btrfs gives a subvolume a device number of
/// its own, which a file shares with the folder it lies in, so a folder
/// with the file's number is on its filesystem whatever the name is
/// aimed at since. None for a file mounted from another disk, as for
/// a process's open file named through `/proc`, or one whose folder
/// can't be opened: such a file is opened itself, which still asks a
/// lease's holder to break it.
fn folder_on_the_disk_of(found: &rustix::fd::OwnedFd, path: &Path) -> Option<rustix::fd::OwnedFd> {
    use rustix::fs::OFlags;
    let reading = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let folder = rustix::fs::open(folder_named(path)?, reading, rustix::fs::Mode::empty()).ok()?;
    let device = |held: &rustix::fd::OwnedFd| rustix::fs::fstat(held).map(|found| found.st_dev);
    (device(&folder).ok()? == device(found).ok()?).then_some(folder)
}

/// The folder `path` names its last part in: the working folder for a
/// name alone, as `lone`, whose parent is the empty path, which opens
/// nothing. None for a path with no last part.
fn folder_named(path: &Path) -> Option<&Path> {
    let folder = path.parent()?;
    Some(if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    })
}

/// The 16-byte id Btrfs gives for the filesystem `fd`, open to read,
/// is on.
fn fsid_asked(fd: &rustix::fd::OwnedFd) -> io::Result<[u8; 16]> {
    // struct btrfs_ioctl_fs_info_args is 1024 bytes: max_id and
    // num_devices, then the 16-byte fsid.
    let args = btrfs_fs_info(fd, 0)?;
    Ok(args[16..32].try_into().unwrap())
}

/// `BTRFS_FS_INFO_FLAG_GENERATION`: asks `BTRFS_IOC_FS_INFO` for the
/// filesystem's generation too.
const BTRFS_FS_INFO_FLAG_GENERATION: u64 = 1 << 1;

/// A Btrfs filesystem's generation, the id of its newest transaction.
pub(super) fn btrfs_generation(fd: &rustix::fd::OwnedFd) -> io::Result<u64> {
    // The flags asked for and answered are the u64 at 48, after the fsid
    // and the sizes, and the generation the u64 after them.
    let args = btrfs_fs_info(fd, BTRFS_FS_INFO_FLAG_GENERATION)?;
    let answered = u64::from_ne_bytes(args[48..56].try_into().unwrap());
    if answered & BTRFS_FS_INFO_FLAG_GENERATION == 0 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "the kernel doesn't say a Btrfs filesystem's generation",
        ));
    }
    Ok(u64::from_ne_bytes(args[56..64].try_into().unwrap()))
}

/// `struct btrfs_ioctl_fs_info_args`, all 1024 bytes of it, asked for with
/// `flags`.
fn btrfs_fs_info(fd: &rustix::fd::OwnedFd, flags: u64) -> io::Result<[u8; 1024]> {
    let mut args = [0u8; 1024];
    args[48..56].copy_from_slice(&flags.to_ne_bytes());
    // SAFETY: args is as large as the kernel writes, and outlives the call.
    if unsafe { libc::ioctl(fd.as_raw_fd(), BTRFS_IOC_FS_INFO as _, args.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::{fsid_halves, pool_of, statfs_halves};

    /// Two Btrfs ids with their bytes apart, so a word read in the wrong
    /// order or from the wrong place gives another number.
    const IDS: [[u8; 16]; 2] = [
        [
            0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x10, 0x32, 0x54, 0x76, 0x98, 0xba,
            0xdc, 0xfe,
        ],
        [
            0xde, 0xad, 0xbe, 0xef, 0, 1, 2, 3, 4, 5, 6, 7, 0xff, 0xee, 0xdd, 0xcc,
        ],
    ];

    /// Subvolume ids, the top-level one, two made later and one whose
    /// high half is set, which only the first half takes.
    const SUBVOLUMES: [u64; 4] = [5, 256, 13_823, 0x1_0000_0102];

    /// The `f_fsid` Btrfs's statfs gives a file in `subvolume`, packed
    /// low half first, as fs/btrfs/super.c builds it: each big-endian word
    /// of the id exclusive-ored with the one two on, then the subvolume's
    /// high half mixed into the first and its low half into the second.
    fn statfs_gives(id: [u8; 16], subvolume: u64) -> u64 {
        let word = |at: usize| u32::from_be_bytes(id[at..at + 4].try_into().unwrap());
        let half = |bits: u64| u32::try_from(bits & u64::from(u32::MAX)).unwrap();
        let low = word(0) ^ word(8) ^ half(subvolume >> 32);
        let high = word(4) ^ word(12) ^ half(subvolume);
        u64::from(low) | u64::from(high) << 32
    }

    #[test]
    fn every_subvolume_of_a_pool_reads_as_the_pool_the_ioctl_reads() {
        for id in IDS {
            let ioctl = pool_of(fsid_halves(id));
            for subvolume in SUBVOLUMES {
                let statx = pool_of(statfs_halves(statfs_gives(id, subvolume), subvolume));
                assert_eq!(statx, ioctl, "subvolume {subvolume} of {id:x?}");
            }
        }
    }

    #[test]
    fn a_pool_keeps_the_number_the_guard_gave_it_before() {
        for id in IDS {
            let halves =
                [&id[..8], &id[8..]].map(|half| u64::from_le_bytes(half.try_into().unwrap()));
            let before = (halves[0] ^ halves[1]) | 1 << 63;
            assert_eq!(pool_of(fsid_halves(id)), before, "the pool of {id:x?}");
        }
    }

    #[test]
    #[ignore = "needs TMPDIR on Btrfs, which the sandbox and the shell's tmpfs aren't, \
                and Linux 6.10 or later, which says a file's subvolume: \
                run with --ignored and TMPDIR on a Btrfs folder"]
    fn a_folder_s_pool_read_by_statx_is_the_one_btrfs_s_ioctl_names() {
        let dir = tempfile::tempdir().unwrap();
        assert_on_btrfs(dir.path());
        // Worked out here from statx's own read, as pool works it out on
        // 6.10 and later, since pool's fallback to the ioctl would agree
        // with the ioctl whatever statx said.
        let subvolume = rustix::fs::StatxFlags::from_bits_retain(super::STATX_SUBVOL);
        let read = rustix::fs::statx(
            rustix::fs::CWD,
            dir.path(),
            rustix::fs::AtFlags::empty(),
            subvolume,
        )
        .unwrap();
        assert_ne!(
            read.stx_mask & super::STATX_SUBVOL,
            0,
            "this kernel doesn't say a file's subvolume"
        );
        let fsid = rustix::fs::statvfs(dir.path()).unwrap().f_fsid;
        let by_statx = pool_of(super::statfs_halves(fsid, read.stx_subvol));
        let ioctl = super::btrfs_id(dir.path()).map(|id| pool_of(fsid_halves(id)));
        assert_eq!(
            Some(by_statx),
            ioctl.ok(),
            "{} by statx and by the ioctl",
            dir.path().display()
        );
        assert_eq!(
            super::pool(dir.path()).ok(),
            Some(by_statx),
            "{} as pool reads it",
            dir.path().display()
        );
    }

    #[test]
    #[ignore = "needs TMPDIR on Btrfs, which the sandbox and the shell's tmpfs aren't: \
                run with --ignored and TMPDIR on a Btrfs folder"]
    fn a_pool_is_read_through_its_handle_after_its_name_is_taken() {
        use rustix::fs::{CWD, FileType, Mode, OFlags};
        let dir = tempfile::tempdir().unwrap();
        assert_on_btrfs(dir.path());
        let expected = pool_of(fsid_halves(super::btrfs_id(dir.path()).unwrap()));
        let name = dir.path().join("file");
        std::fs::write(&name, "").unwrap();
        let found = rustix::fs::open(&name, OFlags::PATH | OFlags::CLOEXEC, Mode::empty()).unwrap();
        // A pipe in its place, whose open asked by name would read as no
        // Btrfs pool, or wait for a writer without NONBLOCK. Any other file
        // on the pool would read as the same pool, so only a name that
        // reads as none tells a read by name from one through the handle.
        let pipe = dir.path().join("pipe");
        rustix::fs::mknodat(CWD, &pipe, FileType::Fifo, Mode::from_raw_mode(0o600), 0).unwrap();
        std::fs::rename(&pipe, &name).unwrap();

        // Both of pool's branches after its open, the one a kernel before
        // 6.10 takes too, each within five seconds, since an open of the
        // pipe without NONBLOCK would never end.
        for ask_subvolume in [false, true] {
            let read = within_five_seconds({
                let found = found.try_clone().unwrap();
                let name = name.clone();
                move || super::pool_of_held(&found, &name, ask_subvolume)
            });
            assert_eq!(
                read.as_ref().map(|read| read.as_ref().ok()),
                Some(Some(&expected)),
                "{} read through its handle, asking its subvolume: {ask_subvolume}: {read:?}",
                name.display()
            );
        }
    }

    /// A file its writer holds a lease on is asked through the folder it
    /// is named in, which no lease refuses. Named in a folder on another
    /// disk, as a process's open file is in `/proc`, it is opened itself,
    /// and that reopen is refused at once rather than once the lease is
    /// broken, so the guard never waits on a writer: were the folder's
    /// disk not held against the file's, procfs would answer for it.
    /// Both come before Btrfs is asked, so they show on any filesystem.
    #[test]
    fn a_leased_file_is_asked_through_its_folder_or_refused_at_once() {
        use rustix::fs::{Mode, OFlags};
        use std::io::ErrorKind::WouldBlock;
        use std::os::fd::AsRawFd;
        let dir = tempfile::tempdir().unwrap();
        let name = dir.path().join("leased");
        let held = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&name)
            .unwrap();
        // SAFETY: plain system calls; a broken lease signals SIGIO, whose
        // default would end the test, so it's ignored.
        let leased = unsafe {
            libc::signal(libc::SIGIO, libc::SIG_IGN);
            libc::fcntl(held.as_raw_fd(), libc::F_SETLEASE, libc::F_WRLCK)
        };
        assert_eq!(leased, 0, "no lease: {}", std::io::Error::last_os_error());
        let found = rustix::fs::open(&name, OFlags::PATH | OFlags::CLOEXEC, Mode::empty()).unwrap();

        let again = found.try_clone().unwrap();
        let read = within_five_seconds(move || super::btrfs_id_of(&again, &name));
        let refused = read
            .as_ref()
            .map(|read| read.as_ref().is_err_and(|error| error.kind() == WouldBlock));
        assert_eq!(
            refused,
            Some(false),
            "a leased file asked through its folder, which the lease doesn't refuse: {read:?}"
        );

        let open = std::path::PathBuf::from(format!("/proc/self/fd/{}", found.as_raw_fd()));
        let read = within_five_seconds(move || super::btrfs_id_of(&found, &open));
        assert_eq!(
            read.as_ref()
                .map(|read| read.as_ref().map_err(std::io::Error::kind)),
            Some(Err(WouldBlock)),
            "a leased file named in a folder on another disk is reopened itself, and \
             refused within five seconds: {read:?}"
        );
        drop(held);
    }

    #[test]
    fn a_disk_is_read_only_by_its_mounts_line_only_where_its_folder_cant_be_written() {
        use super::read_only_by;
        let unasked = || -> Option<bool> { panic!("a folder that can be written asked /proc") };
        assert!(!read_only_by(false, &unasked), "a folder written through");
        // A disk read-only itself, a writable one through a read-only
        // mount, and a mount with no line, which is as its folder says.
        for (line, read_only) in [(Some(true), true), (Some(false), false), (None, true)] {
            assert_eq!(read_only_by(true, &|| line), read_only, "{line:?}");
        }
    }

    #[test]
    fn a_file_named_alone_is_in_the_working_folder() {
        use std::path::Path;
        fn folder(path: &str) -> Option<&Path> {
            super::folder_named(Path::new(path))
        }
        assert_eq!(folder("lone"), Some(Path::new(".")), "a name alone");
        assert_eq!(folder("./lone"), Some(Path::new(".")), "said so");
        assert_eq!(folder("/home/lone"), Some(Path::new("/home")), "a path");
        assert_eq!(folder("/"), None, "the root has no folder to ask");
    }

    /// What `read` gives, on a thread of its own, or nothing if it takes
    /// past five seconds, so a read that waits fails its case rather than
    /// hanging the run.
    fn within_five_seconds<T: Send + 'static>(
        read: impl FnOnce() -> T + Send + 'static,
    ) -> Option<T> {
        let (sent, heard) = std::sync::mpsc::channel();
        std::thread::spawn(move || sent.send(read()));
        heard.recv_timeout(std::time::Duration::from_secs(5)).ok()
    }

    /// Fails, saying so, unless `dir` is on Btrfs, so a case run with
    /// TMPDIR elsewhere doesn't blame the kernel.
    fn assert_on_btrfs(dir: &std::path::Path) {
        let stats = rustix::fs::statfs(dir).unwrap();
        assert!(
            super::is_btrfs(&stats),
            "{} isn't on Btrfs; set TMPDIR to a Btrfs folder",
            dir.display()
        );
    }
}
