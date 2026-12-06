//! A comparison's base got beside its tree's other checks, on a builder
//! made for the run.
//!
//! A comparison got its base whole before its tree's evaluation began. On
//! 6 December the merge train's run at 20:21 waited 417.2 s for a base a
//! keep was evaluating and then evaluated its tree for 693.7 s, 1111.6 s
//! in all; the run after it evaluated its base for 135.5 s first, and
//! four before them waited 464.7, 532.6, 489.9 and 178.8 s so. Each
//! followed a merge made beside the run before, which gave main a tree no
//! run had evaluated, so nothing was kept for the base. The tree's other
//! checks ask nothing of the base: only the build they begin and the VM
//! tests are judged against it. So on a builder made for the run the base
//! is got on a thread of its own while they evaluate, each side with half
//! the builder's room (`checks::at_once_each_of_two_here`), as a keep's two
//! halves go, and what the base took is the lesser of the two no longer
//! waited for.
//!
//! A base goes first, as before, on a person's own machine, whose cores
//! are shared with their work however much memory is free; where the base
//! is kept already, since getting it evaluates nothing and the tree then
//! keeps the whole room; and where less memory is available than
//! `checks::ROOM_FOR_TWO`, which the run says. What the two sides'
//! evaluations held together at their most is read while they go and
//! kept in the run's line, since two at once had only been reckoned, from
//! what one chunk holds, and never read.

use std::cell::{OnceCell, RefCell};
use std::fs;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{Scope, ScopedJoinHandle};
use std::time::{Duration, Instant};

use crate::checks::{self, Derivations};
use crate::evaluating;
use crate::runs::Run;

/// A base's derivations, or why they weren't had.
type Got = Result<Derivations, String>;

/// What the thread that got a base beside its tree gives: the base, what
/// it noted of its evaluations, and how long it took.
type Aside = (Got, Run, Duration);

/// A comparison's base: had already, or being got beside the tree.
pub struct Base<'scope> {
    /// The base's derivations, once they're had.
    had: OnceCell<Got>,
    /// The threads at work while the base is got beside the tree.
    going: RefCell<Option<Going<'scope>>>,
    /// What getting it beside the tree noted, took and held, once it ended.
    noted: RefCell<Option<(Run, Duration, u64)>>,
}

/// The two threads of a base got beside its tree.
struct Going<'scope> {
    /// The one getting the base.
    base: ScopedJoinHandle<'scope, Aside>,
    /// The one reading what the evaluations hold, until `stop` is sent to
    /// or dropped.
    held: ScopedJoinHandle<'scope, u64>,
    stop: Sender<()>,
}

/// Whether a base not `kept` yet is got beside its tree here: on a builder
/// made for the run with room for two evaluations. A builder short of that
/// room says why its base goes first.
fn side_by_side(kept: bool) -> bool {
    if kept || std::env::var_os(crate::HERE).is_none() {
        return false;
    }
    let (_, available) = checks::room_here();
    if available >= checks::ROOM_FOR_TWO {
        return true;
    }
    eprintln!(
        "changed-checks: evaluates the base before the tree, not beside it: {} GiB of memory \
         is available, under the {} GiB two evaluations side by side are given room for",
        checks::gib(available),
        checks::ROOM_FOR_TWO >> 30
    );
    false
}

/// Begin getting a comparison's base with `get`: on a thread of `scope`
/// where it goes beside the tree, noting what it evaluates in a run aside,
/// and else here and now, noting it in `noted` as it always was. `kept`
/// says the base's derivations are kept already.
pub fn begun<'scope>(
    scope: &'scope Scope<'scope, '_>,
    kept: bool,
    get: impl FnOnce(&mut Run) -> Got + Send + 'scope,
    noted: &mut Run,
) -> Base<'scope> {
    if !side_by_side(kept) {
        let began = Instant::now();
        let had = get(noted);
        if had.is_ok() {
            noted.phase("base", began.elapsed());
        }
        return Base {
            had: OnceCell::from(had),
            going: RefCell::new(None),
            noted: RefCell::new(None),
        };
    }
    eprintln!(
        "changed-checks: evaluates the base beside the tree's other checks, each with half \
         this builder's room"
    );
    let mut aside = noted.aside();
    let (stop, stopped) = mpsc::channel();
    let going = Going {
        held: scope.spawn(move || most_held(Path::new("/proc"), &stopped)),
        base: scope.spawn(move || {
            let began = Instant::now();
            let had = evaluating::with_half(|| get(&mut aside));
            (had, aside, began.elapsed())
        }),
        stop,
    };
    Base {
        had: OnceCell::new(),
        going: RefCell::new(Some(going)),
        noted: RefCell::new(None),
    }
}

