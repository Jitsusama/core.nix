//! Gives back the page cache that ended work leaves in a cgroup under the
//! ceiling's slice, once the slice fills its ceiling.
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
//! So each look walks the slice and notes when each cgroup under it was
//! first seen with nothing running, as `populated 0` in its `cgroup.events`
//! says. Once the slice is within the ceiling's own step of its ceiling
//! (src/ceiling.rs's `filled`), each cgroup ended for [`IDLE_FOR`] running
//! is asked through its `memory.reclaim` for its inactive cache alone
//! (`swappiness=0`), the largest first, until the slice is short of its
//! ceiling again. A quest between two of its commands is idle seconds or
//! minutes, so it keeps its cache for its next command; and a ceiling
//! that rose for cache nobody has read in ten minutes would only hand
//! jobs memory the rest of the machine could use, so the giver acts at
//! the fill the ceiling rises at, not later. The slice and each cgroup are
//! read again before each ask, since an ask can take a second. A cgroup
//! asked isn't asked again for [`AGAIN`], whatever it kept, so cache still
//! being written back at an ask is taken at a later one, and memory
//! reclaim can't take isn't asked for every look.
//!
//! It runs wherever the sorter is given `--ceiling`, so it goes with that
//! flag.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::{ceiling, door};

const MIB: u64 = 1 << 20;

/// How long a cgroup must have had nothing running to be asked: longer
/// than a session takes between two commands, so only work that has ended
/// gives its cache back.
pub const IDLE_FOR: Duration = Duration::from_mins(10);

/// How long a cgroup asked waits before it may be asked again.
pub const AGAIN: Duration = Duration::from_mins(10);

/// The least inactive cache an ended cgroup must hold to be asked: less
/// isn't worth a reclaim's walk.
pub const WORTH: u64 = 64 * MIB;

/// How often the slice is looked at.
pub const EVERY: Duration = Duration::from_secs(10);

/// What a cgroup is asked to give back: its path and how many bytes.
pub type Ask = Box<dyn FnMut(&Path, u64) -> io::Result<()> + Send>;

/// The kernel's own ask: `bytes` of the cgroup's file pages, through its
/// `memory.reclaim`. It answers an ask it couldn't meet whole with
/// `EAGAIN`, having given what it could, and one it doesn't take with
/// `EINVAL`.
pub fn ask_the_kernel(cgroup: &Path, bytes: u64) -> io::Result<()> {
    fs::write(
        cgroup.join("memory.reclaim"),
        format!("{bytes} swappiness=0"),
    )
}

/// Whether `events`, a cgroup's `cgroup.events`, says nothing runs in it
/// or under it.
pub fn ended(events: &str) -> bool {
    events.lines().any(|line| line.trim() == "populated 0")
}

/// Whether a slice holding `current` is within the ceiling's step, of a
/// machine of `total`, of a ceiling of `high`: as full as the ceiling
/// counts a slice that's using it. With no ceiling it never is.
pub fn near(current: u64, high: u64, total: u64) -> bool {
    high != u64::MAX && current.saturating_add(ceiling::step(total)) >= high
}

/// A figure from the file at `path`, or why there's none.
fn figure(path: &Path) -> Result<u64, String> {
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    text.trim()
        .parse()
        .map_err(|_| format!("it says {:?}", text.trim()))
}

/// The inactive cache the cgroup at `cgroup` holds, from its
/// `memory.stat`, or why there's none.
fn cold(cgroup: &Path) -> Result<u64, String> {
    let stat = fs::read_to_string(cgroup.join("memory.stat")).map_err(|error| error.to_string())?;
    stat.lines()
        .find_map(|line| line.strip_prefix("inactive_file "))
        .and_then(|bytes| bytes.trim().parse().ok())
        .ok_or_else(|| "its memory.stat names no inactive_file".to_owned())
}

