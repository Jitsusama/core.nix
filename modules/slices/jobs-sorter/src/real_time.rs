//! Takes real time from work. A thread on `SCHED_FIFO` or `SCHED_RR` runs
//! ahead of every ordinary thread whatever its cgroup's weight, since the
//! kernel has no real-time group scheduling. The account may take real
//! time, for call audio, and so may what an agent starts: a headless
//! compositor asks for it as it starts. So each real-time thread under a
//! `--no-real-time` cgroup goes back to the ordinary policy, and its
//! process's real-time limit drops to none, hard limit too, so neither it
//! nor anything it starts afterwards can take real time again.
//!
//! A thread takes real time by asking for it, or runs with what another
//! gave it, and either way its cgroup uses the processors. So real time is
//! looked for only in the cgroups that have used them since the last look
//! ([`Ran`]): on 18 December, with a thousand idle processes under jobs,
//! listing each one's threads and asking each one's policy was a tenth of
//! the sorter's time, to find what the look before had found. A thread
//! given real time as it sleeps runs ahead of nothing until it runs, and
//! then its cgroup has run.
//!
//! A cgroup's use counts all that the cgroups under it used, so one that
//! has used nothing since the last look holds none that has, and none
//! under it is asked: asking each of 170 idle scopes what it had used was
//! then the most the sorter opened, a file each.

use std::collections::{HashMap, HashSet};
use std::ffi::{c_int, c_ulong};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::kept;

/// Looked for on every fifth pass. Reading each thread's policy took 7 ms
/// of CPU for 523 threads, 0.7% of a core at a pass a second; a fifth of
/// that leaves a thread real time for at most five passes, and its own
/// limit stops it running more than 200 ms at a time meanwhile. Each
/// policy was then read from the thread's stat, a file the kernel writes
/// 52 fields of, and on 18 December that was most of a tenth of the
/// sorter's time over 1,068 processes; the kernel is asked for the policy
/// alone instead, one call a thread.
pub const EVERY: u32 = 5;

/// How many looks go by before real time is looked for in every cgroup
/// whatever it has used: a minute of them, so a kernel that counted a
/// cgroup's use otherwise would leave a thread its real time that long at
/// most.
pub const WHOLE: u32 = 12;

/// What each cgroup had used of the processors when real time was last
/// looked for in it.
#[derive(Default)]
pub struct Ran {
    used: HashMap<PathBuf, u64>,
    /// How many looks there have been since every cgroup was looked in.
    looks: u32,
}

impl Ran {
    /// Which of the cgroups listed under each of `roots`, the root itself
    /// among them where it lists processes, have used the processors
    /// since each was last asked of, `used` saying what one has, in any
    /// unit that only grows and counts what the cgroups under it used:
    /// one not asked of before has, and so has one whose use can't be
    /// read. Under a root that has used nothing since, none is asked and
    /// none has. Every [`WHOLE`] asks all have. A cgroup not among them
    /// is forgotten.
    pub fn since<'a>(
        &mut self,
        roots: impl IntoIterator<Item = (&'a Path, Vec<&'a Path>)>,
        mut used: impl FnMut(&Path) -> Option<u64>,
    ) -> HashSet<&'a Path> {
        self.looks += 1;
        if self.looks >= WHOLE {
            self.looks = 0;
            self.used.clear();
        }
        let mut now = HashMap::new();
        let mut ran = HashSet::new();
        for (root, cgroups) in roots {
            let still = self.asked(root, &mut used, &mut now);
            for cgroup in cgroups {
                if cgroup == root {
                    if !still {
                        ran.insert(cgroup);
                    }
                } else if now.contains_key(cgroup) {
                    // Listed twice, and asked of the first time.
                } else if let Some((path, had)) =
                    still.then(|| self.used.remove_entry(cgroup)).flatten()
                {
                    now.insert(path, had);
                } else if !self.asked(cgroup, &mut used, &mut now) {
                    ran.insert(cgroup);
                }
            }
        }
        self.used = now;
        ran
    }

    /// Asks what `cgroup` has used, keeping the answer in `now`, and says
    /// whether that is what it had used when last asked.
    fn asked(
        &self,
        cgroup: &Path,
        mut used: impl FnMut(&Path) -> Option<u64>,
        now: &mut HashMap<PathBuf, u64>,
    ) -> bool {
        let Some(used) = used(cgroup) else {
            return false;
        };
        now.insert(cgroup.to_path_buf(), used);
        self.used.get(cgroup) == Some(&used)
    }

    /// Whether `cgroup` was among those last asked of.
    pub fn holds(&self, cgroup: &Path) -> bool {
        self.used.contains_key(cgroup)
    }
}

