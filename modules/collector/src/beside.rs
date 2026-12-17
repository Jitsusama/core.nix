//! What stands beside a stall: the kernel's counts that say which kind of
//! wait for memory it was, and what each cgroup holds, which says behind
//! whom.
//!
//! The kernel counts a task as stalled on memory while it reclaims pages
//! for its own allocation, compacts memory for one, is held at a ceiling
//! of its cgroup's, or waits for a page reclaim once took to be read back
//! (each `psi_memstall_enter` in the kernel's `mm/page_alloc.c`,
//! `mm/memcontrol.c`, `mm/filemap.c`, `mm/readahead.c` and `mm/page_io.c`,
//! read in Linux 7.4-rc7). A cgroup's memory.pressure adds those up and
//! says nothing of which. Each kind has a count of its own elsewhere, and
//! none is the cgroup's alone: /proc/vmstat counts every task's direct
//! reclaims and compactions, and a cgroup's memory.stat counts the pages
//! scanned and taken from it, by whoever reclaimed, not the pages its
//! tasks reclaimed. So a stall is named by what rose in the same second,
//! which is a reading by time: the counts are the machine's, beside the
//! slice's own, and the cgroup whose memory grew in the seconds leading
//! up to it is whom the slice's tasks reclaimed behind.
//!
//! The counts are four files, cheap enough to read every second, so a
//! stalled second is set against the second before it. What every cgroup
//! holds is a file a cgroup, 1.9 ms over the 105 of a machine in the
//! cloud, and is read only when asked (src/stalls.rs says when).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::pressure;

/// The least a cgroup's memory grows by to be named, 16 MiB: under it,
/// two files of one reading read milliseconds apart differ by as much.
const GREW: u64 = 16 << 20;

/// How many cgroups that grew, and programs that waited, a stall names.
const NAMED: usize = 3;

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
    /// Pages the slice read back that reclaim had taken from it: its
    /// memory.stat's `workingset_refault_anon` and `_file`.
    pub refaults: u64,
    /// The slice's faults that waited for the disk: `pgmajfault`.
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
    /// of the slice in the folder `slice`.
    pub fn of(root: &Path, slice: &Path) -> Self {
        // A file that can't be read gives no count, so none of its kinds
        // rises and a stall beside it is left unnamed, as it then is.
        let text = |file: PathBuf| fs::read_to_string(file).unwrap_or_default();
        let machine = text(root.join("proc/vmstat"));
        let own = text(slice.join("memory.stat"));
        let events = text(slice.join("memory.events"));
        Counts {
            direct_reclaims: machine
                .lines()
                .filter(|line| line.starts_with("allocstall_"))
                .filter_map(|line| line.split_whitespace().nth(1)?.parse::<u64>().ok())
                .sum(),
            compactions: count(&machine, "compact_stall"),
            huge_pages: count(&machine, "thp_fault_alloc"),
            huge_page_fallbacks: count(&machine, "thp_fault_fallback"),
            refaults: count(&own, "workingset_refault_anon")
                + count(&own, "workingset_refault_file"),
            major_faults: count(&own, "pgmajfault"),
            ceiling_hits: count(&events, "high") + count(&events, "max"),
            disk_wait_us: pressure::totals(&text(slice.join("io.pressure")))
                .map_or(0, |waited| waited.some),
        }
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
            refaults: of(self.refaults, other.refaults),
            major_faults: of(self.major_faults, other.major_faults),
            ceiling_hits: of(self.ceiling_hits, other.ceiling_hits),
            disk_wait_us: of(self.disk_wait_us, other.disk_wait_us),
        }
    }

    /// What a stall beside which these rose is named by: each kind of
    /// wait whose count rose, and the first of `grew`, the cgroup that
    /// grew most, behind which the slice's tasks reclaimed. `unnamed`
    /// when no kind's count rose, whatever grew.
    pub fn named(self, grew: &[(String, u64)]) -> String {
        let kinds: Vec<&str> = [
            (self.ceiling_hits, "its own ceiling"),
            (self.direct_reclaims, "direct reclaim"),
            (self.compactions, "compaction"),
            (self.refaults + self.major_faults, "pages read back"),
        ]
        .into_iter()
        .filter(|(rose, _)| *rose > 0)
        .map(|(_, kind)| kind)
        .collect();
        match grew.first() {
            _ if kinds.is_empty() => "unnamed".to_owned(),
            Some((grower, _)) => format!("{} behind {}", kinds.join(", "), short(grower)),
            None => kinds.join(", "),
        }
    }
}

