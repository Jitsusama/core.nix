//! Which filesystem a path is on, as its free space is shared, which is
//! how the daemons tell their filesystems apart. Walks stop at a change of
//! device, so they never cross into a mount; the walk that finds targets
//! goes on into a Btrfs subvolume, which `within` tells from a mount, and
//! `beneath` lets the guard open what it found there.

use std::io;
use std::os::fd::OwnedFd;
use std::path::Path;

/// What looks up the pool a path lies on: the machine's own call
/// (`pool`), or what a case hands a guard in its place.
pub type Lookup = std::sync::Arc<dyn Fn(&Path) -> io::Result<u64> + Send + Sync>;

/// What finds the file the filesystem a folder is on lives in: the
/// machine's own reading (`image_of`), or what a case hands a guard
/// in its place, since no case mounts a disk in a file.
pub type Image = std::sync::Arc<dyn Fn(&Path) -> Option<std::path::PathBuf> + Send + Sync>;

/// On Linux a Btrfs pool counts once, whatever subvolumes it holds.
#[cfg(target_os = "linux")]
pub fn pool(path: &Path) -> io::Result<u64> {
    crate::linux::pool(path)
}

/// The pool the open folder `held` is on, as `pool` gives one for a
/// path: asked of the handle, so a name aimed elsewhere since says
/// nothing of where it reads.
#[cfg(target_os = "linux")]
pub fn pool_held(held: &OwnedFd) -> io::Result<u64> {
    crate::linux::pool_held(held)
}

/// The sysfs directory of the Btrfs filesystem `path` is on, or none
/// where it's on another kind or there's no sysfs to read, as in a build
/// sandbox.
#[cfg(target_os = "linux")]
pub fn btrfs_sysfs(path: &Path) -> io::Result<Option<std::path::PathBuf>> {
    crate::linux::btrfs_sysfs(path)
}

/// Anywhere else no filesystem is Btrfs.
#[cfg(not(target_os = "linux"))]
pub fn btrfs_sysfs(_path: &Path) -> io::Result<Option<std::path::PathBuf>> {
    Ok(None)
}

/// The file the filesystem `path` is on lives in, when it's an image
/// mounted to discard (`backing::image`), as a cargo build disk is: what
/// it frees frees the disk that file lies on too. Read through `path`
/// alone: which disk the file lies on is for the caller to ask, of the
/// file.
#[cfg(target_os = "linux")]
pub fn image_of(path: &Path) -> Option<std::path::PathBuf> {
    use std::os::unix::fs::MetadataExt;
    let device = std::fs::metadata(path).ok()?.dev();
    let mountinfo = std::fs::read_to_string("/proc/self/mountinfo").ok()?;
    let numbers = (rustix::fs::major(device), rustix::fs::minor(device));
    crate::backing::image(Path::new("/sys/dev/block"), &mountinfo, numbers)
}

/// Anywhere else no image is counted as freeing another disk.
#[cfg(not(target_os = "linux"))]
pub fn image_of(_path: &Path) -> Option<std::path::PathBuf> {
    None
}

/// Whether a walk may go on from `parent` into `path`, a directory beneath
/// it with a device number of its own: on Linux, when it's a subvolume of
/// the same Btrfs pool, not mounted and not read-only. The work broker
/// clones each tree as a subvolume, and its builds are in it.
#[cfg(target_os = "linux")]
pub fn within(parent: &Path, path: &Path) -> bool {
    crate::linux::subvolume_within(parent, path)
}

/// Anywhere else a change of device is a mount, or an APFS volume, which
/// is mounted as one.
#[cfg(not(target_os = "linux"))]
pub fn within(_parent: &Path, _path: &Path) -> bool {
    false
}

/// Whether `child`, opened beneath `parent` with a device number of its
/// own, may be gone on into as `within` says of paths, so a target the
/// walk found in a subvolume can be opened to reclaim it.
#[cfg(target_os = "linux")]
pub fn beneath(parent: &OwnedFd, child: &OwnedFd) -> bool {
    crate::linux::subvolume_beneath(parent, child)
}

