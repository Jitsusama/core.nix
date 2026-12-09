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

/// The settled stamp of the subvolume the open folder `dir` lies in, or
/// none: off Btrfs, where the kernel won't say, or while its last change
/// is too fresh to tell another from. The clock is read before Btrfs is
/// asked, so a change between the two only makes a stamp look fresher.
#[cfg(target_os = "linux")]
#[must_use]
pub fn stamp(dir: &std::os::fd::OwnedFd) -> Option<Stamp> {
    use std::os::fd::AsRawFd;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs_f64();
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
    Some(Stamp::read(&info)).filter(|stamp| asked >= 0 && stamp.named() && stamp.settled(now))
}

/// Anywhere else nothing says when a folder's whole tree last changed.
#[cfg(not(target_os = "linux"))]
#[must_use]
pub fn stamp(_dir: &std::os::fd::OwnedFd) -> Option<Stamp> {
    None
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
    use super::{INFO, Stamp};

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
