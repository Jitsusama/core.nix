//! A disk's account: where its bytes are, by what the filesystem itself
//! says of them rather than by adding files' sizes up.
//!
//! Adding sizes up counts a run of the disk once for every file that
//! shares it, and counts nothing of what no file holds: on 9 December the
//! sizes on one Btrfs disk came to about six times what it stored, and
//! 56 GB of it was in metadata chunks cut when its folders were many and
//! since half emptied, which no file's size shows and no delete gives
//! back. So the account opens with the disk's own lines, which sum to its
//! size: on Btrfs, what each kind of chunk stores, the room its chunks
//! hold empty and what no chunk holds yet.
//!
//! Under them the stored data is divided by class, each class in the
//! bytes that are its own (what deleting it gives back) and those it
//! shares. What no class has counted is said as its own line, never left
//! out, so the classes, what they share between them and it always sum
//! to what's stored. The classes are the machine's to declare, and the
//! machine's guard counts them (`crate::counting`) and keeps what it
//! found for any account to read; until it has, swap files are the one
//! class, which the kernel names. How much of one was in use at its most
//! each day is `crate::swap`'s to keep.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// One kind of chunk on a Btrfs filesystem (data, metadata or system), in
/// bytes of the device, every copy its profile keeps counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chunks {
    /// What the chunks cut for this kind take of the device.
    pub cut: u64,
    /// What's stored in them.
    pub stored: u64,
}

impl Chunks {
    /// The room these chunks hold that nothing is stored in: only what's
    /// of their kind can fill it.
    #[must_use]
    pub fn empty(self) -> u64 {
        self.cut.saturating_sub(self.stored)
    }

    fn json(self) -> Value {
        json!({
            "chunks_bytes": self.cut,
            "stored_bytes": self.stored,
            "empty_bytes": self.empty(),
        })
    }
}

/// A Btrfs filesystem's own lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pool {
    /// The size of its devices together.
    pub devices: u64,
    pub data: Chunks,
    pub metadata: Chunks,
    pub system: Chunks,
}

impl Pool {
    /// Device space no chunk holds yet, which any kind may still be cut
    /// from.
    #[must_use]
    pub fn unallocated(&self) -> u64 {
        self.devices
            .saturating_sub(self.data.cut)
            .saturating_sub(self.metadata.cut)
            .saturating_sub(self.system.cut)
    }
}

/// One number from sysfs.
fn number(path: &Path) -> io::Result<u64> {
    let text = fs::read_to_string(path)?;
    text.trim().parse().map_err(|_| {
        let what = format!("{} isn't a number: {text:?}", path.display());
        io::Error::new(io::ErrorKind::InvalidData, what)
    })
}

/// A Btrfs filesystem's lines, from its sysfs directory
/// (`/sys/fs/btrfs/<fsid>`), which any account may read.
pub fn pool(sysfs: &Path) -> io::Result<Pool> {
    let mut devices = 0;
    for device in fs::read_dir(sysfs.join("devices"))? {
        // The block device's size, in 512-byte sectors whatever its own.
        devices += number(&device?.path().join("size"))? * 512;
    }
    let chunks = |kind: &str| -> io::Result<Chunks> {
        let kind = sysfs.join("allocation").join(kind);
        Ok(Chunks {
            cut: number(&kind.join("disk_total"))?,
            stored: number(&kind.join("disk_used"))?,
        })
    };
    Ok(Pool {
        devices,
        data: chunks("data")?,
        metadata: chunks("metadata")?,
        system: chunks("system")?,
    })
}

/// A swap file the kernel swaps to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swap {
    pub path: PathBuf,
    /// What it holds of the disk: a swap file has no holes and shares
    /// nothing, or the kernel refuses it.
    pub bytes: u64,
    /// How much of it holds swapped memory now.
    pub used: u64,
}

/// The swap files `/proc/swaps` lists, a partition left out: that's a
/// device of its own, none of a filesystem's bytes.
#[must_use]
pub fn swap_files(swaps: &str) -> Vec<Swap> {
    swaps
        .lines()
        .skip(1)
        .filter_map(|line| {
            // The name, the type, and the size and what's in use in KiB; a
            // space in a name is written `\040`, so no field holds one.
            let mut fields = line.split_whitespace();
            let (name, kind) = (fields.next()?, fields.next()?);
            let mut bytes = || fields.next()?.parse::<u64>().ok()?.checked_mul(1024);
            (kind == "file").then_some(Swap {
                path: PathBuf::from(unescaped(name)),
                bytes: bytes()?,
                used: bytes()?,
            })
        })
        .collect()
}