/// Anywhere else a change of device is a mount.
#[cfg(not(target_os = "linux"))]
pub fn beneath(_parent: &OwnedFd, _child: &OwnedFd) -> bool {
    false
}

/// Whether `child`, opened beneath `parent` with a device number of its
/// own, is a subvolume of the same filesystem reached through no mount,
/// writable or not: what a removal asks, which tells one it may not
/// write from one nobody can.
#[cfg(target_os = "linux")]
pub fn on_the_mount(parent: &OwnedFd, child: &OwnedFd) -> bool {
    crate::linux::subvolume_on_the_mount(parent, child)
}

/// Anywhere else a change of device is a mount.
#[cfg(not(target_os = "linux"))]
pub fn on_the_mount(_parent: &OwnedFd, _child: &OwnedFd) -> bool {
    false
}

/// A file's extents shared with other files, as where each lies on the
/// disk and its length: on Linux, as `FIEMAP` maps them.
#[cfg(target_os = "linux")]
pub fn shared_extents(file: &OwnedFd) -> Vec<(u64, u64)> {
    crate::linux::shared_extents(file)
}

/// Anywhere else a file's blocks are its own: APFS clones aren't mapped.
#[cfg(not(target_os = "linux"))]
pub fn shared_extents(_file: &OwnedFd) -> Vec<(u64, u64)> {
    Vec::new()
}

/// The APFS container a volume is in, by what it's mounted from: volume
/// `s<n>` of `/dev/disk<container>`, or a snapshot of one, as the sealed
/// system volume is. Its volumes share the container's free space, as a
/// Btrfs pool's subvolumes do, and its number has the same top bit set.
pub fn apfs_container(kind: &str, from: &str) -> Option<u64> {
    if kind != "apfs" {
        return None;
    }
    let rest = from.strip_prefix("/dev/disk")?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let container: u64 = rest[..digits].parse().ok()?;
    let slice = rest[digits..].strip_prefix('s')?;
    slice
        .starts_with(|c: char| c.is_ascii_digit())
        .then_some(container | 1 << 63)
}

/// How a machine names the folders on the way to a mount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// As a Mac does: a folder of its data volume by either of its
    /// two names, and any name whatever the case of its letters from
    /// A to Z, since a Mac's disk most often tells none apart.
    Mac,
    /// As a Linux machine does: each by its one name, as spelled.
    Linux,
}

impl Named {
    /// Whether two names are one to such a machine.
    fn alike(self, one: &std::ffi::OsStr, other: &std::ffi::OsStr) -> bool {
        match self {
            Self::Mac => one.eq_ignore_ascii_case(other),
            Self::Linux => one == other,
        }
    }
}

/// How this machine names them.
#[cfg(target_os = "macos")]
const NAMED: Named = Named::Mac;
#[cfg(target_os = "linux")]
const NAMED: Named = Named::Linux;

/// The names `path` passes from the root down, a `..` taking back the
/// name before it as the kernel does where no link lies on the way:
/// left in, a path spelled out of one folder and into a share was
/// found on no mount, and one spelled into a share and out again was
/// refused. A Mac reaches the folders of its data volume from its
/// root too, `/Users` and `/System/Volumes/Data/Users` being one
/// folder, so a path that goes on beneath that volume is named as
/// from the root.
fn names(path: &Path, named: Named) -> Vec<&std::ffi::OsStr> {
    let mut parts = Vec::new();
    for part in path.components() {
        match part {
            std::path::Component::Normal(name) => parts.push(name),
            std::path::Component::ParentDir => drop(parts.pop()),
            _ => {}
        }
    }
    let data = ["System", "Volumes", "Data"];
    let on_it = |(name, data): (&&std::ffi::OsStr, &str)| name.eq_ignore_ascii_case(data);
    let beneath = parts.len() > data.len() && parts.iter().zip(data).all(on_it);
    if beneath && named == Named::Mac {
        parts[data.len()..].to_vec()
    } else {
        parts
    }
}