impl Base<'_> {
    /// What `work` gives of the tree's other checks: evaluated with half
    /// the builder's room while the base is got beside them, and not at
    /// all once the base is known not to have been had, when the run has
    /// nothing to compare them with.
    pub fn beside<T>(&self, work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        if let Some(Err(why)) = self.had.get() {
            return Err(why.clone());
        }
        if self.going.borrow().is_some() {
            evaluating::with_half(work)
        } else {
            work()
        }
    }

    /// The base's derivations, waited for where they're still being got.
    pub fn had(&self) -> Result<&Derivations, String> {
        self.had
            .get_or_init(|| self.joined())
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Wait for the base got beside the tree, and stop reading what the
    /// evaluations hold: what it gave, the rest kept for `ended`.
    fn joined(&self) -> Got {
        let Some(going) = self.going.take() else {
            return Err("the base was neither had nor being got".to_owned());
        };
        let base = going.base.join();
        drop(going.stop);
        let held = going.held.join().unwrap_or(0);
        let Ok((had, aside, took)) = base else {
            return Err("the base's evaluation beside the tree panicked".to_owned());
        };
        self.noted.replace(Some((aside, took, held)));
        had
    }

    /// The base's derivations, once the tree is done with them. A base
    /// got beside the tree is noted in `noted` here: what its side
    /// evaluated, how long it took and what the two held at their most.
    pub fn ended(self, noted: &mut Run) -> Got {
        let had = self.had().cloned();
        if let Some((aside, took, held)) = self.noted.take() {
            if had.is_ok() {
                noted.phase("base", took);
            }
            noted.beside(aside, held);
        }
        had
    }
}

/// How often what the evaluations hold is read: often enough to meet a
/// chunk at its most, which it holds for most of its minutes, and seldom
/// enough to cost nothing beside it.
const READ_EVERY: Duration = Duration::from_secs(1);

/// The most this process's children held at once, as `proc` says, read
/// every `READ_EVERY` until `stopped` is sent to or its sender is gone.
fn most_held(proc: &Path, stopped: &Receiver<()>) -> u64 {
    let mut most = 0;
    loop {
        most = most.max(held(proc));
        // The wait is the reading's own pace, and ends at once when the
        // base is had, so it holds nothing back.
        if !matches!(
            stopped.recv_timeout(READ_EVERY),
            Err(RecvTimeoutError::Timeout)
        ) {
            return most;
        }
    }
}

/// The bytes this process's children hold now: the resident set of each
/// child of each of its threads, as `proc` lists them, which are the nix
/// evaluations under way. A kernel that lists no children reads as none,
/// and a child that ended since it was listed holds nothing.
fn held(proc: &Path) -> u64 {
    // No listing is a kernel that names no tasks here: nothing is read.
    let Ok(tasks) = fs::read_dir(proc.join("self/task")) else {
        return 0;
    };
    tasks
        .flatten()
        // A task with no list of children has none to read.
        .filter_map(|task| fs::read_to_string(task.path().join("children")).ok())
        .flat_map(|children| {
            children
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        // A child that ended since it was listed holds nothing.
        .filter_map(|child| fs::read_to_string(proc.join(child).join("status")).ok())
        .filter_map(|status| checks::kib(&status, "VmRSS:"))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    /// A `/proc` whose process has two threads: one with the children 101,
    /// which holds 2048 kB, and 102, which ended, the other with 103,
    /// which holds 1024 kB, beside 104, a process that is no child of it.
    fn proc_of(test: &str) -> Scratch {
        let proc = Scratch::new(test);
        for (task, children) in [("11", "101 102 "), ("12", "103")] {
            let task = proc.join("self/task").join(task);
            fs::create_dir_all(&task).expect("a task");
            fs::write(task.join("children"), children).expect("its children");
        }
        fs::create_dir_all(proc.join("self/task/13")).expect("a task that lists none");
        for (child, kib) in [("101", 2048), ("103", 1024), ("104", 4096)] {
            fs::create_dir_all(proc.join(child)).expect("a process");
            let status = format!("Name:\tnix\nVmHWM:\t    9999 kB\nVmRSS:\t    {kib} kB\n");
            fs::write(proc.join(child).join("status"), status).expect("its status");
        }
        proc
    }

    #[test]
    fn what_the_children_of_every_thread_hold_is_summed() {
        let proc = proc_of("beside-held");

        assert_eq!(
            held(&proc),
            (2048 + 1024) * 1024,
            "the children's resident sets weren't summed, a child that ended or a process \
             that is no child counted, or one thread's children were missed"
        );
        assert_eq!(
            held(&proc.join("nowhere")),
            0,
            "a /proc that lists no tasks held something"
        );
    }

    #[test]
    fn the_most_held_is_read_once_though_stopped_at_once() {
        let proc = proc_of("beside-most");
        let (stop, stopped) = mpsc::channel::<()>();
        drop(stop);

        assert_eq!(
            most_held(&proc, &stopped),
            (2048 + 1024) * 1024,
            "a reading stopped as it began read nothing, so a base had at once would log \
             no memory held"
        );
    }
}