/// The cgroups under `slice` with nothing running, only the highest of
/// each such branch, since one asked gives back what those under it hold.
pub fn ended_under(slice: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut looking = vec![slice.to_path_buf()];
    while let Some(folder) = looking.pop() {
        // A cgroup removed as it's read holds nothing to give back.
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let cgroup = entry.path();
            // One removed as it's read has nothing in it to ask.
            let Ok(events) = fs::read_to_string(cgroup.join("cgroup.events")) else {
                continue;
            };
            if ended(&events) {
                found.push(cgroup);
            } else {
                looking.push(cgroup);
            }
        }
    }
    found
}

/// Looks at the slice and asks back ended work's cache.
pub struct Giver {
    slice: PathBuf,
    total: u64,
    ask: Ask,
    /// When each cgroup was first seen with nothing running, while it
    /// stays so.
    since: HashMap<PathBuf, Instant>,
    /// When each cgroup was last asked, until [`AGAIN`] has passed.
    asked: HashMap<PathBuf, Instant>,
    /// Whether the slice's use or ceiling couldn't be read at the last look,
    /// so that's said once rather than every look.
    blind: bool,
}

impl Giver {
    /// A giver for the slice at `slice`, on a machine of `total`, asking
    /// through `ask`.
    pub fn new(slice: &Path, total: u64, ask: Ask) -> Giver {
        Giver {
            slice: slice.to_path_buf(),
            total,
            ask,
            since: HashMap::new(),
            asked: HashMap::new(),
            blind: false,
        }
    }

    /// What the slice holds and its ceiling, saying once into `said` when
    /// they can't be read, and once when they can again.
    fn fill(&mut self, said: &mut Vec<String>) -> Option<(u64, u64)> {
        let read = figure(&self.slice.join("memory.current")).and_then(|current| {
            let high = fs::read_to_string(self.slice.join("memory.high"))
                .map_err(|error| error.to_string())?;
            let high = ceiling::high(&high).ok_or_else(|| format!("its ceiling says {high:?}"))?;
            Ok((current, high))
        });
        match read {
            Ok(fill) => {
                if self.blind {
                    said.push(format!(
                        "Can read what {} holds again, so ended work's cache can be given back.",
                        self.slice.display()
                    ));
                }
                self.blind = false;
                Some(fill)
            }
            Err(why) => {
                if !self.blind {
                    said.push(format!(
                        "Can't read what {} holds or its ceiling, so no ended work's cache is \
                         given back: {why}",
                        self.slice.display()
                    ));
                }
                self.blind = true;
                None
            }
        }
    }

    /// Looks once at `now`, and asks each cgroup ended for [`IDLE_FOR`] for
    /// its inactive cache while the slice is near its ceiling, saying what
    /// each gave back.
    pub fn step(&mut self, now: Instant) -> Vec<String> {
        let mut said = Vec::new();
        // Every look walks the slice, near its ceiling or not, so how long
        // each cgroup has been ended is known once it comes near.
        let found = ended_under(&self.slice);
        self.since.retain(|cgroup, _| found.contains(cgroup));
        for cgroup in &found {
            self.since.entry(cgroup.clone()).or_insert(now);
        }
        self.asked.retain(|cgroup, at| {
            found.contains(cgroup) && now.saturating_duration_since(*at) < AGAIN
        });
        let Some((current, high)) = self.fill(&mut said) else {
            return said;
        };
        if !near(current, high, self.total) {
            return said;
        }
        let mut due: Vec<(PathBuf, u64)> = found
            .into_iter()
            .filter(|cgroup| !self.asked.contains_key(cgroup))
            .filter(|cgroup| {
                self.since
                    .get(cgroup)
                    .is_some_and(|since| now.saturating_duration_since(*since) >= IDLE_FOR)
            })
            // One whose cache can't be read now is read again before it's
            // asked, which says why.
            .map(|cgroup| {
                let held = cold(&cgroup).unwrap_or(u64::MAX);
                (cgroup, held)
            })
            .filter(|(_, held)| *held > WORTH)
            .collect();
        due.sort_by(|one, other| other.1.cmp(&one.1).then_with(|| one.0.cmp(&other.0)));
        for (cgroup, _) in due {
            let Some(line) = self.give(&cgroup, now, &mut said) else {
                break;
            };
            said.push(line);
        }
        said
    }