/// A name as the kernel wrote it, in its list of swap files or of
/// mounts, each `\` and three octal digits read back as the byte they
/// stand for. It takes text or bytes: the kernel writes a name's other
/// bytes as they are, so one that is no text is only whole as bytes.
#[must_use]
pub fn unescaped(name: &(impl AsRef<[u8]> + ?Sized)) -> std::ffi::OsString {
    use std::os::unix::ffi::OsStringExt;
    let bytes = name.as_ref();
    let mut read = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escaped = (bytes[at] == b'\\')
            .then(|| bytes.get(at + 1..at + 4))
            .flatten()
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 8).ok());
        if let Some(byte) = escaped {
            read.push(byte);
            at += 4;
        } else {
            read.push(bytes[at]);
            at += 1;
        }
    }
    std::ffi::OsString::from_vec(read)
}

/// One thing in a class that counts each folder in its roots apart, as
/// a work tree or a quest's scratch is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    /// The bytes only it holds, and those something else holds too.
    pub own: u64,
    pub shared: u64,
    /// Of both, the bytes nothing reads, as `Counted::unread` says them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<u64>,
}

/// One class of what a disk stores.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Class {
    pub name: String,
    /// The bytes only this class holds: what deleting it gives back.
    pub own: u64,
    /// The bytes it holds that something outside it holds too.
    pub shared: u64,
    /// Of both, the bytes nothing reads, as `Counted::unread` says them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<u64>,
    /// Where it is.
    pub roots: Vec<PathBuf>,
    /// Who makes it and what it's for, as the machine declared.
    #[serde(default)]
    pub made_by: String,
    #[serde(default)]
    pub what_for: String,
    /// Which part of the machine's disk it is, as the machine declared:
    /// left out where it said none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub part: String,
    /// Each folder in its roots, where it counts them apart, the one
    /// holding most of its own first.
    #[serde(default)]
    pub items: Vec<Item>,
}

/// The class swap files are counted in.
pub const SWAP: &str = "swap files";

/// What's counted of files under no class's root.
pub const NO_CLASS: &str = "in no class";

/// Whether `word` names no place: it holds no `/`, which every path
/// does. A record of the account tells a word only where this holds,
/// and the config check refuses a declared word where it doesn't, so
/// the disk-account daemon and the check read the one rule here and a
/// word one takes is a word the other tells.
#[must_use]
pub fn names_no_place(word: &str) -> bool {
    !word.contains('/')
}

/// Refuses a word a machine declares for its account, `what` it is,
/// that holds a `/`. The account says a class's name, a store kind's
/// name and who makes each and what it's for beside its bytes, and the
/// disk-account daemon's records tell them on, but tell no path, so a
/// word that holds a `/` reaches a page as nothing with nothing saying
/// why. Refused where it's declared, the reason is said as the machine
/// is built, on every machine and not only one that runs that daemon,
/// so a machine that comes to run it has no word to mend first.
pub(crate) fn told_whole(what: &str, word: &str) -> Result<(), String> {
    if !names_no_place(word) {
        return Err(format!(
            "{what}, {word:?}, holds a `/`, and a record of the account tells a word \
             that holds one as nothing, since a path does: say it without one"
        ));
    }
    Ok(())
}

