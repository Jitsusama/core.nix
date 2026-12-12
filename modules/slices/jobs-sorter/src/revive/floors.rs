//! What a cgroup's own files say an ask of it could take of idle cache
//! without reaching under a floor: its figure, worked down the groups
//! inside it, what it holds above its own floors, and how often a soft
//! floor in it has been taken from. `src/revive.rs` says why each is
//! read, and `src/revive/each.rs` asks by them.

use super::asks::idle;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// How many groups deep under a group asked the walk goes. The unit's
/// own tree is four deep there (a slice, a slice of work, a quest's
/// slice, a scope) and a container's a few more; a group this deep
/// that still holds groups is walked no further, and all its idle
/// cache counts as kept by a floor, so what is left out is never
/// asked for.
pub(super) const DEEPEST: usize = 8;

/// How many groups one ask's walk reads in all, under every group
/// asked between them. Each costs four files read, a folder listed
/// and a look for a file in each folder there, on the thread whose
/// asks bring kswapd back, as memory is short; and any process of the
/// account may make groups under its own. The module's own notes
/// count 83 sessions open on one day and 33 of the account's daemons
/// on another (modules/slices/nixos.nix), and the sorter gives each
/// piece of work in the jobs' a scope of its own, so a few hundred
/// is an ordinary tree and this leaves it whole, where tens of
/// thousands would hold every ask back. How long a walk of that
/// many takes on a machine isn't known: each ask's line says how
/// long its own took, where that was over a tenth of a second. What
/// the walk doesn't reach counts as kept by a floor, as what lies
/// past [`DEEPEST`] does: the group it stops in, and each group over
/// that one, is asked for none of its idle cache at that ask, and a
/// group it never reaches is not asked. So a group is asked for less
/// by this, never for more.
pub(super) const WIDEST: usize = 512;

/// Linux's «no such device», which is taken for a group gone as «no
/// such file» is. Each read and each write here is one call that
/// opens a group's file and then acts on it. A group removed before
/// the open answers «no such file», so this could come only of a
/// group removed between the two, and that arm runs seldom if ever.
/// That the kernel answers so then is reasoned from how it retires
/// the files of a group it removes, and was asked of no kernel
/// here. Where it answers otherwise, the failure is said as any
/// other is, of a group that is there no more by the next ask.
const ENODEV: i32 = 19;

/// Whether `error` says the group a file or a folder was asked of is
/// there no more.
pub(super) fn gone(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(ENODEV)
}

/// Whether `error` is a refusal that doesn't pass while the sorter
/// runs: no leave, or words the kernel doesn't take. Any other
/// failure, of files open at once or of memory, may.
pub(super) fn lasting(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::InvalidInput
    )
}

/// Why a group's files gave no figure.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Unread {
    /// The group ended between being listed and being read, as work
    /// does all the time: it keeps no floor, and what it held stays in
    /// the count of the group over it.
    Gone,
    /// What couldn't be read, in a line's words.
    Why(String),
}

/// What a walk made of a group.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Weighed {
    /// What its `memory.stat` counts as surely idle, in bytes, with
    /// all the groups inside it.
    pub(super) idle: u64,
    /// How much of that an ask of it may take: its figure.
    pub(super) figure: u64,
    /// Whether groups past [`DEEPEST`] were left out.
    pub(super) deeper: bool,
    /// Whether the walk stopped at [`WIDEST`] groups read before it
    /// had read this one and all inside it.
    pub(super) past: bool,
}

/// The text of `file` in the group at `folder`.
fn text(folder: &Path, file: &str) -> Result<String, Unread> {
    fs::read_to_string(folder.join(file)).map_err(|error| failed(folder, file, &error))
}

/// What a read of `file` in the group at `folder` that failed with
/// `error` says of the group.
pub(super) fn failed(folder: &Path, file: &str, error: &io::Error) -> Unread {
    // A group counts its own memory while it has a memory.current;
    // with that gone the group is, whichever file was read last. A
    // file opened before the group ended says so of itself.
    let gone = match error.kind() {
        io::ErrorKind::NotFound => file == "memory.current" || !counts(folder),
        _ => error.raw_os_error() == Some(ENODEV),
    };
    if gone {
        Unread::Gone
    } else {
        Unread::Why(format!("its {file} can't be read: {error}"))
    }
}

/// Whether the group at `folder` counts its own memory: one with no
/// memory controller doesn't, keeps no floor, and is counted in the
/// group over it.
fn counts(folder: &Path) -> bool {
    folder.join("memory.current").is_file()
}

/// The bytes the one-number `file` of the group at `folder` says, or
/// none where it says `max`.
fn bytes(folder: &Path, file: &str) -> Result<Option<u64>, Unread> {
    let text = text(folder, file)?;
    match text.trim() {
        "max" => Ok(None),
        bytes => bytes
            .parse()
            .map(Some)
            .map_err(|_| Unread::Why(format!("its {file} says {bytes:?}, no count of bytes"))),
    }
}

/// What the group at `folder` holds above the greater of its floors,
/// the hard (`memory.min`) and the soft (`memory.low`), in bytes:
/// nothing where it holds less than the floor, or the floor is `max`,
/// which keeps all it holds.
pub(super) fn spare(folder: &Path) -> Result<u64, Unread> {
    let held = bytes(folder, "memory.current")?;
    let hard = bytes(folder, "memory.min")?;
    let soft = bytes(folder, "memory.low")?;
    Ok(match (held, hard, soft) {
        (Some(held), Some(hard), Some(soft)) => held.saturating_sub(hard.max(soft)),
        _ => 0,
    })
}