    /// Asks `cgroup` at `now` for its inactive cache, having read the slice
    /// and the cgroup again. None once the slice is short of its ceiling,
    /// or can't be read, so no more are asked; otherwise what's said of it.
    fn give(&mut self, cgroup: &Path, now: Instant, said: &mut Vec<String>) -> Option<String> {
        let (current, high) = self.fill(said)?;
        if !near(current, high, self.total) {
            return None;
        }
        let name = cgroup
            .strip_prefix(&self.slice)
            .unwrap_or(cgroup)
            .display()
            .to_string();
        // A job started since the walk keeps its cgroup's cache, and one
        // gone has none: either way it isn't asked.
        let Ok(events) = fs::read_to_string(cgroup.join("cgroup.events")) else {
            return Some(format!("{name} went before it was asked for its cache."));
        };
        if !ended(&events) {
            self.since.remove(cgroup);
            return Some(format!("{name} runs work again, so its cache stays."));
        }
        let read = cold(cgroup).and_then(|inactive| {
            figure(&cgroup.join("memory.current")).map(|before| (inactive, before))
        });
        let (inactive, before) = match read {
            Ok(read) => read,
            Err(why) => {
                // Held off as if asked, so this is said once in AGAIN.
                self.asked.insert(cgroup.to_path_buf(), now);
                return Some(format!(
                    "Can't read what {name} holds, so it isn't asked: {why}"
                ));
            }
        };
        if inactive <= WORTH {
            return Some(format!(
                "{name} holds only {} MiB of inactive cache now, so it isn't asked.",
                inactive / MIB
            ));
        }
        let asked = (self.ask)(cgroup, inactive);
        self.asked.insert(cgroup.to_path_buf(), now);
        let Ok(after) = figure(&cgroup.join("memory.current")) else {
            return Some(format!(
                "{name} went as it was asked for its {} MiB of inactive cache.",
                inactive / MIB
            ));
        };
        let given = before.saturating_sub(after) / MIB;
        let fill = format!(
            "with the slice at {} MiB of its {} MiB ceiling",
            current / MIB,
            high / MIB
        );
        Some(match asked {
            Ok(()) => format!(
                "Gave back {given} MiB of cache ended work left in {name}, keeping {} MiB, {fill}.",
                after / MIB
            ),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => format!(
                "Gave back {given} MiB of cache ended work left in {name}, less than the {} MiB \
                 asked, keeping {} MiB, {fill}.",
                inactive / MIB,
                after / MIB
            ),
            Err(error) => format!(
                "{name} was asked for its {} MiB of inactive cache, {fill}, and the kernel \
                 refused: {error}",
                inactive / MIB
            ),
        })
    }
}