/// A disk as the machine's guard counted it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Counted {
    /// Which disk, as `crate::pool::pool` numbers it.
    pub disk: u64,
    /// When the count ended, in wall seconds.
    pub at: f64,
    pub classes: Vec<Class>,
    /// The runs more than one class names, counted once.
    pub between: u64,
    /// The bytes the disk keeps that nothing reads: a run is held whole
    /// while any part of it is read, so a file rewritten a page at a
    /// time keeps the run each page was in until its last page goes.
    /// Each run's are counted once here, and to every class and item
    /// that names the run. None in a count kept by a guard from before
    /// it read them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<u64>,
    /// How many runs it holds, and how many subvolumes; how many of
    /// those the count read, the rest unchanged since one before. A
    /// count made by walking says its files, its roots and how many of
    /// those it could read.
    pub runs: u64,
    pub subvolumes: usize,
    pub read: usize,
    /// How long the count took, what it read from the disk where the
    /// kernel says, and what the runs it keeps take.
    pub seconds: f64,
    pub disk_read: Option<u64>,
    pub kept_bytes: u64,
    /// What the count has to say of the declaration: each root it took
    /// as none for a reason its machine can mend.
    #[serde(default)]
    pub notes: Vec<String>,
    /// A path of the disk a count made by walking walked, by which an
    /// account tells that disk from another its number has come to:
    /// the topmost folder above the path the count was asked of that
    /// is on the same disk, which any account reaches. None in a count
    /// of a disk's trees, whose number is its filesystem's own, and in
    /// a walked count kept before this was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub walked_of: Option<PathBuf>,
    /// Whether the count met all it was asked of. Not so for a walk
    /// that left a root unread, couldn't read something beneath one or
    /// came to the most a walk keeps in mind, nor for a count of a
    /// disk's trees that left a root out as a link or read a disk it
    /// couldn't write to: its classes then hold more than it says,
    /// and its notes say what. Written only where
    /// it isn't, so a count kept before this was said reads as whole:
    /// a `bool` clones to itself, which leaves a true one out.
    #[serde(default = "whole", skip_serializing_if = "Clone::clone")]
    pub whole: bool,
    /// Whether the count was told to end before it had read all it
    /// was asked of, as at the end of the time its machine gives a
    /// count: it is then no whole count, holds what was read until
    /// then, and is kept apart from the counts that ran to their end
    /// (`KEPT_ENDED`). Written only where it was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ended: bool,
}

/// What a count kept before it said whether it was whole reads as.
const fn whole() -> bool {
    true
}

/// The file the machine's guard keeps its counts in, in its state
/// folder, for any account to read.
pub const KEPT: &str = "account.json";

/// The counts kept in the state folder `state`: none where there's no
/// file or one that won't read, since a count not kept is one not made.
#[must_use]
pub fn kept(state: &Path) -> Vec<Counted> {
    crate::state::load(&state.join(KEPT))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// The file held locked while the counts kept are read, changed and
/// written again, so two disks counted at once each keep theirs.
const KEEPING: &str = "account.lock";

/// The file the machine's guard keeps a count told to end in, in its
/// state folder, for any account to read: what was read of a disk by
/// then, beside the count kept of that disk, whose place it never
/// takes. A part holds the classes a walk came to first and little of
/// the rest, so read where a count is it would say a disk nearly
/// empty, to a budget as to a person.
pub const KEPT_ENDED: &str = "account-ended.json";

/// The counts told to end that are kept in the state folder `state`,
/// one a disk: none where there's no file or one that won't read.
#[must_use]
pub fn kept_ended(state: &Path) -> Vec<Counted> {
    crate::state::load(&state.join(KEPT_ENDED))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Keeps `counted` in the state folder `state`, in place of the count
/// kept of the same disk, and lets go of each count made thirty days or
/// more before it: of a disk gone since. A count told to end is kept
/// among the parts instead, in place of the part kept of the same
/// disk, and the count kept of that disk stays as it is; a count that
/// ran to its end lets the disk's part go, which is older than it.
pub fn keep(state: &Path, counted: Counted) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut keeping = fs::OpenOptions::new();
    keeping.create(true).append(true).mode(0o600);
    let lock = keeping.open(state.join(KEEPING))?;
    // Held until this returns; the kernel lets it go however that is.
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive)?;
    let kept_for = crate::counting::KEPT_FOR.as_secs_f64();
    let (disk, at) = (counted.disk, counted.at);
    let stays = |other: &Counted| other.disk != disk && at - other.at < kept_for;
    let parts = kept_ended(state);
    let mut left: Vec<Counted> = parts.iter().filter(|part| stays(part)).cloned().collect();
    if counted.ended {
        left.push(counted);
    } else {
        let mut all = kept(state);
        all.retain(stays);
        all.push(counted);
        crate::state::share(&state.join(KEPT), &all)?;
    }
    if left.is_empty() && !parts.is_empty() {
        fs::remove_file(state.join(KEPT_ENDED))?;
    } else if left != parts {
        crate::state::share(&state.join(KEPT_ENDED), &left)?;
    }
    Ok(())
}

/// What an account says of a disk a count of which was told to end
/// since the count it says, or with none kept: where what that one
/// read is.
#[must_use]
pub fn apart() -> String {
    format!(
        "What a count of this disk had read when it was told to end, since any count said \
         here, is kept apart in {KEPT_ENDED} beside the counts, and isn't said here"
    )
}