/// The kinds of filesystem a Linux machine reads from a server, or
/// mounts only when a folder is first opened: an open of one may wait
/// for a server that is gone. One a program of the machine's serves,
/// as each of FUSE's is, is taken for such a one whatever it reads
/// from, since nothing says what that program waits on. The kernel
/// marks no mount as served, so a kind this doesn't name is taken for
/// the machine's own and opened.
const AWAY: [&str; 19] = [
    "nfs", "nfs4", "cifs", "smb3", "smbfs", "9p", "virtiofs", "ceph", "afs", "coda", "autofs",
    "fuse", "lustre", "beegfs", "gpfs", "orangefs", "pvfs2", "vboxsf", "prl_fs",
];

/// Each mount `mountinfo` lists, as `/proc/self/mountinfo` reads, in
/// its order: where it is mounted, and whether its filesystem is the
/// machine's own, which one of a kind among `AWAY` isn't. Read as
/// bytes: the kernel writes a place's name as it is but for its
/// spaces, and read as text, one mount at a name that is none left
/// the whole list unread and every count on the machine failing.
#[must_use]
pub fn mounts_of(mountinfo: &(impl AsRef<[u8]> + ?Sized)) -> Vec<(std::path::PathBuf, bool)> {
    let spaced = |byte: &u8| *byte == b' ';
    let each = |line: &[u8]| {
        // A mount's own fields, then a lone `-`, then its filesystem's:
        // a space within a path is written `\040`, so no field holds one.
        let on = crate::accounting::unescaped(line.split(spaced).nth(4)?);
        let mut filesystem = line
            .split(spaced)
            .skip_while(|field| *field != b"-".as_slice());
        let kind = filesystem.nth(1)?;
        let away = AWAY.iter().any(|away| away.as_bytes() == kind) || kind.starts_with(b"fuse.");
        Some((std::path::PathBuf::from(on), !away))
    };
    let lines = mountinfo.as_ref().split(|byte| *byte == b'\n');
    lines.filter_map(each).collect()
}

/// The mount among `mounts`, each given in the kernel's order by
/// where it is mounted and whether its filesystem is the machine's
/// own, that serves `path` from elsewhere: the first such one `path`
/// is on or under, its names matched as a machine that names them as
/// `named` does matches them, and no further: a mount taken for the
/// machine's own is opened. A mount another was since mounted over at
/// its own place is out of sight and serves nothing, as a folder
/// mounted when first opened is once what it waited for is mounted
/// there.
#[must_use]
pub fn served<'a>(
    mounts: &'a [(std::path::PathBuf, bool)],
    path: &Path,
    named: Named,
) -> Option<&'a Path> {
    let asked = names(path, named);
    let places: Vec<_> = mounts.iter().map(|(on, _)| names(on, named)).collect();
    let within = |on: &[&std::ffi::OsStr], path: &[&std::ffi::OsStr]| {
        let mut both = on.iter().zip(path);
        on.len() <= path.len() && both.all(|(on, ours)| named.alike(on, ours))
    };
    let serves = |at: usize| {
        let on = &places[at];
        let mut later = places[at + 1..].iter();
        let covered = later.any(|later| later.len() == on.len() && within(on, later));
        !mounts[at].1 && within(on, &asked) && !covered
    };
    let found = (0..mounts.len()).find(|at| serves(*at));
    found.map(|at| mounts[at].0.as_path())
}

/// Why a path on a mount served from elsewhere isn't opened, and the
/// mount.
#[derive(Debug)]
struct Away(std::path::PathBuf);

impl std::fmt::Display for Away {
    fn fmt(&self, said: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mount = self.0.display();
        write!(
            said,
            "it lies on {mount}, which is served from elsewhere, and the guard opens no such mount"
        )
    }
}

impl std::error::Error for Away {}

/// The refusal of a path on `mount`, which is served from elsewhere.
#[must_use]
pub fn away(mount: &Path) -> io::Error {
    io::Error::other(Away(mount.to_owned()))
}

/// Whether `error` refuses a path for lying on a mount served from
/// elsewhere: what lies there is on no disk of this machine's.
#[must_use]
pub fn is_away(error: &io::Error) -> bool {
    let inner = error.get_ref();
    inner.is_some_and(|inner| inner.downcast_ref::<Away>().is_some())
}

