//! What stands beside a stall: the kernel's counts that say which kind of
//! wait for memory it was, and what the machine had free.
//!
//! The kernel counts a task as stalled on memory while it reclaims pages
//! for its own allocation, compacts memory for one, is held at a ceiling
//! of its cgroup's, or waits for a page of its working set that reclaim
//! took to be read back (each `psi_memstall_enter` in the kernel's
//! `mm/page_alloc.c`, `mm/memcontrol.c`, `mm/filemap.c`, `mm/readahead.c`
//! and `mm/page_io.c`, read in Linux 7.4-rc7). A cgroup's memory.pressure
//! adds those up and says nothing of which. Each kind has a count of its
//! own elsewhere, and none is the cgroup's alone: /proc/vmstat counts
//! every task's direct reclaims and compactions, and a cgroup's
//! memory.stat counts the pages scanned and taken from it, by whoever
//! reclaimed, not the pages its tasks reclaimed. So a stall is named by
//! what rose in the same second, which is a reading by time: the counts
//! are the machine's, beside the slice's own, and the cgroup whose memory
//! grew in the seconds around it (src/cgroups.rs) is whom the slice's
//! tasks reclaimed behind.
//!
//! The counts are four files, cheap enough to read every second, so a
//! stalled second is set against the second before it.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::cgroups::short;
use crate::pressure;

/// The kind of wait that's behind nobody: the slice held at a ceiling
/// of its own.
const CEILING: &str = "its own ceiling";

/// The order of the smallest block a huge page fits in: 2 MiB of 4 KiB
/// pages.
const HUGE: usize = 9;

/// The counts that tell one kind of memory stall from another.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// Times any task on the machine reclaimed pages for its own
    /// allocation: /proc/vmstat's `allocstall_*`, summed over the zones.
    pub direct_reclaims: u64,
    /// Times any task compacted memory for its own: `compact_stall`.
    pub compactions: u64,
    /// Huge pages given at a fault, what a task compacts for:
    /// `thp_fault_alloc`.
    pub huge_pages: u64,
    /// Faults that wanted a huge page and went without one, whether or
    /// not the task compacted for it first: `thp_fault_fallback`.
    pub huge_page_fallbacks: u64,
    /// Pages of the slice's working set that reclaim took and it read
    /// back, the only reads the kernel counts a wait for: its
    /// memory.stat's `workingset_restore_anon` and `_file`.
    pub restores: u64,
    /// Every page the slice read back that reclaim had taken from it, in
    /// its working set then or not: `workingset_refault_anon` and `_file`.
    pub refaults: u64,
    /// The slice's faults that waited for the disk, for a page reclaim
    /// took or one never read before: `pgmajfault`.
    pub major_faults: u64,
    /// Times the slice or a cgroup in it met its own ceiling: its
    /// memory.events' `high` and `max`.
    pub ceiling_hits: u64,
    /// How long the slice has waited for the disk, in microseconds: its
    /// io.pressure's `some`. No kind of memory wait, it says what a page
    /// read back cost: one read from a busy disk is the whole stall.
    pub disk_wait_us: u64,
}

impl Counts {
    /// The counts as they stand on the machine below `root`, with those
    /// of the slice in the folder `slice`; or none when a file the kernel
    /// keeps couldn't be read, since a count taken as 0 for a second
    /// would rise by all it has counted since boot in the next.
    pub fn of(root: &Path, slice: &Path) -> Option<Self> {
        let machine = text(&root.join("proc/vmstat"))?;
        let own = text(&slice.join("memory.stat"))?;
        let events = text(&slice.join("memory.events"))?;
        let disk = text(&slice.join("io.pressure"))?;
        Some(Counts {
            direct_reclaims: machine
                .lines()
                .filter(|line| line.starts_with("allocstall_"))
                .filter_map(|line| line.split_whitespace().nth(1)?.parse::<u64>().ok())
                .sum(),
            compactions: count(&machine, "compact_stall"),
            huge_pages: count(&machine, "thp_fault_alloc"),
            huge_page_fallbacks: count(&machine, "thp_fault_fallback"),
            restores: count(&own, "workingset_restore_anon")
                + count(&own, "workingset_restore_file"),
            refaults: count(&own, "workingset_refault_anon")
                + count(&own, "workingset_refault_file"),
            major_faults: count(&own, "pgmajfault"),
            ceiling_hits: count(&events, "high") + count(&events, "max"),
            disk_wait_us: pressure::totals(&disk).map_or(0, |waited| waited.some),
        })
    }

