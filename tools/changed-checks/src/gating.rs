//! Whether a gate runs on this builder, and how a keep gives way to one.
//! A gate holds a lock, shared, for as long as it runs. A keep beside it
//! begins no further evaluation of the base's checks, so each kind goes
//! one chunk at a time until the gates are through (`may_evaluate`): on
//! 7 December a keep that evaluated as a gate does, beside two gates
//! that each evaluated a base no keep held, made three trees at once,
//! and the room sat at its memory limit for twenty minutes while each
//! gate's evaluation took half an hour. It gives way to no run that
//! waits for the very record it evaluates, which says so beside the
//! record (`awaits`): such a gate holds the lock while it waits, and a
//! keep slowed for it would keep it waiting several times longer. The
//! ordinary checks a keep traces alone afterwards are left to memory's
//! pace, each far lighter than a chunk (`alone.rs`). The VM tests it
//! traces alone after that have a pace of their own:
//! a keep beside it traces its VM tests `AT_ONCE_BESIDE_A_GATE` at a time,
//! as memory allows, and begins none after `BESIDE_A_GATE` but the first,
//! so the next head's record isn't held back. On 13 November keeps that
//! traced none beside a gate recorded no VM test all evening, and gates
//! judged from records 50 to 160 files behind main and evaluated 400 to 650
//! checks.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long a keep beside a gate goes on beginning VM tests' traces, one
/// at a time, unless `CHANGED_CHECKS_BESIDE_A_GATE` gives it in seconds.
const BESIDE_A_GATE: Duration = Duration::from_mins(5);

/// How long a keep beside a gate goes on beginning VM tests' traces.
fn beside_a_gate() -> Duration {
    std::env::var("CHANGED_CHECKS_BESIDE_A_GATE")
        .ok()
        .and_then(|seconds| seconds.parse().ok())
        .map_or(BESIDE_A_GATE, Duration::from_secs)
}

/// How many VM tests a keep beside a gate traces at once, unless
/// `CHANGED_CHECKS_AT_ONCE_BESIDE_A_GATE` gives it. One at a time, keeps
/// beside gates on 14 November traced 6 to 25 of the 80 to 101 they had to
/// in their 5 minutes, and left 66 to 90 for a later keep, which a gate
/// nearly always shared too. On a lent builder busy with other work, 8
/// chunks of 40 checks took a median 144 s beside 1 at once, 135 s beside
/// 2 and 147 s beside 4, which finished 19 or 20 traces a round to 1's 8.
const AT_ONCE_BESIDE_A_GATE: usize = 4;

/// How many VM tests a keep beside a gate traces at once.
fn at_once_beside_a_gate() -> usize {
    std::env::var("CHANGED_CHECKS_AT_ONCE_BESIDE_A_GATE")
        .ok()
        .and_then(|traces| traces.parse().ok())
        .unwrap_or(AT_ONCE_BESIDE_A_GATE)
}

/// Where a gate holds a lock, shared, for as long as it runs.
pub fn lock() -> PathBuf {
    crate::cache().join("changed-checks/gating.lock")
}

/// Say that a gate runs here until what this gives is dropped; nothing
/// when the lock can't be had, and the gate runs regardless.
pub fn held(lock: &Path) -> Option<fs::File> {
    fs::create_dir_all(lock.parent()?).ok()?;
    let held = fs::File::create(lock).ok()?;
    held.lock_shared().ok()?;
    Some(held)
}

/// Whether a gate runs here, as its lock says: a keep tries it whole and
/// gives it back at once, so a gate starting then waits only that long.
/// A lock tried whole holds against every other open of it, this
/// process's too, so a keep's threads ask one at a time: asking together,
/// each took another's try for a gate and the keep stopped. The try is let
/// go of before the file closes: a program another thread starts holds a
/// copy of the file until it runs, and the lock with it, which closing
/// leaves held and letting go frees.
fn a_gate_runs(lock: &Path) -> bool {
    static ASKING: Mutex<()> = Mutex::new(());
    let _alone = ASKING.lock().unwrap_or_else(PoisonError::into_inner);
    let Ok(tried) = fs::File::create(lock) else {
        return false;
    };
    match tried.try_lock() {
        Ok(()) => {
            let _ = tried.unlock();
            false
        }
        Err(fs::TryLockError::WouldBlock) => true,
        Err(fs::TryLockError::Error(_)) => false,
    }
}