/// Gives back ended work's cache under `slice` for as long as the program
/// runs, on a thread of its own, since an ask can take a second.
pub fn watch(slice: &Path) {
    // Without the machine's memory the ceiling's step is unknown, and
    // that's said.
    let Some(total) = fs::read_to_string("/proc/meminfo")
        .ok()
        .as_deref()
        .and_then(door::total)
    else {
        eprintln!("Can't read the machine's memory, so no ended work's cache is given back.");
        return;
    };
    eprintln!(
        "Giving back the cache of work ended {} min under {} once it fills its ceiling.",
        IDLE_FOR.as_secs() / 60,
        slice.display()
    );
    let mut giver = Giver::new(slice, total, Box::new(ask_the_kernel));
    thread::spawn(move || {
        loop {
            for line in giver.step(Instant::now()) {
                eprintln!("{line}");
            }
            thread::sleep(EVERY);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    const GIB: u64 = 1 << 30;

    /// The machine the tests stand in for: 64 GiB, so the ceiling's step is
    /// 2 GiB.
    const TOTAL: u64 = 64 * GIB;

    /// A fresh folder of the test's own, standing in for the slice.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("leftovers-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the test's folder can be made");
        folder
    }

    /// Writes a cgroup at `path` holding `held`, `cold` of it inactive
    /// cache, populated or not.
    fn cgroup(path: &Path, held: u64, cold: u64, populated: bool) {
        fs::create_dir_all(path).expect("a stand-in cgroup can be made");
        fs::write(
            path.join("cgroup.events"),
            format!("populated {}\nfrozen 0\n", u8::from(populated)),
        )
        .expect("its events can be written");
        fs::write(path.join("memory.current"), format!("{held}\n"))
            .expect("its use can be written");
        fs::write(
            path.join("memory.stat"),
            format!("anon 0\nfile {held}\ninactive_file {cold}\n"),
        )
        .expect("its stat can be written");
    }

    /// A slice at `slice` holding `current` under a ceiling of `high`.
    fn slice(slice: &Path, current: u64, high: &str) {
        cgroup(slice, current, 0, true);
        fs::write(slice.join("memory.high"), format!("{high}\n"))
            .expect("its ceiling can be written");
    }

    /// The asks made, in order, by cgroup name and bytes.
    type Asked = Arc<Mutex<Vec<(String, u64)>>>;

    /// A giver over `jobs` whose asks are kept, and answered by `answer`,
    /// which may change the stand-in as the kernel would.
    fn giver(
        jobs: &Path,
        mut answer: impl FnMut(&Path, u64) -> io::Result<()> + Send + 'static,
    ) -> (Giver, Asked) {
        let asked: Asked = Arc::default();
        let kept = Arc::clone(&asked);
        let ask: Ask = Box::new(move |cgroup, bytes| {
            let name = cgroup.file_name().unwrap_or_default().to_string_lossy();
            kept.lock()
                .expect("the asks")
                .push((name.into_owned(), bytes));
            answer(cgroup, bytes)
        });
        (Giver::new(jobs, TOTAL, ask), asked)
    }

    /// What has been asked so far.
    fn asks(asked: &Asked) -> Vec<(String, u64)> {
        asked.lock().expect("the asks").clone()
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
    fn the_slice_is_near_within_the_ceilings_step_of_it() {
        assert!(
            near(10 * GIB, 12 * GIB, TOTAL),
            "10 GiB of 12 is within the 2 GiB step"
        );
        assert!(
            !near(10 * GIB - 1, 12 * GIB, TOTAL),
            "a byte short of 10 GiB of 12 is outside the step"
        );
        assert!(
            !near(60 * GIB, u64::MAX, TOTAL),
            "a slice with no ceiling is never near it"
        );
    }

    #[test]
    fn the_kernel_is_asked_for_file_pages_alone() {
        let cgroup = folder("kernel");
        ask_the_kernel(&cgroup, 5 * GIB).expect("the stand-in takes the ask");
        assert_eq!(
            fs::read_to_string(cgroup.join("memory.reclaim")).expect("the ask was written"),
            format!("{} swappiness=0", 5 * GIB),
            "the ask isn't the bytes and file pages alone"
        );
    }

    #[test]
    fn work_ended_long_enough_gives_back_its_inactive_cache_and_live_work_keeps_it() {
        let jobs = folder("gives");
        slice(&jobs, 11 * GIB, &(12 * GIB).to_string());
        let work = jobs.join("jobs-work.slice");
        let ended = work.join("jobs-work-quest.slice");
        cgroup(&work, 10 * GIB, 0, true);
        cgroup(&ended, 5 * GIB, 4 * GIB, false);
        cgroup(&ended.join("run-1.scope"), 3 * GIB, 3 * GIB, false);
        cgroup(&work.join("jobs-work-other.slice"), 4 * GIB, 4 * GIB, true);
        cgroup(&work.join("jobs-work-small.slice"), WORTH, WORTH, false);
        // The kernel gives all but 49 MiB back.
        let (mut giver, asked) = giver(&jobs, |cgroup, _| {
            fs::write(cgroup.join("memory.current"), format!("{}\n", 49 * MIB))
        });
        let began = Instant::now();
        assert!(
            giver.step(began).is_empty(),
            "a cgroup just seen ended was asked or something was said"
        );
        assert!(
            asks(&asked).is_empty(),
            "a cgroup just seen ended was asked"
        );
        let said = giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-quest.slice".to_owned(), 4 * GIB)],
            "only the ended quest's slice should be asked, for its inactive cache"
        );
        assert_eq!(
            said,
            vec![format!(
                "Gave back {} MiB of cache ended work left in \
                 jobs-work.slice/jobs-work-quest.slice, keeping 49 MiB, with the slice at {} \
                 MiB of its {} MiB ceiling.",
                5 * 1024 - 49,
                11 * 1024,
                12 * 1024
            )],
            "the line doesn't say what was given back"
        );
    }

    #[test]
    fn work_that_ran_again_between_looks_starts_its_idle_time_afresh() {
        let jobs = folder("afresh");
        slice(&jobs, 11 * GIB, &(12 * GIB).to_string());
        let quest = jobs.join("jobs-work-quest.slice");
        cgroup(&quest, 5 * GIB, 4 * GIB, false);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        cgroup(&quest, 5 * GIB, 4 * GIB, true);
        giver.step(began + Duration::from_mins(5));
        cgroup(&quest, 5 * GIB, 4 * GIB, false);
        let ended_again = began + Duration::from_mins(6);
        giver.step(ended_again);
        giver.step(began + IDLE_FOR);
        assert!(
            asks(&asked).is_empty(),
            "a quest that ran a command five minutes ago was asked"
        );
        giver.step(ended_again + IDLE_FOR);
        assert_eq!(
            asks(&asked).len(),
            1,
            "a quest ended IDLE_FOR since its last command wasn't asked"
        );
    }

    #[test]
    fn short_of_its_ceiling_the_cache_stays() {
        let jobs = folder("stays");
        slice(&jobs, 9 * GIB, &(12 * GIB).to_string());
        cgroup(&jobs.join("jobs-work-quest.slice"), 5 * GIB, 4 * GIB, false);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        assert!(
            giver.step(began + IDLE_FOR).is_empty(),
            "9 GiB of 12 is outside the step, yet something was said"
        );
        assert!(
            asks(&asked).is_empty(),
            "cache was asked back short of the ceiling"
        );
    }

    #[test]
    fn a_slice_with_no_ceiling_keeps_its_cache() {
        let jobs = folder("no-ceiling");
        slice(&jobs, 40 * GIB, "max");
        cgroup(&jobs.join("jobs-work-quest.slice"), 5 * GIB, 4 * GIB, false);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        assert!(
            asks(&asked).is_empty(),
            "cache was asked back with no ceiling to meet"
        );
    }

    #[test]
    fn a_ceiling_that_cant_be_read_asks_nothing_and_says_so_once() {
        let jobs = folder("blind");
        slice(&jobs, 11 * GIB, &(12 * GIB).to_string());
        fs::remove_file(jobs.join("memory.high")).expect("the ceiling can be taken away");
        cgroup(&jobs.join("jobs-work-quest.slice"), 5 * GIB, 4 * GIB, false);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        let first = giver.step(began);
        assert_eq!(
            first.len(),
            1,
            "an unreadable ceiling should be said once, not {first:?}"
        );
        assert!(
            first[0].starts_with("Can't read what"),
            "the line doesn't say the ceiling can't be read: {first:?}"
        );
        assert!(
            giver.step(began + IDLE_FOR).is_empty(),
            "an unreadable ceiling was said again"
        );
        assert!(
            asks(&asked).is_empty(),
            "a slice whose ceiling can't be read was asked of"
        );
    }

    #[test]
    fn a_cgroup_asked_waits_again_before_it_is_asked_again() {
        // The stand-in's memory doesn't fall, as with cache still being
        // written back at the ask.
        let jobs = folder("again");
        slice(&jobs, 11 * GIB, &(12 * GIB).to_string());
        cgroup(&jobs.join("jobs-work-quest.slice"), 5 * GIB, 4 * GIB, false);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked).len(),
            1,
            "the first look past IDLE_FOR didn't ask"
        );
        giver.step(began + IDLE_FOR + AGAIN.saturating_sub(Duration::from_secs(1)));
        assert_eq!(asks(&asked).len(), 1, "it was asked again inside AGAIN");
        giver.step(began + IDLE_FOR + AGAIN);
        assert_eq!(
            asks(&asked).len(),
            2,
            "it wasn't asked again once AGAIN had passed"
        );
    }

    #[test]
    fn the_largest_is_asked_first_and_asking_stops_once_the_slice_is_short() {
        let jobs = folder("stops");
        slice(&jobs, 11 * GIB, &(12 * GIB).to_string());
        cgroup(&jobs.join("jobs-work-a.slice"), 3 * GIB, 2 * GIB, false);
        cgroup(&jobs.join("jobs-work-b.slice"), 4 * GIB, 3 * GIB, false);
        // Each ask takes the slice down by what it was asked for.
        let slice_path = jobs.clone();
        let (mut giver, asked) = giver(&jobs, move |_, bytes| {
            let current: u64 = fs::read_to_string(slice_path.join("memory.current"))
                .expect("the slice's use")
                .trim()
                .parse()
                .expect("a figure");
            fs::write(
                slice_path.join("memory.current"),
                format!("{}\n", current - bytes),
            )
        });
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-b.slice".to_owned(), 3 * GIB)],
            "the largest should be asked alone, the slice short of its ceiling after it"
        );
    }

    #[test]
    fn a_refused_ask_says_the_kernels_error() {
        let jobs = folder("refused");
        slice(&jobs, 11 * GIB, &(12 * GIB).to_string());
        cgroup(&jobs.join("jobs-work-quest.slice"), 5 * GIB, 4 * GIB, false);
        let (mut giver, _) = giver(&jobs, |_, _| Err(io::Error::from_raw_os_error(22)));
        let began = Instant::now();
        giver.step(began);
        let said = giver.step(began + IDLE_FOR);
        assert_eq!(
            said.len(),
            1,
            "a refused ask should be said once, not {said:?}"
        );
        assert!(
            said[0].contains("the kernel refused") && !said[0].starts_with("Gave back"),
            "a refused ask reads as a give-back: {said:?}"
        );
    }

    #[test]
    fn a_cgroup_gone_as_it_was_asked_claims_nothing() {
        let jobs = folder("gone");
        slice(&jobs, 11 * GIB, &(12 * GIB).to_string());
        cgroup(&jobs.join("jobs-work-quest.slice"), 5 * GIB, 4 * GIB, false);
        let (mut giver, _) = giver(&jobs, |cgroup, _| {
            fs::remove_file(cgroup.join("memory.current"))?;
            Err(io::Error::from_raw_os_error(2))
        });
        let began = Instant::now();
        giver.step(began);
        let said = giver.step(began + IDLE_FOR);
        assert_eq!(
            said,
            vec![format!(
                "jobs-work-quest.slice went as it was asked for its {} MiB of inactive cache.",
                4 * 1024
            )],
            "a cgroup gone as it was asked should claim nothing given back"
        );
    }
}
