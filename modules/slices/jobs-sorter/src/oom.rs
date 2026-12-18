//! Puts work first in line when memory runs out. The kernel's OOM killer
//! ends the process with the highest score, its size plus its
//! `oom_score_adj`, and a process inherits the adjustment its parent had,
//! not its cgroup's. Everything in the account starts at 200, and a
//! Chromium app sets its own processes to 300, so the kernel ended Slack
//! rather than the git that ran memory out on 30 October. Each process
//! under a `--no-real-time` cgroup, an agent's work, is raised to 1000, the
//! most there is, so among work alike the largest goes.
//!
//! Work that only waits on work done elsewhere says so in its environment
//! and goes just after the rest, at 900. The killer counts what a process
//! has in swap as well as in memory, so on 30 October it ended a client of
//! a build 25 minutes into its compile on a lent machine: 18 MB resident,
//! 2 GB of its finished evaluation in swap, and killing it freed no memory
//! at all. The 100 between them weighs a tenth of memory and swap together,
//! about 19 GB here, so any other work goes first. A process may lower its
//! own adjustment as far as the one its account was started with, so
//! neither needs privilege, and a marked process that inherited 1000 from
//! the shell that started it is lowered.
//!
//! With tiers (src/tiers.rs), work goes [`STEP`] lower for each tier its
//! own sits above the unranked one, so the kernel ends the lowest tier's
//! work first among work alike: with five, walgit's at 950 and
//! unranked's at 1000. Even the first tier's work waiting elsewhere, 850
//! with five, stays above every agent's session (`src/keep.rs`), so work
//! always goes before a pi, as P9R1KI set on 12 November.
//!
//! A process is read when a look first finds it, or finds it in another
//! cgroup, and is then left where it was put. Read at every look, three
//! files of each process took a tenth of the sorter's time on 18 December,
//! over 1,068 processes that had all been put where they go long before.
//! What a process starts inherits its adjustment, which is the work's
//! already, and its environment is what it was started with, so neither
//! moves once read. One that lowers its own adjustment afterwards, or was
//! read in the moment between its fork and the program it then runs, is
//! put right when every process is read anew, each [`ANEW`] looks.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use crate::tiers::{self, Order};

/// The adjustment work is given.
pub const FIRST: i32 = 1000;
/// The adjustment work waiting on work elsewhere is given.
pub const AFTER: i32 = 900;
/// How much lower work goes for each tier it sits above the unranked one:
/// a hundredth of memory and swap together, about 1.9 GB here, so a much
/// larger process in a higher tier still goes first.
pub const STEP: i32 = 10;
/// The variable, with its value, that marks work waiting on work elsewhere.
pub const ELSEWHERE: &[u8] = b"WORK_RUNS_ELSEWHERE=1";
/// How many looks go by before every process is read anew: a minute of
/// them, at one every fifth pass.
pub const ANEW: u32 = 12;

/// The adjustment work wants, `above_last` tiers above the unranked one,
/// and `marked` as waiting on work elsewhere.
pub fn wanted(marked: bool, above_last: usize) -> i32 {
    let tier = STEP * i32::try_from(above_last).unwrap_or(i32::MAX / STEP);
    let most = if marked { AFTER } else { FIRST };
    most.saturating_sub(tier)
}

/// The work put where it goes for the OOM killer, so a look reads only
/// what is new or has moved.
#[derive(Default)]
pub struct Raised {
    /// Each process left where it goes, with the cgroup that listed it
    /// then.
    left: HashMap<u32, Rc<Path>>,
    /// How many looks there have been since every process was read.
    looks: u32,
}

impl Raised {
    /// Puts each process of `work`, with the cgroup that lists it, at
    /// [`FIRST`] in `proc`, the kernel's process files, or at [`AFTER`]
    /// when its environment carries [`ELSEWHERE`], each lower by its tier
    /// as `order` ranks the one its cgroup sits in under `bases`, leaving
    /// any already where it goes. One left where it goes at an earlier
    /// look, in the cgroup that lists it still, isn't read, until every
    /// process is, each [`ANEW`] looks. A process that left meanwhile is
    /// no loss; anything else is said once, and tried again at the next
    /// look.
    pub fn raise(
        &mut self,
        proc: &Path,
        work: &[(u32, Rc<Path>)],
        order: &Order,
        bases: &[String],
        warned: &mut bool,
    ) {
        self.looks += 1;
        if self.looks >= ANEW {
            self.looks = 0;
            self.left.clear();
        }
        let mut left = HashMap::with_capacity(work.len());
        for (pid, cgroup) in work {
            // A cgroup a walk still lists is the path it shared before,
            // which saves matching its letters for each process in it.
            let stays = self
                .left
                .get(pid)
                .is_some_and(|left| Rc::ptr_eq(left, cgroup) || left == cgroup);
            if stays || put(proc, *pid, cgroup, order, bases, warned) {
                left.insert(*pid, Rc::clone(cgroup));
            }
        }
        self.left = left;
    }
}