/// Whether this run is a keep, which gives way to the gates here.
static KEEPING: AtomicBool = AtomicBool::new(false);

/// Say this run is a keep, from here on.
pub fn keeping() {
    KEEPING.store(true, Ordering::Relaxed);
}

/// Each record this run evaluates under its lock (`checks::kept`).
static EVALUATING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// A record this run evaluates, until this is dropped.
pub struct Evaluating(PathBuf);

/// Say this run evaluates the record at `path` until what this gives
/// is dropped, so a keep knows which records a run may wait on it for.
pub fn evaluating(path: &Path) -> Evaluating {
    let mut all = EVALUATING.lock().unwrap_or_else(PoisonError::into_inner);
    all.push(path.to_owned());
    Evaluating(path.to_owned())
}

impl Drop for Evaluating {
    fn drop(&mut self) {
        let mut all = EVALUATING.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = all.iter().position(|path| *path == self.0) {
            all.swap_remove(at);
        }
    }
}

/// The records this run evaluates now.
fn evaluated() -> Vec<PathBuf> {
    EVALUATING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Where a run says it waits for the record at `path`.
fn awaited_at(path: &Path) -> PathBuf {
    path.with_extension("awaited")
}

/// Say this run waits for the record at `path`, which another
/// evaluates, until what this gives is dropped; nothing when it can't
/// be said, and the run waits regardless.
pub fn awaits(path: &Path) -> Option<fs::File> {
    held(&awaited_at(path))
}

/// Whether a run waits for the record at `path`, seen as a gate is. A
/// record no run ever waited for has no file, and asking makes none.
pub fn is_awaited(path: &Path) -> bool {
    let said = awaited_at(path);
    said.exists() && a_gate_runs(&said)
}

/// Whether another run waits for a record this one evaluates.
pub fn awaited() -> bool {
    evaluated().iter().map(PathBuf::as_path).any(is_awaited)
}

/// Whether a run may begin a further evaluation beside the one it
/// always has under way: none while memory stalls, and a keep none
/// while a gate runs here, whose turn it would share. The keep goes on
/// one chunk at a time, a few gigabytes where eight held thirty, and
/// takes the rest up again once no gate holds the lock, or once a run
/// waits for what it evaluates: that run evaluates nothing of the
/// record's itself, so the keep does its work and slows no one.
pub fn may_evaluate() -> bool {
    may_evaluate_at(
        KEEPING.load(Ordering::Relaxed),
        &lock(),
        &awaited,
        crate::pressure::memory_stalled,
    )
}

/// As `may_evaluate`, of a run that is a keep where `keeping`, beside
/// the gates that hold `lock`, one of which waits for what it
/// evaluates where `awaited` says so, on a machine whose memory stalls
/// as `memory_stalled` says.
fn may_evaluate_at(
    keeping: bool,
    lock: &Path,
    awaited: &dyn Fn() -> bool,
    memory_stalled: fn() -> bool,
) -> bool {
    static SAID: AtomicBool = AtomicBool::new(false);
    if keeping && a_gate_runs(lock) && !awaited() {
        if !SAID.swap(true, Ordering::Relaxed) {
            eprintln!(
                "changed-checks: a gate runs here, so this keep evaluates one chunk at a \
                 time while one does and none waits for what it evaluates"
            );
        }
        return false;
    }
    !memory_stalled()
}

/// How a keep paces its VM tests' traces beside the gates on its builder:
/// `at_once` at a time while one runs, as memory allows, and, past `bound`,
/// none begun while one runs but the first.
pub struct Paced {
    lock: PathBuf,
    said: AtomicBool,
    began: Instant,
    bound: Duration,
    at_once: usize,
    one_went: AtomicBool,
    memory_stalled: fn() -> bool,
}

impl Paced {
    pub fn beside_gates() -> Self {
        Self::beside_gates_at(
            lock(),
            at_once_beside_a_gate(),
            crate::pressure::memory_stalled,
        )
    }

    fn beside_gates_at(lock: PathBuf, at_once: usize, memory_stalled: fn() -> bool) -> Self {
        Self {
            lock,
            said: AtomicBool::new(false),
            began: Instant::now(),
            bound: beside_a_gate(),
            at_once,
            one_went: AtomicBool::new(false),
            memory_stalled,
        }
    }

    /// Whether another trace may begin beside the first and the `asked`
    /// that `Asked` counts under way.
    pub fn may_begin(&self, asked: usize) -> bool {
        if a_gate_runs(&self.lock) {
            if !self.said.swap(true, Ordering::Relaxed) {
                eprintln!(
                    "changed-checks: a gate runs here, so this keep traces its VM tests alone \
                     {} at a time while it does",
                    self.at_once.max(1)
                );
            }
            if asked + 1 >= self.at_once {
                return false;
            }
        }
        !(self.memory_stalled)()
    }

    /// Whether to begin no more traces: the first always goes, so every
    /// keep beside a gate traces one.
    pub fn stops(&self) -> bool {
        self.one_went.swap(true, Ordering::Relaxed)
            && self.began.elapsed() >= self.bound
            && a_gate_runs(&self.lock)
    }
}

thread_local! {
    /// Whether this thread was let begin a trace it hasn't yet begun.
    static LET_BEGIN: Cell<bool> = const { Cell::new(false) };
}

/// The traces under way that were begun on asking, as every one but a
/// run's first is (`checks::each_at_once`), so a pace may count them. A yes
/// holds a place at once, so threads asking together can't all take the
/// same last one.
#[derive(Default)]
pub struct Asked {
    under_way: AtomicUsize,
    asking: Mutex<()>,
}

impl Asked {
    /// Whether this thread may begin another trace, as `may_begin` says
    /// given how many begun on asking are under way.
    pub fn ask(&self, may_begin: impl Fn(usize) -> bool) -> bool {
        let _alone = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        let yes = may_begin(self.under_way.load(Ordering::Relaxed));
        if yes && !LET_BEGIN.replace(true) {
            self.under_way.fetch_add(1, Ordering::Relaxed);
        }
        yes
    }

    /// Say this thread begins a trace, until what this gives is dropped.
    pub fn begun(&self) -> Begun<'_> {
        Begun {
            asked: self,
            on_asking: LET_BEGIN.replace(false),
        }
    }
}