/// Each cgroup's cpu.stat, kept open from one look to the next
/// (`src/kept.rs`): beside a queue a third of whose cgroups run something
/// each second, every look asks each of 170 scopes what it has used.
#[derive(Default)]
pub struct Uses(kept::Kept<PathBuf>);

impl Uses {
    /// What the cgroup at `path` has used of the processors, in
    /// microseconds, as its cpu.stat says first.
    pub fn of(&mut self, path: &Path) -> Option<u64> {
        // One that can't be read is looked in as one that has run.
        let stat = self.0.read(path, || path.join("cpu.stat"))?;
        usage(stat)
    }

    /// Closes the cpu.stat of each cgroup `keeps` doesn't take.
    pub fn keep_only(&mut self, keeps: impl Fn(&Path) -> bool) {
        self.0.keep_only(|cgroup| keeps(cgroup));
    }
}

/// The processor time a cgroup's cpu.stat says it has used.
fn usage(stat: &str) -> Option<u64> {
    stat.lines()
        .find_map(|line| line.strip_prefix("usage_usec "))?
        .trim()
        .parse()
        .ok()
}

const SCHED_FIFO: u64 = 1;
const SCHED_RR: u64 = 2;
const SCHED_OTHER: c_int = 0;
/// Kept when a thread holds it, since a process without privilege may
/// not clear it.
const SCHED_RESET_ON_FORK: c_int = 0x4000_0000;
const RLIMIT_RTPRIO: c_int = 14;
const ESRCH: i32 = 3;
const EPERM: i32 = 1;

#[repr(C)]
struct Limit {
    soft: c_ulong,
    hard: c_ulong,
}

#[repr(C)]
struct Param {
    priority: c_int,
}

unsafe extern "C" {
    fn prlimit(pid: c_int, resource: c_int, new: *const Limit, old: *mut Limit) -> c_int;
    fn sched_setscheduler(pid: c_int, policy: c_int, param: *const Param) -> c_int;
    fn sched_getscheduler(pid: c_int) -> c_int;
}

/// The scheduling policy in what the kernel answers of a thread's, which
/// carries the thread's reset-on-fork beside it, or none in an answer that
/// is a failure, as one for a thread that has gone is.
fn plain(answer: c_int) -> Option<u64> {
    let reset_on_fork = u64::from(SCHED_RESET_ON_FORK.unsigned_abs());
    u64::try_from(answer)
        .ok()
        .map(|policy| policy & !reset_on_fork)
}

/// A thread's scheduling policy, as the kernel says it.
fn policy_of(tid: c_int) -> Option<u64> {
    // SAFETY: the call takes a thread's id and nothing else.
    plain(unsafe { sched_getscheduler(tid) })
}

/// Whether a policy runs a thread ahead of every ordinary one.
pub fn is_real_time(policy: u64) -> bool {
    policy == SCHED_FIFO || policy == SCHED_RR
}

/// A process's threads that run in real time.
fn real_time_threads(pid: u32) -> Vec<u32> {
    let Ok(entries) = fs::read_dir(format!("/proc/{pid}/task")) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
        .filter(|tid| {
            c_int::try_from(*tid)
                .ok()
                .and_then(policy_of)
                .is_some_and(is_real_time)
        })
        .collect()
}

