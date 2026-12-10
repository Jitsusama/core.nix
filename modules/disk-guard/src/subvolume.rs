//! What a Btrfs subvolume itself says of when anything in it last changed,
//! so a folder that is one is sized again only once something in it did.
//! On 8 December four measures of what holds the disks read 98 GB in 58
//! minutes, each sizing all 2,032 places afresh, though of the 1,183 that
//! were subvolumes of their own, as every tree a broker clones is, 48 had
//! changed within a day.
//!
//! Btrfs notes each change to a file or a folder in its subvolume's own
//! record as it is made, in memory, before any commit: the transaction it
//! was made in and the time. A size never crosses into another subvolume,
//! so the record of the one a folder lies in says exactly whether the
//! folder's size can have changed. A subvolume nested in it has a record
//! of its own, and what changes there moves only that.
//!
//! The record moves only with a change that stamps a file's times, and a
//! second write to one file within the same tick of the kernel's clock
//! stamps nothing new until its blocks are written out. So a record
//! younger than `sizes::SETTLED` is no stamp yet, as with a folder's own
//! times. A machine that went down hard replays what was synced without
//! moving the record, so a stamp says nothing across boots: who keeps
//! one keeps the boot it was read in beside it (`boot`).
//!
//! A folder that is the top of a subvolume holding no other has its whole
//! tree in that one record, so `whole` dates it with one question where
//! `sizes::stamp` lists every folder two levels down. On 8 December a
//! survey that spared 1,690 work trees still read 2.3 GB, and the marks'
//! hourly walk 1.4 GB, nearly all of it stamping trees nothing had
//! changed.

use serde::{Deserialize, Serialize};

/// Which subvolume a folder lies in, by its id in its filesystem, which
/// no later subvolume there is given again, and the last change Btrfs
/// noted in it: the transaction and the time, as seconds since 1970 and
/// the nanoseconds past them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
    pub id: u64,
    pub transaction: u64,
    pub seconds: u64,
    pub nanos: u32,
}

/// The bytes of `struct btrfs_ioctl_get_subvol_info_args`.
pub const INFO: usize = 504;

impl Stamp {
    /// The stamp in a `struct btrfs_ioctl_get_subvol_info_args` the
    /// kernel filled: `treeid` first, `ctransid` after the name, three
    /// ids, the flags and three UUIDs, and `ctime` after the four
    /// transaction ids, as a u64 of seconds and a u32 of nanoseconds.
    #[must_use]
    pub fn read(info: &[u8; INFO]) -> Self {
        let word = |at: usize| {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&info[at..at + 8]);
            u64::from_ne_bytes(bytes)
        };
        let mut nanos = [0u8; 4];
        nanos.copy_from_slice(&info[384..388]);
        Self {
            id: word(0),
            transaction: word(344),
            seconds: word(376),
            nanos: u32::from_ne_bytes(nanos),
        }
    }

    /// Whether it names a subvolume and a change. Btrfs numbers no
    /// subvolume 0 and no transaction 0, so a record with either is one
    /// the kernel left unfilled, which would read as a subvolume at rest
    /// for good, or one of a subvolume it never noted a change in, which
    /// holds little to walk.
    #[must_use]
    pub fn named(&self) -> bool {
        self.id != 0 && self.transaction != 0
    }

    /// When it last changed, in wall seconds, as `sizes::stamp` dates an
    /// entry: not a number while the change is too fresh at `now` to
    /// tell from one to come, or names a time no clock reaches.
    #[must_use]
    pub fn changed(&self, now: f64) -> f64 {
        match i64::try_from(self.seconds) {
            Ok(seconds) if self.settled(now) => crate::units::wall(seconds, i64::from(self.nanos)),
            _ => f64::NAN,
        }
    }

    /// Whether the change it names was long enough before `now`, in wall
    /// seconds, that another since would have moved it. One ahead of now,
    /// the clock set back since, never is.
    #[must_use]
    pub fn settled(&self, now: f64) -> bool {
        let Ok(seconds) = i64::try_from(self.seconds) else {
            return false;
        };
        crate::units::wall(seconds, i64::from(self.nanos)) <= now - crate::sizes::SETTLED
    }
}

/// `BTRFS_IOC_GET_SUBVOL_INFO`, `_IOR(0x94, 60, struct
/// btrfs_ioctl_get_subvol_info_args)`: the record of the subvolume an open
/// file or folder lies in. Any account that can open the folder may ask.
#[cfg(target_os = "linux")]
const BTRFS_IOC_GET_SUBVOL_INFO: libc::c_ulong = 0x81f8_943c;

