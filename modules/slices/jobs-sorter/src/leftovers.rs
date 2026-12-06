//! Gives back the page cache that ended work leaves in a cgroup under the
//! ceiling's slice, once the slice nears its ceiling.
//!
//! A cgroup keeps the cache its work read after the work ends, charged
//! against the slice's ceiling for as long as the cgroup stays. On 5
//! December one quest's work slice under jobs.slice held 5.18 GB with no
//! process in it, 4.90 GB of it inactive cache from git over World trees,
//! while jobs.slice sat at 9.92 GB of its 11.84 GB ceiling and had waited on
//! memory 1.6% of the last five minutes. Given back, it left 49 MB.
//!
//! Reclaim at the ceiling doesn't take the oldest cache first across the
//! slice: mm/vmscan.c's `shrink_node_memcgs` walks every cgroup under it
//! and scans each by its size (`get_nr_to_scan`), the multi-generation
//! LRU's ages being kept per cgroup. So cache nothing will read again is
//! taken only as fast as the live jobs' working sets beside it, and a slice
//! full of it pushes live work into reclaim. A cgroup that's removed is
//! scraped first, whole, but a slice left loaded, as a quest's work slice
//! is between its jobs, never is.
//!
//! So once the slice holds more than [`NEAR`] of its ceiling, each cgroup
//! under it with nothing running, as `populated 0` in its `cgroup.events`
//! says, holding more than [`WORTH`], is asked through its `memory.reclaim`
//! for all it holds, cache alone (`swappiness=0`). Short of the ceiling the
//! cache stays, for the next job over the same files. Nothing runs where
//! it asks, so it slows nothing but its own thread, unless a job starts
//! there as it asks. A cgroup that gave back less than all is asked again
//! only once it holds [`WORTH`] more than it kept, so memory reclaim can't
//! take is never asked for every look.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use crate::ceiling;

const MIB: u64 = 1 << 20;

/// How full of its ceiling the slice must be, as a percentage, for ended
/// work's cache to be given back: three quarters, so there's a quarter
/// left to take it in before live work meets the ceiling.
pub const NEAR: u64 = 75;

/// The least a cgroup with nothing running must hold to be asked: less is
/// not worth a reclaim's walk.
pub const WORTH: u64 = 64 * MIB;

/// How often the slice is looked at.
pub const EVERY: Duration = Duration::from_secs(10);

/// Whether `events`, a cgroup's `cgroup.events`, says nothing runs in it
/// or under it.
pub fn ended(events: &str) -> bool {
    events.lines().any(|line| line.trim() == "populated 0")
}

/// Whether a slice holding `current` is past [`NEAR`] of a ceiling of
/// `high`; with no ceiling it never is.
pub fn near(current: u64, high: u64) -> bool {
    high != u64::MAX && u128::from(current) * 100 > u128::from(high) * u128::from(NEAR)
}

/// A number of bytes, as a cgroup's `memory.current` holds it.
fn bytes(path: &Path) -> Option<u64> {
    // None for a cgroup gone as it's read, which each caller takes as one
    // with nothing to give back or no telling.
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// The cgroups under `slice` with nothing running and more than [`WORTH`]
/// held, and what each holds. Only the highest of such cgroups is named,
/// since one asked gives back what those under it hold too.
pub fn leftovers(slice: &Path) -> Vec<(PathBuf, u64)> {
    let mut found = Vec::new();
    let mut looking = vec![slice.to_path_buf()];
    while let Some(folder) = looking.pop() {
        // A cgroup removed as it's read holds nothing to give back.
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let cgroup = entry.path();
            // Only a cgroup has events, and one gone as it's read, or a
            // file beside them, has none: there's nothing in it to ask.
            let Ok(events) = fs::read_to_string(cgroup.join("cgroup.events")) else {
                continue;
            };
            if !ended(&events) {
                looking.push(cgroup);
                continue;
            }
            // One gone as it's read, or without the memory controller,
            // holds nothing this could ask back.
            if let Some(held) = bytes(&cgroup.join("memory.current"))
                && held > WORTH
            {
                found.push((cgroup, held));
            }
        }
    }
    found.sort();
    found
}