/// Puts one process where it goes, as [`Raised::raise`] says, and says
/// whether it is there now.
fn put(
    proc: &Path,
    pid: u32,
    cgroup: &Path,
    order: &Order,
    bases: &[String],
    warned: &mut bool,
) -> bool {
    let dir = proc.join(pid.to_string());
    let file = dir.join("oom_score_adj");
    let Some(now) = fs::read_to_string(&file)
        .ok()
        .and_then(|text| text.trim().parse::<i32>().ok())
    else {
        return false;
    };
    let marked = fs::read(dir.join("environ")).is_ok_and(|environ| {
        environ
            .split(|&byte| byte == 0)
            .any(|pair| pair == ELSEWHERE)
    });
    // The cgroup that lists it is where it is, which saves reading its own
    // word for that.
    let listed = cgroup.to_string_lossy();
    let above_last = bases
        .iter()
        .find_map(|base| tiers::tier_in(&listed, base))
        .map_or(0, |tier| order.above_last(tier));
    let wanted = wanted(marked, above_last);
    if now == wanted {
        return true;
    }
    match fs::write(&file, format!("{wanted}\n")) {
        Ok(()) => true,
        Err(error) => {
            if error.raw_os_error() != Some(3) && !*warned {
                eprintln!("Couldn't put {pid} first for the OOM killer: {error}");
                *warned = true;
            }
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    /// A stand-in for the kernel's process files, named for the case, with
    /// each of `pids` at the account's adjustment and nothing marked.
    fn processes(name: &str, pids: &[u32]) -> PathBuf {
        let proc = std::env::temp_dir().join(format!("oom-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&proc);
        for pid in pids {
            let dir = proc.join(pid.to_string());
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("oom_score_adj"), "200\n").unwrap();
            fs::write(dir.join("environ"), "PATH=/bin\0").unwrap();
        }
        proc
    }

    /// Each of `pids` as a walk lists it, in the one cgroup `scope`.
    fn listed(pids: &[u32], scope: &str) -> Vec<(u32, Rc<Path>)> {
        pids.iter()
            .map(|pid| (*pid, Rc::from(Path::new("/c/jobs.slice").join(scope))))
            .collect()
    }

    fn adj(proc: &Path, pid: u32) -> String {
        fs::read_to_string(proc.join(pid.to_string()).join("oom_score_adj")).unwrap()
    }

    fn lower(proc: &Path, pid: u32) {
        fs::write(proc.join(pid.to_string()).join("oom_score_adj"), "200\n").unwrap();
    }

    /// One look over `work` with no tiers.
    fn look(raised: &mut Raised, proc: &Path, work: &[(u32, Rc<Path>)]) -> bool {
        let mut warned = false;
        raised.raise(proc, work, &Order::default(), &[], &mut warned);
        warned
    }

    #[test]
    fn work_waiting_on_work_elsewhere_goes_just_after_the_rest() {
        let proc = processes("elsewhere", &[]);
        for (pid, adj, environ) in [
            (20, "1000", "PATH=/bin\0WORK_RUNS_ELSEWHERE=1\0"),
            (21, "200", "WORK_RUNS_ELSEWHERE=1\0"),
            (22, "900", "PATH=/bin\0"),
            (23, "200", "WORK_RUNS_ELSEWHERE=10\0"),
        ] {
            let dir = proc.join(pid.to_string());
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("oom_score_adj"), format!("{adj}\n")).unwrap();
            fs::write(dir.join("environ"), environ).unwrap();
        }
        let work = listed(&[20, 21, 22, 23], "work-1.scope");
        let warned = look(&mut Raised::default(), &proc, &work);
        assert_eq!(
            adj(&proc, 20),
            "900\n",
            "a marked process inherits 1000 and is lowered"
        );
        assert_eq!(adj(&proc, 21), "900\n");
        assert_eq!(
            adj(&proc, 22),
            "1000\n",
            "only the mark keeps a process off the most"
        );
        assert_eq!(adj(&proc, 23), "1000\n", "the mark is the whole variable");
        assert!(!warned, "every score should have been written");
        fs::remove_dir_all(&proc).unwrap();
    }

    #[test]
    fn work_below_the_most_is_raised_to_it_and_the_rest_is_left() {
        let proc = processes("most", &[10, 11, 12]);
        fs::write(proc.join("11").join("oom_score_adj"), "1000\n").unwrap();
        fs::write(proc.join("12").join("oom_score_adj"), "-100\n").unwrap();
        let work = listed(&[10, 11, 12, 13], "work-1.scope");
        let warned = look(&mut Raised::default(), &proc, &work);
        assert_eq!(adj(&proc, 10), "1000\n");
        assert_eq!(adj(&proc, 11), "1000\n");
        assert_eq!(adj(&proc, 12), "1000\n");
        assert!(!warned, "a process that left is no loss");
        fs::remove_dir_all(&proc).unwrap();
    }

    #[test]
    fn work_in_a_higher_tier_goes_after_a_lower_tiers() {
        let proc = processes("tiers", &[40, 41, 42, 43]);
        fs::write(proc.join("43").join("environ"), "WORK_RUNS_ELSEWHERE=1\0").unwrap();
        let work = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/jobs.slice/jobs-work.slice";
        let listed: Vec<(u32, Rc<Path>)> = [
            (40, "builds"),
            (41, "fleet"),
            (42, "unranked"),
            (43, "builds"),
        ]
        .into_iter()
        .map(|(pid, tier)| {
            let scope = format!("{work}/jobs-work-{tier}.slice/work-{pid}-1.scope");
            (pid, Rc::from(PathBuf::from(scope)))
        })
        .collect();
        let order = Order::new("builds,reviews,fleet").unwrap();
        let bases = ["jobs-work.slice".to_owned()];
        let mut warned = false;
        Raised::default().raise(&proc, &listed, &order, &bases, &mut warned);
        assert_eq!(
            adj(&proc, 40),
            "970\n",
            "the first of three tiers is three steps down"
        );
        assert_eq!(adj(&proc, 41), "990\n");
        assert_eq!(adj(&proc, 42), "1000\n", "unranked work goes first");
        assert_eq!(
            adj(&proc, 43),
            "870\n",
            "waiting elsewhere still goes after"
        );
        assert!(!warned, "every score should have been written");
        fs::remove_dir_all(&proc).unwrap();
    }

    #[test]
    fn one_left_where_it_goes_is_not_read_again_while_its_cgroup_lists_it() {
        let proc = processes("left", &[50]);
        let work = listed(&[50], "work-1.scope");
        let mut raised = Raised::default();
        look(&mut raised, &proc, &work);
        // Read again, it would be raised again.
        lower(&proc, 50);
        look(&mut raised, &proc, &work);
        assert_eq!(adj(&proc, 50), "200\n");
        fs::remove_dir_all(&proc).unwrap();
    }

    #[test]
    fn one_found_in_another_cgroup_is_read_and_put_where_it_goes_there() {
        let proc = processes("moved", &[60]);
        let order = Order::new("builds,fleet").unwrap();
        let bases = ["jobs-work.slice".to_owned()];
        let at = |tier: &str| {
            let scope =
                format!("/c/jobs.slice/jobs-work.slice/jobs-work-{tier}.slice/work-60-1.scope");
            vec![(60, Rc::from(PathBuf::from(scope)))]
        };
        let mut raised = Raised::default();
        let mut warned = false;
        raised.raise(&proc, &at("fleet"), &order, &bases, &mut warned);
        assert_eq!(adj(&proc, 60), "990\n");
        raised.raise(&proc, &at("builds"), &order, &bases, &mut warned);
        assert_eq!(adj(&proc, 60), "980\n", "its quest moved a tier up");
        fs::remove_dir_all(&proc).unwrap();
    }

    #[test]
    fn one_no_look_lists_is_forgotten_so_its_pid_is_read_when_it_comes_again() {
        let proc = processes("forgotten", &[70]);
        let work = listed(&[70], "work-1.scope");
        let mut raised = Raised::default();
        look(&mut raised, &proc, &work);
        look(&mut raised, &proc, &[]);
        lower(&proc, 70);
        look(&mut raised, &proc, &work);
        assert_eq!(adj(&proc, 70), "1000\n");
        fs::remove_dir_all(&proc).unwrap();
    }

    #[test]
    fn every_process_is_read_anew_within_a_minute_of_looks() {
        let proc = processes("anew", &[80]);
        let work = listed(&[80], "work-1.scope");
        let mut raised = Raised::default();
        look(&mut raised, &proc, &work);
        // It lowers itself after it was put where it goes.
        lower(&proc, 80);
        let mut looks = 1;
        while adj(&proc, 80) == "200\n" && looks <= ANEW {
            look(&mut raised, &proc, &work);
            looks += 1;
        }
        assert_eq!(adj(&proc, 80), "1000\n");
        assert_eq!(looks, ANEW, "only the look that reads all finds it");
        fs::remove_dir_all(&proc).unwrap();
    }

    #[test]
    fn one_that_could_not_be_put_where_it_goes_is_said_once_and_tried_at_the_next_look() {
        let proc = processes("refused", &[90]);
        let file = proc.join("90").join("oom_score_adj");
        let work = listed(&[90], "work-1.scope");
        let allow = |mode: u32| fs::set_permissions(&file, fs::Permissions::from_mode(mode));
        allow(0o444).unwrap();
        // An account that may write any file, as root may, can't be refused.
        if fs::OpenOptions::new().write(true).open(&file).is_ok() {
            fs::remove_dir_all(&proc).unwrap();
            return;
        }
        let mut raised = Raised::default();
        assert!(look(&mut raised, &proc, &work), "the refusal is said");
        assert_eq!(adj(&proc, 90), "200\n");
        allow(0o644).unwrap();
        look(&mut raised, &proc, &work);
        assert_eq!(adj(&proc, 90), "1000\n");
        fs::remove_dir_all(&proc).unwrap();
    }

    #[test]
    fn the_first_of_eight_tiers_waiting_elsewhere_stays_above_every_pi() {
        let lowest = wanted(true, crate::tiers::MOST);
        let highest_pi = crate::keep::adjustment(false, crate::tiers::MOST);
        assert!(
            lowest > highest_pi,
            "work at {lowest} under a pi at {highest_pi}"
        );
    }
}