/// What an account says in place of a walked count kept under its
/// disk's number that was asked of `of`, which isn't found on that
/// disk now.
#[must_use]
pub fn set_aside(of: &Path) -> String {
    format!(
        "A count kept under this disk's number was made of the disk {} was on, which isn't \
         found on this one now, so it isn't said: root can count this disk with --count",
        of.display()
    )
}

/// The disk `path` is on, asked through no link where the machine can
/// ask so: none for a path that is a link or reached through one.
#[cfg(target_os = "linux")]
fn placed(path: &Path) -> io::Result<Option<u64>> {
    crate::linux::placed(path)
}

/// The disk `path` is on, by its name.
#[cfg(not(target_os = "linux"))]
fn placed(path: &Path) -> io::Result<Option<u64>> {
    crate::pool::pool(path).map(Some)
}

/// A disk's account.
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    /// The path it was asked of.
    pub path: PathBuf,
    /// The filesystem's size, and what an unprivileged writer may still
    /// use of it: what the guard's bands are read from.
    pub size: u64,
    pub free: u64,
    /// Its own lines on Btrfs; none on another kind.
    pub pool: Option<Pool>,
    /// The swap files on it, which its swap class counts.
    pub swap: Vec<Swap>,
    pub classes: Vec<Class>,
    /// The runs more than one class names, counted once.
    pub between: u64,
    /// The bytes the disk keeps that nothing reads, where the count
    /// says them.
    pub unread: Option<u64>,
    /// When the machine's guard counted the classes, where it has, and
    /// what that count had to say of the declaration; or, with no
    /// count said, that one kept under this disk's number is set aside.
    pub counted_at: Option<f64>,
    pub notes: Vec<String>,
}

impl Account {
    /// The account of the filesystem `path` is on, its swap files taken
    /// from `swaps`, the kernel's list (`/proc/swaps`), and its classes
    /// from what the machine's guard kept in `counts`, where it counted
    /// this disk.
    pub fn read(path: &Path, swaps: &Path, counts: &Path) -> io::Result<Account> {
        let space = crate::sys::space(path)?;
        let pool = crate::pool::btrfs_sysfs(path)?
            .map(|sysfs| pool(&sysfs))
            .transpose()?;
        // A machine that swaps to no file, or keeps no such list as a Mac
        // doesn't, has no swap file to count: the class is then left out.
        let listed = fs::read_to_string(swaps).unwrap_or_default();
        let here = crate::pool::pool(path)?;
        let swap: Vec<Swap> = swap_files(&listed)
            .into_iter()
            .filter(|swap| crate::pool::pool(&swap.path).is_ok_and(|on| on == here))
            .collect();
        // A count of a disk's trees is kept under its filesystem's own
        // id. A walked count is kept under its device's number, which a
        // restart can hand to another disk, so it is this disk's only
        // while the path it was asked of is found here; one that isn't
        // is set aside, and the account says so in its place. On Linux
        // the path is asked through no link, as the walk that made the
        // count went through none: whoever owns a folder on the way to
        // it would otherwise say which disk's count this is.
        let here_still = |of: &PathBuf| placed(of).is_ok_and(|on| on == Some(here));
        let numbered = kept(counts).into_iter().find(|count| count.disk == here);
        let (counted, aside) = match numbered {
            Some(count) if count.walked_of.as_ref().is_none_or(here_still) => (Some(count), None),
            other => (None, other.and_then(|count| count.walked_of)),
        };
        let (between, counted_at) = counted
            .as_ref()
            .map_or((0, None), |count| (count.between, Some(count.at)));
        let unread = counted.as_ref().and_then(|count| count.unread);
        let (mut classes, mut notes) =
            counted.map_or_else(Default::default, |count| (count.classes, count.notes));
        notes.extend(aside.map(|of| set_aside(&of)));
        // A part is this disk's as a count is, and said only where it
        // is the newer.
        let since = |part: &Counted| counted_at.is_none_or(|at| part.at > at);
        let parted = |part: &Counted| {
            part.disk == here && part.walked_of.as_ref().is_none_or(here_still) && since(part)
        };
        if kept_ended(counts).iter().any(parted) {
            notes.push(apart());
        }
        // A count places swap files itself; with none, the kernel's list
        // says what they hold.
        if !swap.is_empty() && !classes.iter().any(|class| class.name == SWAP) {
            classes.push(Class {
                name: SWAP.to_owned(),
                own: swap.iter().map(|swap| swap.bytes).sum(),
                roots: swap.iter().map(|swap| swap.path.clone()).collect(),
                ..Class::default()
            });
        }
        Ok(Account {
            path: path.to_owned(),
            size: space.total,
            free: space.free,
            pool,
            swap,
            classes,
            between,
            unread,
            counted_at,
            notes,
        })
    }