/// What every cgroup holds at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reading {
    /// Unix nanoseconds.
    pub at: i64,
    /// /proc/meminfo's `MemFree`, in KiB, or none when it couldn't be
    /// read.
    pub free_kib: Option<u64>,
    /// The free blocks of memory a huge page fits in, in every zone:
    /// /proc/buddyinfo's orders 9 and up, or none when it couldn't be
    /// read. With memory free and few of these, a task that wants a huge
    /// page reclaims and compacts for it all the same.
    pub huge_blocks: Option<u64>,
    /// The bytes each cgroup holds that none below it does, by its path:
    /// a program's own memory, or what programs that ended left their
    /// slice, as the cache of the files they read.
    pub held: BTreeMap<String, u64>,
    /// How long each program in the slice has waited for memory, in
    /// microseconds, by its cgroup's path.
    pub waited: BTreeMap<String, u64>,
}

impl Reading {
    /// The machine below `root` as it stands at `at`, with the programs
    /// of the slice in the folder `slice`.
    pub fn of(root: &Path, slice: &Path, at: i64) -> Self {
        let mut reading = Reading {
            at,
            // Unread, the free memory is left out rather than said as none.
            free_kib: fs::read_to_string(root.join("proc/meminfo"))
                .ok()
                .map(|meminfo| count(&meminfo, "MemFree:")),
            // Unread, so are the blocks: none said, rather than none free.
            huge_blocks: fs::read_to_string(root.join("proc/buddyinfo"))
                .ok()
                .map(|zones| huge_blocks(&zones)),
            ..Reading::default()
        };
        let cgroups = root.join("sys/fs/cgroup");
        reading.walk(&cgroups, &cgroups, slice);
        reading
    }

    /// Takes what the cgroup in `dir` and each below it holds, and how
    /// long each program in `slice` has waited, and gives what `dir`
    /// holds in all. A cgroup's own share is read after its children's,
    /// so the two are as near in time as they can be.
    fn walk(&mut self, cgroups: &Path, dir: &Path, slice: &Path) -> u64 {
        let below: Vec<PathBuf> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| entry.path())
            .collect();
        let name = || {
            dir.strip_prefix(cgroups)
                .unwrap_or(dir)
                .display()
                .to_string()
        };
        if below.is_empty() && dir.starts_with(slice) && dir != slice {
            // A program that ended since its folder was listed, or one the
            // kernel keeps no pressure for, waited for nothing to name.
            let waited = fs::read_to_string(dir.join("memory.pressure"))
                .ok()
                .as_deref()
                .and_then(pressure::totals);
            if let Some(waited) = waited {
                self.waited.insert(name(), waited.some);
            }
        }
        let children: u64 = below.iter().map(|dir| self.walk(cgroups, dir, slice)).sum();
        // The root, a cgroup without the memory controller and one that
        // ended since its folder was listed hold nothing to name.
        let holds: u64 = fs::read_to_string(dir.join("memory.current"))
            .ok()
            .and_then(|bytes| bytes.trim().parse().ok())
            .unwrap_or(0);
        let own = holds.saturating_sub(children);
        if own > 0 {
            self.held.insert(name(), own);
        }
        holds
    }

    /// The cgroups whose memory grew most since `before`, each with the
    /// bytes it grew by, largest first. One that wasn't there then grew
    /// by all it holds, and one that's gone since isn't counted.
    pub fn grew(&self, before: &Reading) -> Vec<(String, u64)> {
        most(&self.held, &before.held, GREW)
    }

    /// The slice's programs that waited most since `before`, each with
    /// its microseconds, longest first.
    pub fn stalled(&self, before: &Reading) -> Vec<(String, u64)> {
        most(&self.waited, &before.waited, 1)
    }
}

/// The few of `now` that rose most since `then`, by `least` or more.
fn most(
    now: &BTreeMap<String, u64>,
    then: &BTreeMap<String, u64>,
    least: u64,
) -> Vec<(String, u64)> {
    let mut rises: Vec<(String, u64)> = now
        .iter()
        .map(|(name, now)| {
            let then = then.get(name).copied().unwrap_or(0);
            (name.clone(), now.saturating_sub(then))
        })
        .filter(|(_, rise)| *rise >= least)
        .collect();
    rises.sort_by_key(|(_, rise)| std::cmp::Reverse(*rise));
    rises.truncate(NAMED);
    rises
}