/// What the kernel failed with just now, as its refusal to list its
/// mounts.
#[cfg(target_os = "macos")]
fn unlisted() -> io::Error {
    let error = io::Error::last_os_error();
    io::Error::new(
        error.kind(),
        format!("the kernel wouldn't list its mounts: {error}"),
    )
}

/// The APFS container the filesystem `stat` tells of is in, where it
/// is in one.
#[cfg(target_os = "macos")]
fn container(stat: &rustix::fs::StatFs) -> Option<u64> {
    let text = |chars: &[libc::c_char]| -> String {
        let bytes: Vec<u8> = chars
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c.cast_unsigned())
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    apfs_container(&text(&stat.f_fstypename), &text(&stat.f_mntfromname))
}

/// The kernel's list of mounts as it last heard of each. The list asks
/// nothing of a mount, so one whose server is gone is answered for as
/// any other, where a question put to the mount itself would wait.
#[cfg(target_os = "macos")]
fn listed() -> io::Result<Vec<libc::statfs>> {
    // SAFETY: a mount's entry is numbers and bytes, and all noughts is
    // one.
    let unsaid = unsafe { std::mem::zeroed::<libc::statfs>() };
    let mut mounts = Vec::new();
    loop {
        // SAFETY: handed no buffer, the kernel only counts its mounts.
        let listed = unsafe { libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT) };
        let listed = usize::try_from(listed).map_err(|_| unlisted())?;
        // Room for a few made since they were counted.
        mounts.resize(listed + 8, unsaid);
        let room = std::mem::size_of_val(mounts.as_slice());
        let room = libc::c_int::try_from(room).unwrap_or(libc::c_int::MAX);
        // SAFETY: the kernel writes whole entries into no more of the
        // buffer than the room said.
        let filled = unsafe { libc::getfsstat(mounts.as_mut_ptr(), room, libc::MNT_NOWAIT) };
        let filled = usize::try_from(filled).map_err(|_| unlisted())?;
        // A list that fills its room may have left a mount out, and
        // one left out would be opened: it is asked for again.
        if filled < mounts.len() {
            mounts.truncate(filled);
            return Ok(mounts);
        }
    }
}

/// Where the kernel says `mount` is mounted, as bytes.
#[cfg(target_os = "macos")]
fn mounted_on(mount: &libc::statfs) -> Vec<u8> {
    let on = mount.f_mntonname.iter().take_while(|&&c| c != 0);
    on.map(|&c| c.cast_unsigned()).collect()
}

/// The APFS container of what is mounted at `path`, none where that
/// is in no container and so shares its room with nothing: read from
/// the kernel's list of mounts, which asks nothing of the mount.
///
/// # Errors
///
/// Where the kernel lists no mount at `path`, or won't list its mounts.
#[cfg(target_os = "macos")]
pub fn container_mounted(path: &Path) -> io::Result<Option<u64>> {
    use std::os::unix::ffi::OsStrExt;
    let mounts = listed()?;
    let named = path.as_os_str().as_bytes();
    let at = |mount: &&libc::statfs| mounted_on(mount) == named;
    // The last listed is the one in sight where one lies over another.
    match mounts.iter().rev().find(at) {
        Some(mount) => Ok(container(mount)),
        None => Err(io::Error::other(
            "a filesystem is mounted on it, and the machine lists no mount by its name",
        )),
    }
}

/// Each mount the kernel lists, by where it is mounted and whether its
/// filesystem is the machine's own, which the kernel says of one it
/// reads from a disk of the machine's.
///
/// # Errors
///
/// Where the kernel won't list its mounts.
#[cfg(target_os = "macos")]
pub fn mounts() -> io::Result<Vec<(std::path::PathBuf, bool)>> {
    use std::os::unix::ffi::OsStringExt;
    let own = libc::MNT_LOCAL.cast_unsigned();
    let each = |mount: &libc::statfs| {
        let on = std::ffi::OsString::from_vec(mounted_on(mount));
        (std::path::PathBuf::from(on), mount.f_flags & own != 0)
    };
    Ok(listed()?.iter().map(each).collect())
}