/// A trace under way, counted while it was begun on asking.
pub struct Begun<'a> {
    asked: &'a Asked,
    on_asking: bool,
}

impl Drop for Begun<'_> {
    fn drop(&mut self) {
        if self.on_asking {
            self.asked.under_way.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::{Scratch, a_while, soon};

    #[test]
    fn a_gate_holding_its_lock_is_seen_running_until_every_gate_lets_go() {
        let scratch = Scratch::new("gating");
        let lock = scratch.join("changed-checks/gating.lock");
        assert!(!a_gate_runs(&lock), "no gate ran, yet one was seen");
        let gate = held(&lock).expect("the gate's lock");
        assert!(a_gate_runs(&lock), "a gate ran unseen");
        let other = held(&lock).expect("a second gate shares it");
        drop(gate);
        assert!(a_gate_runs(&lock), "the second gate ran unseen");
        drop(other);
        // A program another test starts meanwhile holds a copy of the lock's
        // file until it runs, and with it the lock, so it's let go once that
        // copy is: seen held just after both let go here (13 November).
        let let_go = soon(|| !a_gate_runs(&lock));
        assert!(let_go, "a gate was seen a while after both let go");
    }

    #[test]
    fn beside_a_gate_a_keep_begins_no_further_evaluation() {
        // On 7 December a keep of main's head went beside two gates
        // that each evaluated a base no keep held: three trees at
        // once, eight evaluations a tree, took the room to its memory
        // limit, and each gate's evaluation took half an hour.
        let scratch = Scratch::new("gating-keep");
        let lock = scratch.join("changed-checks/gating.lock");
        let calm: fn() -> bool = || false;
        let stalled: fn() -> bool = || true;
        let unawaited = || false;
        fs::create_dir_all(lock.parent().expect("its folder")).expect("made");
        assert_eq!(
            (
                may_evaluate_at(true, &lock, &unawaited, calm),
                may_evaluate_at(true, &lock, &unawaited, stalled),
            ),
            (true, false),
            "with no gate here, a keep began no further evaluation, or began one while \
             memory stalled"
        );
        let gate = held(&lock).expect("the gate's lock");
        assert_eq!(
            (
                may_evaluate_at(true, &lock, &unawaited, calm),
                may_evaluate_at(false, &lock, &unawaited, calm),
                may_evaluate_at(false, &lock, &unawaited, stalled),
            ),
            (false, true, false),
            "beside a gate a keep began a further evaluation, a gate began none, or one \
             began while memory stalled"
        );
        // A gate cut from the head a keep evaluates waits for it, and
        // holds the gates' lock while it does: a keep slowed for it
        // would keep it waiting several times longer.
        assert_eq!(
            (
                may_evaluate_at(true, &lock, &|| true, calm),
                may_evaluate_at(true, &lock, &|| true, stalled),
            ),
            (true, false),
            "a keep gave way to a gate that waits for what it evaluates, or began a \
             further evaluation for it while memory stalled"
        );
        drop(gate);
        // A program another test starts meanwhile holds a copy of the
        // lock's file until it runs, and the lock with it, so the gate
        // is seen gone once that copy is.
        let again = soon(|| may_evaluate_at(true, &lock, &unawaited, calm));
        assert!(
            again,
            "a keep took nothing up a while after the gate let go"
        );
    }

    #[test]
    fn a_run_that_waits_for_a_record_is_seen_by_the_run_that_evaluates_it() {
        let scratch = Scratch::new("gating-awaited");
        let (ours, theirs) = (
            scratch.join("changed-checks/ours-x86_64-linux.json"),
            scratch.join("changed-checks/theirs-x86_64-linux.json"),
        );
        fs::create_dir_all(scratch.join("changed-checks")).expect("made");
        let begun = evaluating(&ours);
        assert!(
            evaluated().contains(&ours),
            "a record this run evaluates wasn't among those it may be waited on for"
        );
        drop(begun);
        assert!(
            !evaluated().contains(&ours),
            "a record this run is done evaluating was still among those it evaluates"
        );
        assert!(
            !is_awaited(&theirs) && !awaited_at(&theirs).exists(),
            "a record no run waits for was seen awaited, or asking left a file"
        );
        let waits = awaits(&theirs).expect("said");
        assert!(is_awaited(&theirs), "a run waited for a record unseen");
        drop(waits);
        // A program another test starts meanwhile holds a copy of the
        // file until it runs, and the lock with it, so it's let go once
        // that copy is.
        let let_go = soon(|| !is_awaited(&theirs));
        assert!(
            let_go,
            "a record was seen awaited a while after its run let go"
        );
    }

    #[test]
    fn beside_a_gate_a_keep_traces_four_at_once_and_never_five() {
        let scratch = Scratch::new("gating-four");
        let lock = scratch.join("changed-checks/gating.lock");
        let _gate = held(&lock).expect("the gate's lock");
        let paced = Paced::beside_gates_at(lock, 4, || false);
        let asked = Asked::default();
        let (under_way, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let refused = AtomicBool::new(false);
        let items: Vec<usize> = (0..8).collect();
        // Read once, so the traces together wait a while at most.
        let (began, limit) = (Instant::now(), a_while());
        crate::checks::each_at_once(
            &items,
            16,
            || {
                let four = under_way.load(Ordering::Relaxed) >= 4;
                let may = asked.ask(|asked| paced.may_begin(asked));
                if four && !may {
                    refused.store(true, Ordering::Relaxed);
                }
                may
            },
            |_| {
                let _begun = asked.begun();
                let now = under_way.fetch_add(1, Ordering::Relaxed) + 1;
                most.fetch_max(now, Ordering::Relaxed);
                // Each stays under way until a trace that asked while
                // four were was refused, so one let begin beside four
                // is counted: a worker refused asks again a second on.
                // Four that left as soon as four were seen left a fifth
                // nanoseconds to be counted in. More than four seen is
                // the case failed already, and waits for nothing.
                while !refused.load(Ordering::Relaxed)
                    && most.load(Ordering::Relaxed) <= 4
                    && began.elapsed() < limit
                {
                    std::thread::sleep(Duration::from_millis(5));
                }
                under_way.fetch_sub(1, Ordering::Relaxed);
                Ok::<_, ()>(())
            },
        )
        .expect("traced");
        assert_eq!(
            (most.into_inner(), refused.into_inner()),
            (4, true),
            "beside a gate, the most traces under way at once wasn't 4, or no trace that \
             asked beside four was refused"
        );
        assert!(
            !paced.may_begin(3),
            "beside a gate, a fifth trace was let begin beside four"
        );
    }

    #[test]
    fn asks_made_together_take_the_last_place_once() {
        // Every thread reads the places taken as it asks, and the
        // answer here is slow, so without their lock each reads none
        // taken before the first is answered, and all take the place.
        let asked = Asked::default();
        let go = AtomicBool::new(false);
        let yeses = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..6 {
                scope.spawn(|| {
                    // Held until all six are started, and no longer
                    // than the paced while: a thread the host refused
                    // to start then fails the case, where five held
                    // at a barrier for a sixth would hang it.
                    crate::scratch::soon(|| go.load(Ordering::Relaxed));
                    let yes = asked.ask(|under_way| {
                        std::thread::sleep(Duration::from_millis(20));
                        under_way < 1
                    });
                    yeses.fetch_add(usize::from(yes), Ordering::Relaxed);
                });
            }
            go.store(true, Ordering::Relaxed);
        });
        assert_eq!(
            yeses.into_inner(),
            1,
            "six threads asking together for one place weren't given it once"
        );
    }

    #[test]
    fn a_trace_that_ends_gives_its_place_back() {
        // A place kept by a trace that ended leaves a keep beside a
        // gate tracing one at a time after its first few.
        let asked = Asked::default();
        let free = |under_way: usize| under_way == 0;
        assert!(asked.ask(free), "a free place was refused");
        let begun = asked.begun();
        // The first of a run's traces begins without asking, and
        // takes no place to give back.
        drop(asked.begun());
        assert!(
            !asked.ask(free),
            "a place taken was given twice, or a trace begun unasked gave one back"
        );
        drop(begun);
        assert!(asked.ask(free), "a trace that ended kept its place");
        drop(asked.begun());
        assert!(asked.ask(free), "a second trace that ended kept its place");
    }

    #[test]
    fn a_keeps_threads_asking_together_never_take_one_another_for_a_gate() {
        // Each of a keep's 16 tracing threads asks before it begins a VM
        // test, and a lock tried whole is held, for that instant, against
        // every other open of it, this process's too. Meanwhile the others
        // start nix, and a program started holds a copy of each file open
        // until it runs, with any lock on it.
        let scratch = Scratch::new("gating-together");
        let lock = scratch.join("changed-checks/gating.lock");
        fs::create_dir_all(lock.parent().expect("its folder")).expect("made");
        let asked = AtomicBool::new(false);
        let seen = std::thread::scope(|scope| {
            scope.spawn(|| {
                while !asked.load(Ordering::Relaxed) {
                    let _ = std::process::Command::new("changed-checks-starts-nothing").status();
                }
            });
            let asking: Vec<_> = (0..crate::alone::width::AT_ONCE)
                .map(|_| scope.spawn(|| (0..200).filter(|_| a_gate_runs(&lock)).count()))
                .collect();
            let seen = asking
                .into_iter()
                .map(|thread| thread.join().expect("asked"))
                .sum::<usize>();
            asked.store(true, Ordering::Relaxed);
            seen
        });
        assert_eq!(
            seen, 0,
            "with no gate, a keep's threads saw one {seen} times"
        );
    }
}