    /// Each count's rise since `before`.
    pub fn since(self, before: Counts) -> Counts {
        self.each(before, u64::saturating_sub)
    }

    /// Each count with `more` added.
    pub fn with(self, more: Counts) -> Counts {
        self.each(more, u64::saturating_add)
    }

    fn each(self, other: Counts, of: fn(u64, u64) -> u64) -> Counts {
        Counts {
            direct_reclaims: of(self.direct_reclaims, other.direct_reclaims),
            compactions: of(self.compactions, other.compactions),
            huge_pages: of(self.huge_pages, other.huge_pages),
            huge_page_fallbacks: of(self.huge_page_fallbacks, other.huge_page_fallbacks),
            restores: of(self.restores, other.restores),
            refaults: of(self.refaults, other.refaults),
            major_faults: of(self.major_faults, other.major_faults),
            ceiling_hits: of(self.ceiling_hits, other.ceiling_hits),
            disk_wait_us: of(self.disk_wait_us, other.disk_wait_us),
        }
    }

    /// The counts the kernel may say late, and no others: memory.stat's.
    /// It adds a cgroup's up across the processors when asked only once
    /// enough has changed, and otherwise every two seconds (`FLUSH_TIME`
    /// and `memcg_vmstats_needs_flush` in `mm/memcontrol.c`), so a page
    /// read back in a stalled second can show in a quiet one after it.
    pub fn late(self) -> Counts {
        Counts {
            restores: self.restores,
            refaults: self.refaults,
            major_faults: self.major_faults,
            ..Counts::default()
        }
    }

    /// What a stall beside which these rose is named by: each kind of
    /// wait whose count rose, and the first of `grew`, the cgroup that
    /// grew most, behind which the slice's tasks made room or read their
    /// pages back. A wait at the slice's own ceiling alone is behind
    /// nobody. `unnamed` when no kind's count rose, whatever grew.
    pub fn named(self, grew: &[(String, u64)]) -> String {
        let kinds: Vec<&str> = [
            (self.ceiling_hits, CEILING),
            (self.direct_reclaims, "direct reclaim"),
            (self.compactions, "compaction"),
            (self.restores, "pages read back"),
        ]
        .into_iter()
        .filter(|(rose, _)| *rose > 0)
        .map(|(_, kind)| kind)
        .collect();
        match grew.first() {
            _ if kinds.is_empty() => "unnamed".to_owned(),
            Some((grower, _)) if kinds != [CEILING] => {
                format!("{} behind {}", kinds.join(", "), short(grower))
            }
            _ => kinds.join(", "),
        }
    }
}

/// What the machine has free at one moment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Free {
    /// /proc/meminfo's `MemFree`, in KiB, or none when it couldn't be
    /// read.
    pub kib: Option<u64>,
    /// The free blocks of memory a huge page fits in, in every zone:
    /// /proc/buddyinfo's orders 9 and up, or none when it couldn't be
    /// read. With memory free and few of these, a task that wants a huge
    /// page reclaims and compacts for it all the same.
    pub huge_blocks: Option<u64>,
}

impl Free {
    /// What the machine below `root` has free now.
    pub fn of(root: &Path) -> Self {
        Free {
            // Unread, the free memory is left out rather than said as none.
            kib: fs::read_to_string(root.join("proc/meminfo"))
                .ok()
                .map(|meminfo| count(&meminfo, "MemFree:")),
            // Unread, so are the blocks: none said, rather than none free.
            huge_blocks: fs::read_to_string(root.join("proc/buddyinfo"))
                .ok()
                .map(|zones| huge_blocks(&zones)),
        }
    }

    /// The lesser of each figure in this and `other`, and the one that
    /// was read where the other wasn't.
    pub fn least(self, other: Free) -> Free {
        let lesser = |one: Option<u64>, other: Option<u64>| match (one, other) {
            (Some(one), Some(other)) => Some(one.min(other)),
            (one, other) => one.or(other),
        };
        Free {
            kib: lesser(self.kib, other.kib),
            huge_blocks: lesser(self.huge_blocks, other.huge_blocks),
        }
    }
}

