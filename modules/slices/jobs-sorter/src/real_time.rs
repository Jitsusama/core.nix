//! Takes real time from work. A thread on `SCHED_FIFO` or `SCHED_RR` runs
//! ahead of every ordinary thread whatever its cgroup's weight, since the
//! kernel has no real-time group scheduling. The account may take real
//! time, for call audio, and so may what an agent starts: a headless
//! compositor asks for it as it starts. So each real-time thread under a
//! `--no-real-time` cgroup goes back to the ordinary policy, and its
//! process's real-time limit drops to none, hard limit too, so neither it
//! nor anything it starts afterwards can take real time again.

use std::ffi::{c_int, c_ulong};
use std::fs;
use std::io;
use std::path::Path;

/// Looked for on every fifth pass. Reading each thread's policy took 7 ms
/// of CPU for 523 threads, 0.7% of a core at a pass a second; a fifth of
/// that leaves a thread real time for at most five passes, and its own
/// limit stops it running more than 200 ms at a time meanwhile. Each
/// policy was then read from the thread's stat, a file the kernel writes
/// 52 fields of, and on 18 December that was most of a tenth of the
/// sorter's time over 1,068 processes; the kernel is asked for the policy
/// alone instead, one call a thread.
pub const EVERY: u32 = 5;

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

    #[test]
    fn a_policy_is_read_apart_from_the_reset_on_fork_beside_it() {
        assert_eq!(plain(2), Some(SCHED_RR));
        assert_eq!(plain(1 | SCHED_RESET_ON_FORK), Some(SCHED_FIFO));
        assert_eq!(plain(SCHED_OTHER | SCHED_RESET_ON_FORK), Some(0));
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