    /// What the guard counts as used: all that isn't free for files.
    #[must_use]
    pub fn used(&self) -> u64 {
        self.size.saturating_sub(self.free)
    }

    /// The disk's own lines, which sum to its size: on Btrfs its devices'
    /// size by what each kind of chunk stores and holds empty, anywhere
    /// else what's used and what's free.
    #[must_use]
    pub fn lines(&self) -> Vec<(&'static str, u64)> {
        let Some(pool) = self.pool else {
            return vec![("used", self.used()), ("free for files", self.free)];
        };
        vec![
            ("data stored", pool.data.stored),
            ("data chunks' empty room", pool.data.empty()),
            ("metadata stored", pool.metadata.stored),
            ("metadata chunks' empty room", pool.metadata.empty()),
            ("system chunks", pool.system.cut),
            ("unallocated", pool.unallocated()),
        ]
    }

    /// What the classes divide: the data a Btrfs disk stores, or all
    /// that's used on another kind.
    #[must_use]
    pub fn divided(&self) -> u64 {
        self.pool
            .map_or_else(|| self.used(), |pool| pool.data.stored)
    }

    /// What no class has counted, the remainder the account never hides:
    /// what's stored less each class's own and, once, what they share
    /// between them. Nothing where a count older than the disk's lines
    /// found more than is stored now.
    #[must_use]
    pub fn uncounted(&self) -> u64 {
        let own: u64 = self.classes.iter().map(|class| class.own).sum();
        self.divided().saturating_sub(own + self.between)
    }

    /// The account as `disk-guard.account/2`.
    #[must_use]
    pub fn json(&self) -> Value {
        let lines: Vec<Value> = self
            .lines()
            .into_iter()
            .map(|(name, bytes)| json!({"name": name, "bytes": bytes}))
            .collect();
        let classes: Vec<Value> = self
            .classes
            .iter()
            .map(|class| {
                let roots: Vec<String> = class
                    .roots
                    .iter()
                    .map(|root| root.to_string_lossy().into_owned())
                    .collect();
                let items: Vec<Value> = class
                    .items
                    .iter()
                    .map(|item| {
                        let said = json!({
                            "name": item.name,
                            "own_bytes": item.own,
                            "shared_bytes": item.shared,
                        });
                        with_unread(said, item.unread)
                    })
                    .collect();
                let said = json!({
                    "name": class.name,
                    "own_bytes": class.own,
                    "shared_bytes": class.shared,
                    "roots": roots,
                    "made_by": class.made_by,
                    "for": class.what_for,
                    "items": items,
                });
                with_unread(said, class.unread)
            })
            .collect();
        let swap: Vec<Value> = self
            .swap
            .iter()
            .map(|swap| {
                json!({
                    "path": swap.path.to_string_lossy(),
                    "bytes": swap.bytes,
                    "used_bytes": swap.used,
                })
            })
            .collect();
        let btrfs = self.pool.map(|pool| {
            json!({
                "devices_bytes": pool.devices,
                "unallocated_bytes": pool.unallocated(),
                "data": pool.data.json(),
                "metadata": pool.metadata.json(),
                "system": pool.system.json(),
            })
        });
        let said = json!({
            "schema": "disk-guard.account/2",
            "path": self.path.to_string_lossy(),
            "size_bytes": self.size,
            "free_bytes": self.free,
            "used_bytes": self.used(),
            "lines": lines,
            "btrfs": btrfs,
            "divided_bytes": self.divided(),
            "classes": classes,
            "counted_at": self.counted_at,
            "count_notes": self.notes,
            "shared_between_classes_bytes": self.between,
            "uncounted_bytes": self.uncounted(),
            "swap_files": swap,
        });
        with_unread(said, self.unread)
    }
}

/// The key the account says the bytes kept and read by nothing under.
const UNREAD: &str = "kept_unread_bytes";

/// `said` with what it keeps that nothing reads, where a count said
/// it: a count from before a guard read them says nothing of them, and
/// the key is left out rather than said as none.
fn with_unread(mut said: Value, unread: Option<u64>) -> Value {
    if let (Some(said), Some(unread)) = (said.as_object_mut(), unread) {
        said.insert(UNREAD.to_owned(), json!(unread));
    }
    said
}