/// The groups inside the group at `folder` that count their own
/// memory, by path, in the order of their names.
fn listed(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut inside = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        // A cgroup's own files are passed over without a look at each.
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) && counts(&entry.path()) {
            inside.push(entry.path());
        }
    }
    inside.sort();
    Ok(inside)
}

/// The same, of a group being weighed.
fn inside(folder: &Path) -> Result<Vec<PathBuf>, Unread> {
    listed(folder).map_err(|error| {
        if gone(&error) {
            Unread::Gone
        } else {
            Unread::Why(format!("the groups inside it can't be listed: {error}"))
        }
    })
}

/// Weighs the group at `folder`, `depth` groups under the one asked,
/// while the ask's walk may `still` read so many groups, this one
/// among them.
///
/// A group with none inside may give the lesser of its idle cache and
/// what it holds above its own floors. A group with groups inside
/// counts its own idle cache, which takes in theirs and that of
/// groups since ended, less what the floors inside it keep: for each
/// group inside, its idle cache less its own figure, worked out the
/// same way. That is capped by what the group holds above its own
/// floors, which an ask of it doesn't see.
///
/// Every floor inside counts at its face value, on purpose, however
/// little the groups between it and the group asked back it. The
/// kernel protects a slice only as far as each slice above it is
/// protected (modules/slices/nixos.nix), so under a group that
/// backs none of a floor it may keep less than the floor says, and
/// the figure counts as kept what an ask could have had. That errs
/// one way only: the figure may ask too little there, which leaves
/// that cache to the plain part sooner, and never too much.
pub(super) fn weigh(folder: &Path, depth: usize, still: &mut usize) -> Result<Weighed, Unread> {
    let Some(left) = still.checked_sub(1) else {
        return Ok(Weighed {
            past: true,
            ..Weighed::default()
        });
    };
    *still = left;
    let spare = spare(folder)?;
    let idle = idle(&text(folder, "memory.stat")?).map_err(Unread::Why)?;
    let inside = inside(folder)?;
    if inside.is_empty() {
        return Ok(Weighed {
            idle,
            figure: idle.min(spare),
            ..Weighed::default()
        });
    }
    if depth >= DEEPEST {
        return Ok(Weighed {
            idle,
            deeper: true,
            ..Weighed::default()
        });
    }
    let mut kept = 0u64;
    let mut deeper = false;
    for group in inside {
        let under = match weigh(&group, depth + 1, still) {
            // What a group not read to its end keeps isn't known, and
            // is in this group's count, so all this one counts as
            // idle counts as kept.
            Ok(under) if under.past => {
                return Ok(Weighed {
                    idle,
                    deeper,
                    past: true,
                    ..Weighed::default()
                });
            }
            Ok(under) => under,
            Err(Unread::Gone) => continue,
            Err(Unread::Why(why)) => {
                let name = group.file_name().unwrap_or_default().to_string_lossy();
                return Err(Unread::Why(format!("{name} inside it: {why}")));
            }
        };
        kept = kept.saturating_add(under.idle.saturating_sub(under.figure));
        deeper |= under.deeper;
    }
    Ok(Weighed {
        idle,
        figure: idle.saturating_sub(kept).min(spare),
        deeper,
        past: false,
    })
}

/// How often a soft floor in the group at `folder`, or in a group
/// inside it, has been taken from by any reclaim: the `low` its
/// `memory.events` counts. Or why that can't be said.
pub(super) fn taken(folder: &Path) -> Result<u64, Unread> {
    text(folder, "memory.events")?
        .lines()
        .find_map(|line| line.strip_prefix("low "))
        .and_then(|count| count.trim().parse().ok())
        .ok_or_else(|| Unread::Why("its memory.events counts no low".to_owned()))
}

/// The groups directly under the group at `service` that count their
/// own memory, by name and path, in the order of their names; or why
/// they can't be listed.
pub(super) fn under(service: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let under = listed(service)?;
    Ok(under
        .into_iter()
        .filter_map(|path| Some((path.file_name()?.to_str()?.to_owned(), path)))
        .collect())
}

/// The least any of the group at `service` and the groups over it
/// holds above its own floors, in bytes, with the name of the group
/// that holds the least, none for the service itself; or, where the
/// floors of any of them can't be read, each such group by name,
/// the service first, with why. None of them sees its own floors in
/// an ask made inside it, so no ask of a group under the service
/// may be for more, and with one unread the least isn't known. The
/// climb ends at the first group that counts no memory of its own,
/// which is the root of the kernel's tree: a group counts its
/// memory only where each group over it does.
pub(super) fn headroom(service: &Path) -> Result<Least, Vec<(Option<String>, String)>> {
    let mut least: Option<Least> = None;
    let mut unread = Vec::new();
    for (height, group) in service.ancestors().enumerate() {
        if height > 0 && !counts(group) {
            break;
        }
        let name = (height > 0).then(|| {
            group
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        });
        match spare(group) {
            Ok(bytes) if least.as_ref().is_none_or(|least| bytes < least.bytes) => {
                least = Some(Least { bytes, name });
            }
            Ok(_) => {}
            Err(Unread::Gone) => {
                unread.push((name, "it counts no memory of its own".to_owned()));
            }
            Err(Unread::Why(why)) => unread.push((name, why)),
        }
    }
    match least {
        Some(least) if unread.is_empty() => Ok(least),
        _ => Err(unread),
    }
}

/// The least a chain of groups holds above its floors.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Least {
    /// In bytes.
    pub(super) bytes: u64,
    /// The group that holds it: none for the user's service itself,
    /// and the name of a group over it.
    pub(super) name: Option<String>,
}
