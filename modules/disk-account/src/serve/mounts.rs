//! The kernel's list of mounts (`/proc/self/mountinfo`) as the daemon
//! holds a disk to it: which mount a word names as it starts, and
//! whether a disk it serves is that mount still as it's read. A disk
//! is served by its path, and a path says nothing of what is mounted
//! there: one unmounted since is a folder of the disk beneath, and one
//! under a folder something was mounted over is a folder of that. So a
//! disk is held to its line of the list by the kernel's number for the
//! mount, which the line says and the path's own `statx` says too.
//!
//! What that holds is the two ends of a read: the mount the path
//! reaches just before the disk is read and just after. The read
//! between them goes by the path again, so a mount put over a folder
//! above it and taken off again within the one read isn't seen.

use std::io;
use std::path::{Path, PathBuf};

use disk_guard::linux::Reached;
use terminal_kit::{Exit, Failure};

use super::{Silent, numbered};

/// Why a disk named as it started has no record, as health says it:
/// the kernel no longer lists it as a mount. Its folder is then a
/// folder of the disk beneath, whose sizes, classes and budgets a
/// whole read would say under this one's key.
const UNMOUNTED: &str = "is no mount now";

/// Why it has none where the kernel's list of mounts won't read, or
/// the kernel won't say which mount its path reaches: the disk may be
/// a mount still, and nothing says so.
const UNLISTED: &str = "mount couldn't be checked";

/// Why it has none where the list names a mount at its path and the
/// path reaches another, or nothing: one is mounted over it or over a
/// folder above it, or it went as it was read.
const PARTED: &str = "isn't the mount at its path now";

/// How a mount came not to be the one its path reaches while it was
/// read, where the kernel's answer tells the two ways apart no more
/// than this.
const PUT_BY: &str = "it went or was hidden";