/// A file's text: empty where the kernel keeps no such file, so nothing
/// in it ever counts, and none where one it keeps couldn't be read.
fn text(file: &Path) -> Option<String> {
    // A file that isn't there is a kernel that counts none of its kinds,
    // which is nothing for good; any other failure is said, as none.
    match fs::read_to_string(file) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => Some(String::new()),
        Err(_) => None,
    }
}

/// The free blocks of orders 9 and up that /proc/buddyinfo's `zones`
/// count: the tenth and eleventh figures after each zone's name.
fn huge_blocks(zones: &str) -> u64 {
    zones
        .lines()
        .flat_map(|zone| zone.split_whitespace().skip(4 + HUGE))
        .filter_map(|blocks| blocks.parse::<u64>().ok())
        .sum()
}

/// The number a line of `text` gives `name`, or 0 when none does.
fn count(text: &str, name: &str) -> u64 {
    text.lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
        .and_then(|number| number.split_whitespace().next()?.parse().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::{MANAGER, MIB, Machine, pressure};

    fn read(machine: &Machine) -> Option<Counts> {
        Counts::of(machine.root(), &machine.apps())
    }

    #[test]
    fn the_counts_are_the_machines_and_the_slices_own() {
        let machine = Machine::new();
        let app = format!("sys/fs/cgroup/{MANAGER}/app.slice");
        machine
            .says(
                "proc/vmstat",
                "nr_free_pages 153702\nallocstall_dma32 1\nallocstall_normal 59235\n\
                 allocstall_movable 343450\ncompact_stall 812\nthp_fault_alloc 4410\n\
                 thp_fault_fallback 9\nthp_fault_fallback_charge 2\n",
            )
            .says(
                &format!("{app}/memory.stat"),
                "anon 5\nworkingset_refault_anon 30\nworkingset_refault_file 12\n\
                 workingset_restore_anon 5\nworkingset_restore_file 2\npgmajfault 4\n",
            )
            .says(
                &format!("{app}/memory.events"),
                "low 0\nhigh 6\nmax 1\noom 0\n",
            )
            .says(&format!("{app}/io.pressure"), &pressure(250_000));

        let counts = read(&machine);

        assert_eq!(
            counts,
            Some(Counts {
                direct_reclaims: 402_686,
                compactions: 812,
                huge_pages: 4410,
                huge_page_fallbacks: 9,
                restores: 7,
                refaults: 42,
                major_faults: 4,
                ceiling_hits: 7,
                disk_wait_us: 250_000,
            })
        );
    }

    // A kernel without one of the files counts nothing in it, for good. A
    // folder where the file should be is one that's there and can't be
    // read.
    #[test]
    fn a_file_the_kernel_keeps_and_cant_be_read_leaves_the_counts_unknown() {
        let machine = Machine::new();
        assert_eq!(read(&machine), Some(Counts::default()));

        machine.says("proc/vmstat/unreadable", "");

        assert_eq!(read(&machine), None);
    }

    fn counts(from: u64) -> Counts {
        Counts {
            direct_reclaims: from,
            compactions: from + 1,
            huge_pages: from + 2,
            huge_page_fallbacks: from + 7,
            restores: from + 8,
            refaults: from + 3,
            major_faults: from + 4,
            ceiling_hits: from + 5,
            disk_wait_us: from + 6,
        }
    }

    // A count that fell, as one does when its cgroup is made again, rose
    // by nothing.
    #[test]
    fn each_counts_rise_is_what_it_gained_and_two_rises_add_up() {
        let rise = Counts {
            direct_reclaims: 1,
            compactions: 2,
            huge_pages: 3,
            huge_page_fallbacks: 8,
            restores: 9,
            refaults: 4,
            major_faults: 5,
            ceiling_hits: 6,
            disk_wait_us: 7,
        };

        assert_eq!(counts(10).with(rise).since(counts(10)), rise);
        assert_eq!(counts(10).since(counts(20)), Counts::default());
        assert_eq!(rise.with(rise).since(rise), rise);
    }

    #[test]
    fn only_the_slices_own_page_counts_can_come_late() {
        assert_eq!(
            counts(10).late(),
            Counts {
                restores: 18,
                refaults: 13,
                major_faults: 14,
                ..Counts::default()
            }
        );
    }

    // The Normal zone at 14:12Z on 17 December had one block a huge page
    // fits in. Each line's last two figures are its zone's free blocks of
    // orders 9 and 10.
    #[test]
    fn the_machine_says_the_memory_and_the_huge_blocks_it_has_free() {
        let machine = Machine::new();
        machine
            .says(
                "proc/meminfo",
                "MemTotal:       65324140 kB\nMemFree:          600440 kB\n",
            )
            .says(
                "proc/buddyinfo",
                "Node 0, zone      DMA     3     3     3     1     2     2    2    2    3  0  0 \n\
                 Node 0, zone    DMA32     4     3     5     8     3     6    4    5    6  2  5 \n\
                 Node 0, zone   Normal 39965 22044 26590 33410 24042 23226 9703 4380 1292  1  0 \n",
            );

        let free = Free::of(machine.root());

        assert_eq!(
            free,
            Free {
                kib: Some(600_440),
                huge_blocks: Some(8)
            }
        );
    }

    #[test]
    fn a_machine_whose_free_memory_cant_be_read_says_none_rather_than_nought() {
        assert_eq!(Free::of(Machine::new().root()), Free::default());
    }

    #[test]
    fn the_least_free_is_the_lesser_of_each_and_the_one_that_was_read() {
        let free = |kib, huge_blocks| Free { kib, huge_blocks };

        assert_eq!(
            free(Some(600), Some(3)).least(free(Some(501), Some(40))),
            free(Some(501), Some(3))
        );
        assert_eq!(
            free(None, Some(3)).least(free(Some(501), None)),
            free(Some(501), Some(3))
        );
        assert_eq!(Free::default().least(Free::default()), Free::default());
    }

    fn named(counts: Counts, grew: &[(&str, u64)]) -> String {
        let grew: Vec<(String, u64)> = grew
            .iter()
            .map(|(name, bytes)| ((*name).to_owned(), *bytes))
            .collect();
        counts.named(&grew)
    }

    #[test]
    fn a_stall_is_named_by_the_kinds_that_rose_and_the_cgroup_that_grew_most() {
        let backup = format!("{MANAGER}/background.slice/quest-backup.service");
        let reclaimed = Counts {
            direct_reclaims: 2,
            ..Counts::default()
        };
        assert_eq!(
            named(
                reclaimed,
                &[(&backup, 1312 * MIB), ("b/other.scope", 64 * MIB)]
            ),
            "direct reclaim behind background.slice/quest-backup.service"
        );
        assert_eq!(named(reclaimed, &[]), "direct reclaim");
        let every = Counts {
            direct_reclaims: 1,
            compactions: 1,
            restores: 1,
            ceiling_hits: 1,
            ..Counts::default()
        };
        assert_eq!(
            named(every, &[("system.slice", 64 * MIB)]),
            "its own ceiling, direct reclaim, compaction, pages read back behind the machine's \
             system.slice"
        );
        let restored = Counts {
            restores: 3,
            ..Counts::default()
        };
        assert_eq!(
            named(restored, &[(&backup, 895 * MIB)]),
            "pages read back behind background.slice/quest-backup.service"
        );
    }

    #[test]
    fn a_wait_at_the_slices_own_ceiling_alone_is_behind_nobody() {
        let held = Counts {
            ceiling_hits: 4,
            ..Counts::default()
        };

        assert_eq!(
            named(held, &[("system.slice", 640 * MIB)]),
            "its own ceiling"
        );
    }

    // A huge page given or gone without says what a compaction was for,
    // a wait for the disk what reading pages back cost, and a fault or a
    // page read back that wasn't of the working set is one the kernel
    // counts no wait for: none is a kind of memory wait itself, nor is a
    // cgroup that grew while no count rose.
    #[test]
    fn a_stall_beside_which_no_kinds_count_rose_is_unnamed() {
        let given = Counts {
            huge_pages: 9,
            huge_page_fallbacks: 2,
            refaults: 374,
            major_faults: 5,
            disk_wait_us: 6012,
            ..Counts::default()
        };
        assert_eq!(named(given, &[("system.slice", 640 * MIB)]), "unnamed");
        assert_eq!(named(Counts::default(), &[]), "unnamed");
    }
}