/// `BTRFS_IOC_GET_SUBVOL_ROOTREF`, `_IOWR(0x94, 61, struct
/// btrfs_ioctl_get_subvol_rootref_args)`: the subvolumes lying straight
/// in the one an open folder lies in, 255 at a time from the id asked
/// from. Any account that can open the folder may ask.
#[cfg(target_os = "linux")]
const BTRFS_IOC_GET_SUBVOL_ROOTREF: libc::c_ulong = 0xd000_943d;

/// The bytes of `struct btrfs_ioctl_get_subvol_rootref_args`: the id to
/// list from, 255 pairs of a subvolume's id and the folder it lies in,
/// and how many of them were filled, padded to eight bytes.
pub const ROOTREF: usize = 4096;

/// Where in those bytes the count of pairs filled lies.
const ROOTREF_FILLED: usize = 8 + 255 * 16;

/// The inode of every Btrfs subvolume's top folder: the first it gives.
#[cfg(target_os = "linux")]
const TOP: u64 = 256;

/// Whether what the kernel `answered` and wrote to `refs` says the
/// subvolume asked of holds no other. Only 0 says all were listed: the
/// kernel writes nothing on any other answer but the one for more than
/// fit, and bytes left as they were sent would read as none.
#[must_use]
pub fn holds_none(answered: i32, refs: &[u8; ROOTREF]) -> bool {
    answered == 0 && refs[ROOTREF_FILLED] == 0
}

/// The clock, in wall seconds.
#[cfg(target_os = "linux")]
fn now() -> Option<f64> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    Some(since.ok()?.as_secs_f64())
}

/// When anything in the whole tree under the folder at `path` last
/// changed, as `sizes::stamp` dates an entry, where one record says so:
/// the folder is the top of a Btrfs subvolume that holds no other, so
/// nothing a walk of it reaches lies outside that subvolume. None where
/// no one record does: a folder inside a subvolume, whose record moves
/// with every write beside it, one holding a subvolume, whose writes
/// move only its own, a link, and anything off Btrfs.
#[cfg(target_os = "linux")]
#[must_use]
pub fn whole(path: &std::path::Path) -> Option<f64> {
    use rustix::fs::{Mode, OFlags};
    use std::os::fd::AsRawFd;
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let dir = rustix::fs::open(path, flags, Mode::empty()).ok()?;
    if rustix::fs::fstat(&dir).ok()?.st_ino != TOP {
        return None;
    }
    // Read before Btrfs is asked, as `stamp` does.
    let now = now()?;
    let record = record(&dir)?;
    let mut refs = [0u8; ROOTREF];
    // SAFETY: refs is as large as the kernel reads and writes, and
    // outlives the call.
    let answered = unsafe {
        libc::ioctl(
            dir.as_raw_fd(),
            BTRFS_IOC_GET_SUBVOL_ROOTREF as _,
            refs.as_mut_ptr(),
        )
    };
    holds_none(answered, &refs).then(|| record.changed(now))
}

/// Anywhere else no one record dates a folder's whole tree.
#[cfg(not(target_os = "linux"))]
#[must_use]
pub fn whole(_path: &std::path::Path) -> Option<f64> {
    None
}

/// The settled stamp of the subvolume the open folder `dir` lies in, or
/// none: off Btrfs, where the kernel won't say, or while its last change
/// is too fresh to tell another from. The clock is read before Btrfs is
/// asked, so a change between the two only makes a stamp look fresher.
#[must_use]
pub fn stamp(dir: &std::os::fd::OwnedFd) -> Option<Stamp> {
    stamp_or_fresh(dir).ok()
}

/// The settled stamp of the subvolume the open folder `dir` lies in, as
/// `stamp` gives it.
///
/// # Errors
///
/// With the record itself where one was told but its last change is too
/// fresh to tell another from, and with none where nothing was told.
#[cfg(target_os = "linux")]
pub fn stamp_or_fresh(dir: &std::os::fd::OwnedFd) -> Result<Stamp, Option<Stamp>> {
    let now = now().ok_or(None)?;
    match record(dir) {
        Some(stamp) if stamp.settled(now) => Ok(stamp),
        fresh => Err(fresh),
    }
}

/// The record of the subvolume the open folder `dir` lies in, or none:
/// off Btrfs, or where the kernel won't say or names no subvolume.
#[cfg(target_os = "linux")]
fn record(dir: &std::os::fd::OwnedFd) -> Option<Stamp> {
    use std::os::fd::AsRawFd;
    if !crate::linux::is_btrfs(&rustix::fs::fstatfs(dir).ok()?) {
        return None;
    }
    let mut info = [0u8; INFO];
    // SAFETY: info is as large as the kernel writes, and outlives the call.
    let asked = unsafe {
        libc::ioctl(
            dir.as_raw_fd(),
            BTRFS_IOC_GET_SUBVOL_INFO as _,
            info.as_mut_ptr(),
        )
    };
    // Only -1 is a refusal. For any subvolume but the filesystem's first,
    // Linux 6.18 answers 1 with the record filled: what its search for
    // the subvolume's name returned, for a key no item is exactly at.
    Some(Stamp::read(&info)).filter(|stamp| asked >= 0 && stamp.named())
}