/// Looks at the slice and asks back ended work's cache.
pub struct Giver {
    slice: PathBuf,
    /// What each cgroup asked kept after its last ask, so one that couldn't
    /// give it all back is asked again only once it holds more.
    kept: HashMap<PathBuf, u64>,
}

impl Giver {
    /// A giver for the slice at `slice`.
    pub fn new(slice: &Path) -> Giver {
        Giver {
            slice: slice.to_path_buf(),
            kept: HashMap::new(),
        }
    }

    /// Looks once, and asks each ended cgroup for its cache if the slice
    /// is near its ceiling, saying what each gave back.
    pub fn step(&mut self) -> Vec<String> {
        // A slice whose use or ceiling can't be read gives nothing back:
        // without them there's no telling it's near.
        let (Some(current), Some(high)) = (
            bytes(&self.slice.join("memory.current")),
            fs::read_to_string(self.slice.join("memory.high"))
                .ok()
                .as_deref()
                .and_then(ceiling::high),
        ) else {
            return Vec::new();
        };
        // Short of its ceiling the slice isn't walked, which most looks are.
        if !near(current, high) {
            return Vec::new();
        }
        let found = leftovers(&self.slice);
        // A cgroup gone, or running work again, starts afresh.
        self.kept
            .retain(|cgroup, _| found.iter().any(|(other, _)| other == cgroup));
        let mut said = Vec::new();
        for (cgroup, held) in found {
            if self
                .kept
                .get(&cgroup)
                .is_some_and(|kept| held < kept.saturating_add(WORTH))
            {
                continue;
            }
            // The kernel answers an ask it couldn't give whole with an
            // error, having given what it could, so what's kept is read
            // back rather than taken from the answer.
            let asked = fs::write(
                cgroup.join("memory.reclaim"),
                format!("{held} swappiness=0"),
            );
            // One gone as it gave back kept nothing.
            let kept = bytes(&cgroup.join("memory.current")).unwrap_or(0);
            self.kept.insert(cgroup.clone(), kept);
            let name = cgroup.file_name().unwrap_or_default().to_string_lossy();
            said.push(format!(
                "Gave back {} MiB of cache that ended work left in {name}, keeping {} MiB{}, \
                 with the slice at {} MiB of its {} MiB ceiling.",
                held.saturating_sub(kept) / MIB,
                kept / MIB,
                if asked.is_ok() {
                    ""
                } else {
                    " it couldn't give back"
                },
                current / MIB,
                high / MIB,
            ));
        }
        said
    }
}