/// Whether `why` says a path reaches nothing, as the path of a mount
/// does where what is mounted over a folder above it holds no such
/// folder. Any other failure says nothing of where the path leads.
fn nowhere(why: &io::Error) -> bool {
    matches!(
        why.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// What reads the kernel's list of mounts, as the bytes it is. A
/// mount's path is bytes, which the kernel writes as they are but for
/// the few it escapes: read as text, one that is no text came back as
/// another name, which a mount named in text could then be taken for.
pub(super) type Mounts = dyn Fn() -> io::Result<Vec<u8>> + Send + Sync;

/// What reads which mount a path reaches, as the kernel numbers it.
pub(super) type Reaches = dyn Fn(&Path) -> io::Result<Reached> + Send + Sync;

/// Each mount `list` names: the kernel's number for it, a line's first
/// field, and where it is, its fifth, read back as the bytes it is.
fn lines(list: &[u8]) -> impl Iterator<Item = (u64, PathBuf)> + '_ {
    list.split(|byte| *byte == b'\n').filter_map(|line| {
        let mut fields = line.split(|byte| *byte == b' ');
        let number = std::str::from_utf8(fields.next()?).ok()?.parse().ok()?;
        let point = disk_guard::accounting::unescaped(fields.nth(3)?);
        Some((number, PathBuf::from(point)))
    })
}

/// The mount `word` names, as `list` spells where it is: the root, or
/// a line's fifth field. A folder within a mount names none, as one in
/// a home doesn't, nor does a Btrfs subvolume that isn't mounted of
/// itself, a link to a mount, or a path that isn't whole. What's
/// served, and so the record's key, is the kernel's spelling rather
/// than the word.
pub(super) fn mounted(list: &[u8], word: &str) -> Option<PathBuf> {
    let (asked, root) = (Path::new(word), Path::new("/"));
    if asked == root {
        return Some(root.to_owned());
    }
    lines(list)
        .map(|(_, point)| point)
        .find(|point| point == asked)
}

/// The mounts `named` as it started, each once, or `/` alone where it
/// names none. The root is a mount wherever it is, so a line that
/// names no other asks `mounts` for no list, as the unit's doesn't.
pub(super) fn served(named: &[String], mounts: &Mounts) -> Result<Vec<PathBuf>, Failure> {
    let wrongly = |what: String| Failure::new(Exit::Usage, what).try_this("disk-account --help");
    let root = Path::new("/");
    let list = if named.iter().all(|word| Path::new(word) == root) {
        Vec::new()
    } else {
        // A list that won't read says nothing of what is mounted, so
        // it's said as itself, and not as each word naming no mount.
        mounts().map_err(|why| {
            let unread = "the kernel's list of mounts won't read, so no mount named can be checked";
            Failure::new(Exit::Failed, unread).because(why.to_string())
        })?
    };
    let mut disks = Vec::new();
    for word in named {
        let Some(disk) = mounted(&list, word) else {
            return Err(wrongly(format!(
                "{word} is no mount: disk-account serves a disk by where it's mounted"
            )));
        };
        // A key's place ends at its second `:` to whoever reads keys
        // (daemon-serve's `place_of`), so a watch of such a mount's
        // place was looked for and never told.
        if disk.to_string_lossy().contains(':') {
            return Err(wrongly(format!(
                "{word} holds a `:`, where a record's key ends its place: disk-account \
                 serves no disk mounted there, nor the others named with it, until it's \
                 mounted at a path with none or left unnamed"
            )));
        }
        if !disks.contains(&disk) {
            disks.push(disk);
        }
    }
    if disks.is_empty() {
        disks.push(root.to_owned());
    }
    Ok(disks)
}

/// The mount `disk` is, where it's one still: `list`, the kernel's
/// list as it was just read, names a mount at its path, and the path
/// `reaches` one the list names there. Which line at a path is the
/// mount on top isn't read from the list's order, which is the order
/// the mounts were made in: the path says which it reaches, and a
/// line it doesn't reach is one hidden. The root is a mount wherever
/// it is, whatever the list says, and has no number to hold it to.
pub(super) fn held(
    list: &io::Result<Vec<u8>>,
    reaches: &Reaches,
    disk: &Path,
) -> Result<Option<Reached>, Silent> {
    if disk == Path::new("/") {
        return Ok(None);
    }
    let unlisted = |about: &str, why: &io::Error| Silent {
        said: numbered(UNLISTED, why),
        logged: format!("{about}: {why}"),
    };
    let list = list
        .as_ref()
        .map_err(|why| unlisted("the kernel's list of mounts won't read", why))?;
    let mut at = lines(list).filter(|(_, point)| point == disk).peekable();
    if at.peek().is_none() {
        return Err(Silent {
            said: UNMOUNTED.to_owned(),
            logged: format!("{UNMOUNTED}: what's read there is the disk beneath"),
        });
    }
    match reaches(disk) {
        Ok(found) if at.any(|(number, _)| number == found.listed) => Ok(Some(found)),
        Ok(_) => Err(Silent {
            said: PARTED.to_owned(),
            logged: format!("{PARTED}: what's read there is a folder of another mount"),
        }),
        Err(why) if nowhere(&why) => Err(Silent {
            said: PARTED.to_owned(),
            logged: format!("{PARTED}: its path reaches nothing under another mount"),
        }),
        Err(why) => Err(unlisted("the mount its path reaches isn't said", &why)),
    }
}

/// Whether `disk`, read whole since `held` answered `mount` for it, is
/// that mount still: one that went while it was read was read, from
/// then on, as the disk beneath. One that went and was mounted again
/// meanwhile is given its old number in the list, and is told by the
/// number the kernel gives no mount twice, where it says one.
pub(super) fn kept(reaches: &Reaches, disk: &Path, mount: Option<Reached>) -> Result<(), Silent> {
    let Some(mount) = mount else {
        return Ok(());
    };
    let went = |how: &str| Silent {
        said: PARTED.to_owned(),
        logged: format!("{PARTED}: {how} as it was read, so what was read isn't kept"),
    };
    match reaches(disk) {
        Ok(found) if found == mount => Ok(()),
        Ok(found) if found.listed == mount.listed => Err(went("it went and was mounted again")),
        // Another mount, or nothing, is what a path reaches whose
        // mount went, and what one reaches whose mount is there still
        // under another put over it or over a folder above it.
        Ok(_) => Err(went(PUT_BY)),
        Err(why) if nowhere(&why) => Err(went(PUT_BY)),
        Err(why) => Err(Silent {
            said: numbered(UNLISTED, &why),
            logged: format!(
                "the mount its path reaches isn't said once it was read, so what was read \
                 isn't kept: {why}"
            ),
        }),
    }
}