/// Anywhere else nothing says when a folder's whole tree last changed.
///
/// # Errors
///
/// Always, with none: no record is told.
#[cfg(not(target_os = "linux"))]
pub fn stamp_or_fresh(_dir: &std::os::fd::OwnedFd) -> Result<Stamp, Option<Stamp>> {
    Err(None)
}

/// This boot's id, or none where the kernel names none, as on a Mac, so
/// nothing kept by a stamp there is ever believed.
#[must_use]
pub fn boot() -> Option<String> {
    // A boot nobody can name keeps no size by its stamps, and each place
    // is sized afresh, as before stamps were read.
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    Some(boot.trim().to_owned()).filter(|boot| !boot.is_empty())
}

#[cfg(test)]
mod tests {
    use super::{INFO, ROOTREF, Stamp, holds_none};

    /// A record with every field the stamp doesn't read set to a value of
    /// its own, so a field read from the wrong place gives another number.
    fn record() -> [u8; INFO] {
        let mut info = [0u8; INFO];
        for (at, word) in (0..INFO / 8).map(|at| (at * 8, 0x1000 + at as u64)) {
            info[at..at + 8].copy_from_slice(&word.to_ne_bytes());
        }
        info[0..8].copy_from_slice(&258u64.to_ne_bytes());
        info[344..352].copy_from_slice(&9_117u64.to_ne_bytes());
        info[376..384].copy_from_slice(&1_796_688_000u64.to_ne_bytes());
        info[384..388].copy_from_slice(&250_000_000u32.to_ne_bytes());
        info
    }

    #[test]
    fn a_stamp_is_the_records_subvolume_and_its_last_change() {
        assert_eq!(
            Stamp::read(&record()),
            Stamp {
                id: 258,
                transaction: 9_117,
                seconds: 1_796_688_000,
                nanos: 250_000_000,
            },
            "the id at 0, the changing transaction at 344 and its time at 376"
        );
    }

    #[test]
    fn a_change_a_tenth_of_a_second_old_is_settled_and_one_fresher_or_ahead_isnt() {
        let stamp = Stamp::read(&record());
        let changed = 1_796_688_000.25;
        assert!(stamp.settled(changed + 0.11), "a tenth of a second on");
        assert!(!stamp.settled(changed + 0.05), "within the kernel's tick");
        assert!(!stamp.settled(changed - 60.0), "the clock set back since");
        let never = Stamp {
            seconds: u64::MAX,
            ..stamp
        };
        assert!(!never.settled(changed), "a time no clock reaches");
    }

    #[test]
    fn a_subvolumes_change_dates_it_once_settled_and_is_no_number_before() {
        let stamp = Stamp::read(&record());
        let changed = 1_796_688_000.25;
        assert!(
            (stamp.changed(changed + 60.0) - changed).abs() < 1e-6,
            "the record's seconds and the nanoseconds past them"
        );
        assert!(stamp.changed(changed + 0.05).is_nan(), "too fresh to tell");
        let never = Stamp {
            seconds: u64::MAX,
            ..stamp
        };
        assert!(never.changed(changed).is_nan(), "a time no clock reaches");
    }

    #[test]
    fn a_subvolume_holds_no_other_only_where_the_kernel_listed_none() {
        let mut refs = [0u8; ROOTREF];
        assert!(holds_none(0, &refs), "all listed, and none filled");
        assert!(!holds_none(-1, &refs), "a refusal writes nothing");
        assert!(!holds_none(1, &refs), "an answer that isn't the listing's");
        // As the kernel lays it out: eight bytes of the id to list from,
        // 255 pairs of sixteen, then the count, at 4,088.
        refs[4088] = 1;
        assert!(!holds_none(0, &refs), "one subvolume lies in it");
        let mut pair = [0u8; ROOTREF];
        pair[4087] = 1;
        pair[8] = 1;
        assert!(holds_none(0, &pair), "bytes of the pairs, not the count");
    }

    #[test]
    fn a_record_the_kernel_never_filled_names_no_subvolume() {
        let stamp = Stamp::read(&record());
        assert!(stamp.named(), "a subvolume and the change it was last at");
        assert!(!Stamp { id: 0, ..stamp }.named(), "no subvolume is 0");
        let unchanged = Stamp {
            transaction: 0,
            ..stamp
        };
        assert!(!unchanged.named(), "no change is at transaction 0");
        assert!(!Stamp::read(&[0u8; INFO]).named(), "a record left as zeros");
    }
}