/// A cgroup by the last two parts of its path, its slice and itself, as
/// the programs holding most memory are named (src/pressure.rs).
pub fn short(cgroup: &str) -> String {
    let parts: Vec<&str> = cgroup.rsplit('/').take(2).collect();
    parts.into_iter().rev().collect::<Vec<_>>().join("/")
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

    const MANAGER: &str = "user.slice/user-1000.slice/user@1000.service";
    const MIB: u64 = 1 << 20;

    /// A stand-in machine: its files under a folder, written a path at a
    /// time.
    struct Machine(tempfile::TempDir);

    impl Machine {
        fn new() -> Self {
            Machine(tempfile::tempdir().expect("a folder"))
        }

        fn says(&self, file: &str, text: &str) -> &Self {
            let path = self.0.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
            self
        }

        fn holds(&self, cgroup: &str, bytes: u64) -> &Self {
            self.says(
                &format!("sys/fs/cgroup/{cgroup}/memory.current"),
                &format!("{bytes}\n"),
            )
        }

        fn apps(&self) -> PathBuf {
            self.0
                .path()
                .join("sys/fs/cgroup")
                .join(MANAGER)
                .join("app.slice")
        }

        fn reading(&self) -> Reading {
            Reading::of(self.0.path(), &self.apps(), 7)
        }
    }

    fn pressure(some: u64) -> String {
        format!("some avg10=0.00 avg60=0.00 avg300=0.00 total={some}\nfull total=0\n")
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
                "anon 5\nworkingset_refault_anon 30\nworkingset_refault_file 12\npgmajfault 4\n",
            )
            .says(
                &format!("{app}/memory.events"),
                "low 0\nhigh 6\nmax 1\noom 0\n",
            )
            .says(&format!("{app}/io.pressure"), &pressure(250_000));

        let counts = Counts::of(machine.0.path(), &machine.apps());

        assert_eq!(
            counts,
            Counts {
                direct_reclaims: 402_686,
                compactions: 812,
                huge_pages: 4410,
                huge_page_fallbacks: 9,
                refaults: 42,
                major_faults: 4,
                ceiling_hits: 7,
                disk_wait_us: 250_000,
            }
        );
    }

    fn counts(from: u64) -> Counts {
        Counts {
            direct_reclaims: from,
            compactions: from + 1,
            huge_pages: from + 2,
            huge_page_fallbacks: from + 7,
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
    fn a_reading_says_when_it_was_taken_and_the_memory_free_then() {
        let machine = Machine::new();
        machine.says(
            "proc/meminfo",
            "MemTotal:       65324140 kB\nMemFree:          600440 kB\n",
        );

        let reading = machine.reading();

        assert_eq!((reading.at, reading.free_kib), (7, Some(600_440)));
    }

    #[test]
    fn a_machine_whose_free_memory_cant_be_read_says_none_rather_than_nought() {
        let reading = Machine::new().reading();

        assert_eq!((reading.free_kib, reading.huge_blocks), (None, None));
    }

    // The Normal zone at 14:12Z on 17 December: 1,863 MiB free, and one
    // block a huge page fits in. Each line's last two figures are its
    // zone's free blocks of orders 9 and 10.
    #[test]
    fn a_reading_says_the_free_blocks_a_huge_page_fits_in_over_every_zone() {
        let machine = Machine::new();
        machine.says(
            "proc/buddyinfo",
            "Node 0, zone      DMA     3     3     3     1     2     2    2    2    3  0  0 \n\
             Node 0, zone    DMA32     4     3     5     8     3     6    4    5    6  2  5 \n\
             Node 0, zone   Normal 39965 22044 26590 33410 24042 23226 9703 4380 1292  1  0 \n",
        );

        assert_eq!(machine.reading().huge_blocks, Some(8));
    }

    // A slice's figure holds its children's, so what it holds itself is
    // the rest: what programs that ended left it.
    #[test]
    fn each_cgroup_holds_what_none_below_it_does() {
        let machine = Machine::new();
        let background = format!("{MANAGER}/background.slice");
        machine
            .holds("system.slice", 40 * MIB)
            .holds("system.slice/sshd.service", 40 * MIB)
            .holds(&background, 900 * MIB)
            .holds(&format!("{background}/quest-backup.service"), 600 * MIB)
            .holds(&format!("{background}/cadence.service"), 100 * MIB);

        let held = machine.reading().held;

        assert_eq!(
            held.into_iter().collect::<Vec<_>>(),
            [
                ("system.slice/sshd.service".to_owned(), 40 * MIB),
                (background.clone(), 200 * MIB),
                (format!("{background}/cadence.service"), 100 * MIB),
                (format!("{background}/quest-backup.service"), 600 * MIB),
            ]
        );
    }

    #[test]
    fn each_program_in_the_slice_says_how_long_it_waited() {
        let machine = Machine::new();
        let app = format!("{MANAGER}/app.slice");
        let file = |cgroup: &str| format!("sys/fs/cgroup/{cgroup}/memory.pressure");
        machine
            .says(&file(&app), &pressure(9000))
            .says(&file(&format!("{app}/app-slack.scope")), &pressure(5901))
            .says(
                &file(&format!("{app}/app-dbus.slice/dbus.service")),
                &pressure(3),
            )
            .says(&file("system.slice/sshd.service"), &pressure(77));

        let waited = machine.reading().waited;

        assert_eq!(
            waited.into_iter().collect::<Vec<_>>(),
            [
                (format!("{app}/app-dbus.slice/dbus.service"), 3),
                (format!("{app}/app-slack.scope"), 5901),
            ]
        );
    }

    fn reading(held: &[(&str, u64)], waited: &[(&str, u64)]) -> Reading {
        let map = |pairs: &[(&str, u64)]| {
            pairs
                .iter()
                .map(|(name, amount)| ((*name).to_owned(), *amount))
                .collect()
        };
        Reading {
            held: map(held),
            waited: map(waited),
            ..Reading::default()
        }
    }

    // One born since grew by all it holds, one gone since by nothing, and
    // growth under 16 MiB is two files read a moment apart.
    #[test]
    fn a_cgroup_that_grew_by_16_mib_or_more_is_named_largest_first() {
        let before = reading(
            &[
                ("a/steady.service", 500 * MIB),
                ("a/grows.service", 100 * MIB),
                ("a/gone.service", 900 * MIB),
                ("a/shrinks.service", 300 * MIB),
                ("a/barely.service", 10 * MIB),
                ("a/least.service", 4 * MIB),
            ],
            &[],
        );
        let after = reading(
            &[
                ("a/steady.service", 500 * MIB),
                ("a/grows.service", 164 * MIB),
                ("a/shrinks.service", 100 * MIB),
                ("a/barely.service", 26 * MIB - 1),
                ("a/born.scope", 1312 * MIB),
                ("a/least.service", 20 * MIB),
            ],
            &[],
        );

        let grew = after.grew(&before);

        assert_eq!(
            grew,
            [
                ("a/born.scope".to_owned(), 1312 * MIB),
                ("a/grows.service".to_owned(), 64 * MIB),
                ("a/least.service".to_owned(), 16 * MIB),
            ]
        );
    }

    #[test]
    fn no_more_than_three_cgroups_that_grew_are_named() {
        let grown: Vec<(String, u64)> = (1..=5)
            .map(|n| (format!("a/{n}.scope"), n * 100 * MIB))
            .collect();
        let held: Vec<(&str, u64)> = grown.iter().map(|(name, b)| (name.as_str(), *b)).collect();

        let grew = reading(&held, &[]).grew(&Reading::default());

        let names: Vec<&str> = grew.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["a/5.scope", "a/4.scope", "a/3.scope"]);
    }

    #[test]
    fn the_programs_that_waited_at_all_are_named_longest_first() {
        let before = reading(
            &[],
            &[
                ("app.slice/quiet.scope", 40),
                ("app.slice/slack.scope", 100),
            ],
        );
        let after = reading(
            &[],
            &[
                ("app.slice/quiet.scope", 40),
                ("app.slice/slack.scope", 101),
                ("app.slice/chrome.scope", 5901),
            ],
        );

        let stalled = after.stalled(&before);

        assert_eq!(
            stalled,
            [
                ("app.slice/chrome.scope".to_owned(), 5901),
                ("app.slice/slack.scope".to_owned(), 1),
            ]
        );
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
            huge_pages: 1,
            huge_page_fallbacks: 0,
            refaults: 1,
            major_faults: 0,
            ceiling_hits: 1,
            disk_wait_us: 0,
        };
        assert_eq!(
            named(every, &[("system.slice", 64 * MIB)]),
            "its own ceiling, direct reclaim, compaction, pages read back behind system.slice"
        );
        let faulted = Counts {
            major_faults: 3,
            ..Counts::default()
        };
        assert_eq!(named(faulted, &[]), "pages read back");
    }

    // A huge page given or gone without says what a compaction was for,
    // and a wait for the disk what reading pages back cost: none is a
    // kind of memory wait itself, nor is a cgroup that grew while no
    // count rose.
    #[test]
    fn a_stall_beside_which_no_kinds_count_rose_is_unnamed() {
        let given = Counts {
            huge_pages: 9,
            huge_page_fallbacks: 2,
            disk_wait_us: 6012,
            ..Counts::default()
        };
        assert_eq!(named(given, &[("system.slice", 640 * MIB)]), "unnamed");
        assert_eq!(named(Counts::default(), &[]), "unnamed");
    }
}