/// Each mount the kernel lists, by where it is mounted and whether its
/// filesystem is the machine's own, as `mounts_of` reads the kernel's
/// list of them.
///
/// # Errors
///
/// Where the kernel's list can't be read.
#[cfg(target_os = "linux")]
pub fn mounts() -> io::Result<Vec<(std::path::PathBuf, bool)>> {
    let unlisted = |error: io::Error| {
        let said = format!("the kernel wouldn't list its mounts: {error}");
        io::Error::new(error.kind(), said)
    };
    let listed = std::fs::read("/proc/self/mountinfo").map_err(unlisted)?;
    Ok(mounts_of(&listed))
}

/// Refuses a path on or under a mount served from elsewhere, as a
/// network's share or a folder mounted when first opened is, before
/// anything on the way to it is opened: an open of a mount whose
/// server is gone waits as long as the mount does. Read from the
/// kernel's list of mounts, which asks nothing of a mount.
///
/// # Errors
///
/// Where `path` is on such a mount, or the kernel won't list its
/// mounts.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn unserved(path: &Path) -> io::Result<()> {
    served(&mounts()?, path, NAMED).map_or(Ok(()), |mount| Err(away(mount)))
}

/// On macOS an APFS container counts once, whatever volumes it holds.
#[cfg(target_os = "macos")]
pub fn pool(path: &Path) -> io::Result<u64> {
    use std::os::unix::fs::MetadataExt;
    match container(&rustix::fs::statfs(path)?) {
        Some(container) => Ok(container),
        None => Ok(std::fs::metadata(path)?.dev()),
    }
}

/// The pool the open folder `held` is on, as `pool` gives one for a
/// path: asked of the handle, so a name aimed elsewhere since says
/// nothing of where it reads.
#[cfg(target_os = "macos")]
pub fn pool_held(held: &OwnedFd) -> io::Result<u64> {
    use std::os::unix::fs::MetadataExt;
    match container(&rustix::fs::fstatfs(held)?) {
        Some(container) => Ok(container),
        None => Ok(std::fs::File::from(held.try_clone()?).metadata()?.dev()),
    }
}

/// The folder or file `path` names, held without reading it and
/// through no link anywhere along the path: none for a path that is a
/// link or reached through one. Never waited on, where a pipe's open
/// would wait for a writer or a mount's for a server that is gone, and
/// nothing is fetched by it, where the open of a file kept elsewhere
/// would bring the file down.
///
/// # Errors
///
/// Where nothing is there, it is served or kept elsewhere, or it can't
/// be opened.
#[cfg(target_os = "macos")]
pub fn held_unlinked(path: &Path) -> io::Result<Option<OwnedFd>> {
    use crate::macos::fetching;
    use rustix::fs::{Mode, OFlags};
    unserved(path)?;
    let how = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOFOLLOW_ANY;
    match fetching::without(|| rustix::fs::open(path, how, Mode::empty()))? {
        Ok(held) => Ok(Some(held)),
        Err(rustix::io::Errno::LOOP) => Ok(None),
        Err(error) => Err(fetching::told(error)),
    }
}

/// The pool `path` is on where a count may go through it, read through
/// one handle taken without following a link: none for a path that is
/// a link or reached through one, as `crate::linux::placed` answers on
/// Linux.
///
/// # Errors
///
/// Where nothing is there, or it won't say its filesystem.
#[cfg(target_os = "macos")]
pub fn placed(path: &Path) -> io::Result<Option<u64>> {
    held_unlinked(path)?
        .map(|held| pool_held(&held))
        .transpose()
}

/// The pool `path` is on where a count may go through it, read through
/// one handle taken without following a link: none for a path that is
/// a link or reached through one. A path on a mount served from
/// elsewhere is refused before it is looked at, as `unserved` has it.
///
/// # Errors
///
/// Where nothing is there, it is served from elsewhere, or it won't
/// say its filesystem.
#[cfg(target_os = "linux")]
pub fn placed(path: &Path) -> io::Result<Option<u64>> {
    unserved(path)?;
    crate::linux::placed(path)
}

/// Anywhere else, the device.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn pool(path: &Path) -> io::Result<u64> {
    use std::os::unix::fs::MetadataExt;
    Ok(std::fs::metadata(path)?.dev())
}