/// Lowers a process's real-time limit to none, hard limit too.
fn forbid(pid: c_int) -> io::Result<()> {
    let none = Limit { soft: 0, hard: 0 };
    // SAFETY: `none` outlives the call, and no old limit is asked for.
    let done = unsafe { prlimit(pid, RLIMIT_RTPRIO, &raw const none, std::ptr::null_mut()) };
    if done == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Puts one thread back on the ordinary policy, keeping its nice value and
/// any reset-on-fork it holds.
fn demote(tid: c_int) -> io::Result<()> {
    let param = Param { priority: 0 };
    for policy in [SCHED_OTHER, SCHED_OTHER | SCHED_RESET_ON_FORK] {
        // SAFETY: `param` outlives the call.
        if unsafe { sched_setscheduler(tid, policy, &raw const param) } == 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(EPERM) {
            return Err(error);
        }
    }
    Err(io::Error::from_raw_os_error(EPERM))
}

/// Takes real time from every thread of `pids`, the processes under
/// `dir`, saying what it took. A process that left meanwhile is no loss;
/// anything else is said once.
pub fn take(pids: &[u32], dir: &Path, warned: &mut bool) {
    for &pid in pids {
        let threads = real_time_threads(pid);
        let Ok(id) = c_int::try_from(pid) else {
            continue;
        };
        if threads.is_empty() {
            continue;
        }
        // The limit first, so the process can't take real time back.
        let mut result = forbid(id);
        let mut taken = 0;
        for tid in &threads {
            let Ok(tid) = c_int::try_from(*tid) else {
                continue;
            };
            match demote(tid) {
                Ok(()) => taken += 1,
                Err(error) if result.is_ok() => result = Err(error),
                Err(_) => {}
            }
        }
        // A name is the program's own to choose, so one that holds a
        // newline can't start a journal line of its own.
        let comm = fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
        let comm = comm.trim().escape_debug();
        match result {
            Ok(()) => eprintln!(
                "Took real time from {comm} ({pid}), work under {}: {taken} of {} threads.",
                dir.display(),
                threads.len()
            ),
            Err(error) if error.raw_os_error() == Some(ESRCH) => {}
            Err(error) if !*warned => {
                eprintln!("Couldn't take real time from {comm} ({pid}): {error}");
                *warned = true;
            }
            Err(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" {
        fn gettid() -> c_int;
    }

    use std::cell::RefCell;

    #[test]
    fn a_policy_is_read_apart_from_the_reset_on_fork_beside_it() {
        assert_eq!(plain(2), Some(SCHED_RR));
        assert_eq!(plain(1 | SCHED_RESET_ON_FORK), Some(SCHED_FIFO));
        assert_eq!(plain(SCHED_OTHER | SCHED_RESET_ON_FORK), Some(0));
    }

    /// Which of the cgroups a and b have run, a having used `a` and b `b`,
    /// each a root that lists processes itself, and a listed twice.
    fn ran(looked: &mut Ran, a: Option<u64>, b: Option<u64>) -> Vec<&'static str> {
        let used = |cgroup: &Path| if cgroup == Path::new("/c/a") { a } else { b };
        let (a, b) = (Path::new("/c/a"), Path::new("/c/b"));
        sorted(looked.since([(a, vec![a, a]), (b, vec![b])], used))
    }

    fn sorted(ran: HashSet<&Path>) -> Vec<&str> {
        let mut ran: Vec<&str> = ran.into_iter().filter_map(Path::to_str).collect();
        ran.sort_unstable();
        ran
    }

    /// Which of the scopes x and y under the slice /c/s have run, the
    /// slice having used `slice`, x `x` and y 9, with each cgroup `asked`
    /// of added to it.
    fn under(
        looked: &mut Ran,
        (slice, x): (u64, u64),
        asked: &RefCell<Vec<String>>,
    ) -> Vec<&'static str> {
        let used = |cgroup: &Path| {
            let name = cgroup.to_str().unwrap_or_default();
            asked.borrow_mut().push(name.to_owned());
            Some(match name {
                "/c/s" => slice,
                "/c/s/x" => x,
                _ => 9,
            })
        };
        let scopes = vec![Path::new("/c/s/x"), Path::new("/c/s/y")];
        sorted(looked.since([(Path::new("/c/s"), scopes)], used))
    }

    #[test]
    fn none_under_a_cgroup_that_has_not_run_is_asked() {
        let (mut looked, asked) = (Ran::default(), RefCell::new(Vec::new()));
        assert_eq!(under(&mut looked, (14, 5), &asked), ["/c/s/x", "/c/s/y"]);
        asked.borrow_mut().clear();
        assert_eq!(under(&mut looked, (14, 5), &asked), [""; 0]);
        assert_eq!(*asked.borrow(), ["/c/s"], "the slice alone");
    }

    #[test]
    fn one_under_a_cgroup_that_ran_is_asked_and_has_run_only_if_it_did() {
        let (mut looked, asked) = (Ran::default(), RefCell::new(Vec::new()));
        under(&mut looked, (14, 5), &asked);
        under(&mut looked, (14, 5), &asked);
        assert_eq!(
            under(&mut looked, (15, 6), &asked),
            ["/c/s/x"],
            "what each had used is kept through a look that asked neither"
        );
    }

    #[test]
    fn one_first_listed_under_a_cgroup_that_has_not_run_is_looked_in() {
        let mut looked = Ran::default();
        let used = |_: &Path| Some(5);
        let (slice, x, y) = (Path::new("/c/s"), Path::new("/c/s/x"), Path::new("/c/s/y"));
        looked.since([(slice, vec![x])], used);
        assert_eq!(
            looked.since([(slice, vec![x, y])], used),
            HashSet::from([y]),
            "one moved in as it slept"
        );
    }

    #[test]
    fn a_cgroup_is_looked_in_at_first_and_again_only_once_it_has_run() {
        let mut looked = Ran::default();
        assert_eq!(ran(&mut looked, Some(5), Some(9)), ["/c/a", "/c/b"]);
        assert_eq!(ran(&mut looked, Some(5), Some(9)), [""; 0]);
        assert_eq!(ran(&mut looked, Some(6), Some(9)), ["/c/a"]);
        assert_eq!(ran(&mut looked, Some(6), Some(9)), [""; 0]);
    }

    #[test]
    fn a_cgroup_whose_use_cannot_be_read_is_looked_in_every_time() {
        let mut looked = Ran::default();
        ran(&mut looked, None, Some(9));
        assert_eq!(ran(&mut looked, None, Some(9)), ["/c/a"]);
        assert_eq!(ran(&mut looked, Some(5), Some(9)), ["/c/a"], "read at last");
        assert_eq!(ran(&mut looked, None, Some(9)), ["/c/a"]);
    }

    #[test]
    fn a_cgroup_that_went_and_came_again_is_looked_in_anew() {
        let mut looked = Ran::default();
        let used = |_: &Path| Some(5);
        let (a, b) = (Path::new("/c/a"), Path::new("/c/b"));
        looked.since([(a, vec![a])], used);
        looked.since([(b, vec![b])], used);
        assert_eq!(
            looked.since([(a, vec![a])], used),
            HashSet::from([a]),
            "one of its name that had used as much"
        );
    }

    #[test]
    fn every_cgroup_is_looked_in_again_within_a_minute_of_looks() {
        let mut looked = Ran::default();
        let whole: Vec<u32> = (1..=2 * WHOLE)
            .filter(|_| !ran(&mut looked, Some(5), Some(9)).is_empty())
            .collect();
        assert_eq!(whole, [1, WHOLE, 2 * WHOLE]);
    }

    #[test]
    fn a_cgroups_use_is_the_first_its_cpu_stat_says() {
        let stat = "usage_usec 7018853916\nuser_usec 60563\nsystem_usec 3\n";
        assert_eq!(usage(stat), Some(7_018_853_916));
        assert_eq!(usage("user_usec 60563\n"), None, "none said");
        assert_eq!(usage("usage_usec many\n"), None, "no number");
    }

    #[test]
    fn an_answer_that_is_a_failure_holds_no_policy() {
        assert_eq!(plain(-1), None);
    }

    #[test]
    fn fifo_and_round_robin_are_real_time_and_nothing_else_is() {
        let real: Vec<u64> = (0..8).filter(|policy| is_real_time(*policy)).collect();
        assert_eq!(real, [1, 2]);
    }

    #[test]
    fn its_own_policy_reads_back_from_the_kernel() {
        // SAFETY: gettid takes nothing and can't fail.
        let tid = unsafe { gettid() };
        assert_eq!(policy_of(tid).map(is_real_time), Some(false));
    }

    #[test]
    fn a_thread_that_has_gone_has_no_policy() {
        // No thread holds the highest id the kernel can give.
        assert_eq!(policy_of(c_int::MAX), None);
    }

    #[test]
    fn none_of_its_own_threads_runs_in_real_time() {
        assert_eq!(real_time_threads(std::process::id()), Vec::<u32>::new());
    }
}