/// Gives back ended work's cache for as long as the program runs, on a
/// thread of its own, since an ask can take a second.
pub fn watch(slice: &Path) {
    let mut giver = Giver::new(slice);
    thread::spawn(move || {
        loop {
            for line in giver.step() {
                eprintln!("{line}");
            }
            thread::sleep(EVERY);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1 << 30;

    /// A fresh folder of the test's own, standing in for the slice.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("leftovers-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the test's folder can be made");
        folder
    }

    /// Writes a cgroup at `path` holding `held`, populated or not.
    fn cgroup(path: &Path, held: u64, populated: bool) {
        fs::create_dir_all(path).expect("a stand-in cgroup can be made");
        fs::write(
            path.join("cgroup.events"),
            format!("populated {}\nfrozen 0\n", u8::from(populated)),
        )
        .expect("its events can be written");
        fs::write(path.join("memory.current"), format!("{held}\n"))
            .expect("its use can be written");
    }

    /// A slice at `slice` holding `current` under a ceiling of `high`.
    fn slice(slice: &Path, current: u64, high: &str) {
        cgroup(slice, current, true);
        fs::write(slice.join("memory.high"), format!("{high}\n"))
            .expect("its ceiling can be written");
    }

    /// What was asked of the cgroup at `path`, if anything.
    fn asked(path: &Path) -> Option<String> {
        // No file is no ask, which is what the tests look for.
        fs::read_to_string(path.join("memory.reclaim")).ok()
    }

    #[test]
    fn only_a_cgroup_with_nothing_running_has_ended() {
        assert!(
            ended("populated 0\nfrozen 0\n"),
            "populated 0 is a cgroup with nothing running"
        );
        assert!(
            !ended("populated 1\nfrozen 0\n"),
            "populated 1 is a cgroup with work running"
        );
    }

    #[test]
    fn the_slice_is_near_past_three_quarters_of_its_ceiling() {
        assert!(
            near(10 * GIB, 12 * GIB),
            "10 GiB of 12 is past three quarters"
        );
        assert!(
            !near(9 * GIB, 12 * GIB),
            "9 GiB of 12 is three quarters, not past it"
        );
        assert!(
            !near(60 * GIB, u64::MAX),
            "a slice with no ceiling is never near it"
        );
    }

    #[test]
    fn near_its_ceiling_ended_work_gives_back_its_cache_and_live_work_keeps_it() {
        let jobs = folder("gives");
        slice(&jobs, 10 * GIB, &(12 * GIB).to_string());
        let ended = jobs.join("jobs-work.slice/jobs-work-quest.slice");
        let live = jobs.join("jobs-work.slice/jobs-work-other.slice");
        let small = jobs.join("jobs-work.slice/jobs-work-small.slice");
        cgroup(&jobs.join("jobs-work.slice"), 9 * GIB, true);
        cgroup(&ended, 5 * GIB, false);
        cgroup(&ended.join("run-1.scope"), 4 * GIB, false);
        cgroup(&live, 4 * GIB, true);
        cgroup(&small, WORTH, false);
        let said = Giver::new(&jobs).step();
        assert_eq!(
            asked(&ended),
            Some(format!("{} swappiness=0", 5 * GIB)),
            "the ended slice wasn't asked for all it holds, cache alone"
        );
        assert_eq!(
            asked(&ended.join("run-1.scope")),
            None,
            "a cgroup under one asked was asked again on its own"
        );
        assert_eq!(asked(&live), None, "a slice with work running was asked");
        assert_eq!(
            asked(&small),
            None,
            "a cgroup holding no more than WORTH was asked"
        );
        assert_eq!(said.len(), 1, "one ask should say one line, not {said:?}");
    }

    #[test]
    fn short_of_its_ceiling_the_cache_stays() {
        let jobs = folder("stays");
        slice(&jobs, 8 * GIB, &(12 * GIB).to_string());
        let ended = jobs.join("jobs-work-quest.slice");
        cgroup(&ended, 5 * GIB, false);
        assert!(
            Giver::new(&jobs).step().is_empty(),
            "8 GiB of 12 is short of NEAR, yet something was said"
        );
        assert_eq!(
            asked(&ended),
            None,
            "cache was asked back short of the ceiling"
        );
    }

    #[test]
    fn a_slice_with_no_ceiling_keeps_its_cache() {
        let jobs = folder("no-ceiling");
        slice(&jobs, 40 * GIB, "max");
        let ended = jobs.join("jobs-work-quest.slice");
        cgroup(&ended, 5 * GIB, false);
        assert!(
            Giver::new(&jobs).step().is_empty(),
            "a slice at max was taken as near its ceiling"
        );
        assert_eq!(
            asked(&ended),
            None,
            "cache was asked back with no ceiling to meet"
        );
    }

    #[test]
    fn a_cgroup_that_kept_some_is_asked_again_only_once_it_holds_more() {
        // A stand-in's memory.current doesn't fall when it's asked, so
        // each ask here keeps all it held, as memory reclaim can't take
        // would.
        let jobs = folder("kept");
        slice(&jobs, 10 * GIB, &(12 * GIB).to_string());
        let ended = jobs.join("jobs-work-quest.slice");
        cgroup(&ended, GIB, false);
        let mut giver = Giver::new(&jobs);
        assert_eq!(giver.step().len(), 1, "the first look didn't ask");
        fs::remove_file(ended.join("memory.reclaim")).expect("the ask can be cleared");
        assert!(
            giver.step().is_empty(),
            "it asked again for what it couldn't give back"
        );
        assert_eq!(
            asked(&ended),
            None,
            "it asked again holding no more than it kept"
        );
        cgroup(&ended, GIB + WORTH, false);
        assert_eq!(
            giver.step().len(),
            1,
            "it held WORTH more than it kept, yet wasn't asked again"
        );
    }
}
