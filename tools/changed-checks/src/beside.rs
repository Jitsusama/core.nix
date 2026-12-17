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
//! is got on a thread of its own while they evaluate. The two share the
//! chunks one evaluation takes there at once (`Slots`), so a run holds no
//! more with its base beside its tree than it held with the base first,
//! and a side that waits, or has few chunks left, leaves its places to
//! the other. The base's chunks have first call on them: a base is kept
//! behind a lock every other run with that base waits on, and its chunks
//! queued behind its own run's tree held that lock for longer than a base
//! got first did. They have it from when the base's thread begins its
//! names, its lock held, and not only once they are counted: until then
//! the tree's side filled every place, and the base held its lock idle
//! for as long as a chunk of the tree's took. What is no longer waited
//! for is a base another run is evaluating: the tree goes meanwhile, and
//! once the base has few chunks left.
//!
//! A base goes first, as before, on a person's own machine, whose cores
//! are shared with their work; where the base is kept already, since
//! getting it evaluates nothing; and where the tree is a clean commit
//! that holds the base's own tree (`in_turn`). Such a tree evaluates
//! nothing once its base is had, and where it is the base's own commit
//! the two are kept behind one lock, which one thread would hold while
//! it waited for the other. A base that fails beside its tree is said as
//! it fails, and the tree begins no further chunk: from a chunk of the
//! base's failing the tree's side takes no place, though the base's own
//! chunks under way are seen out before its thread ends and says so. What
//! the two sides'
//! evaluations held together at their most is read while they go and
//! kept in the run's line, since two at once had only been reckoned, from
//! what one chunk holds, and never read.

use std::cell::{OnceCell, RefCell};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{Scope, ScopedJoinHandle};
use std::time::{Duration, Instant};

use crate::checks::{self, Derivations};
use crate::runs::Run;
use crate::{by_tree, evaluating};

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
    /// The chunks the two sides share, where the base went beside the
    /// tree.
    slots: Option<Arc<Slots>>,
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

/// Whether the base at `base` is got before the tree whatever the machine:
/// where it is kept already, and where the tree is the clean commit
/// `compared` holding the base's own tree. Such a tree evaluates nothing
/// once its base is had, so beside it the two would evaluate one tree
/// twice; and the base's own commit is kept behind the lock the base is,
/// which the tree's thread could take and then wait for the base's thread
/// that waits on it, for ever.
pub fn in_turn(root: &str, base: &str, system: &str, compared: Option<&str>) -> bool {
    by_tree::has(root, base, system)
        || compared.is_some_and(|commit| by_tree::one_tree(root, commit, base))
}

/// Begin getting a comparison's base with `get`: on a thread of `scope`
/// where it goes beside the tree, noting what it evaluates in a run aside,
/// and else here and now, noting it in `noted` as it always was. It goes
/// beside the tree on a builder made for the run, unless `in_turn` says
/// it goes first whatever the machine.
pub fn begun<'scope>(
    scope: &'scope Scope<'scope, '_>,
    in_turn: bool,
    get: impl FnOnce(&mut Run) -> Got + Send + 'scope,
    noted: &mut Run,
) -> Base<'scope> {
    if in_turn || std::env::var_os(crate::HERE).is_none() {
        let began = Instant::now();
        let had = get(noted);
        if had.is_ok() {
            noted.phase("base", began.elapsed());
        }
        return Base {
            had: OnceCell::from(had),
            going: RefCell::new(None),
            slots: None,
            noted: RefCell::new(None),
        };
    }
    let at_once = checks::at_once_here(true);
    eprintln!(
        "changed-checks: evaluates the base beside the tree's other checks, the two sharing \
         the {at_once} chunks at once one evaluation takes here"
    );
    let slots = Arc::new(Slots::of(at_once));
    let mut aside = noted.aside();
    let (stop, stopped) = mpsc::channel();
    let sharing = Arc::clone(&slots);
    let going = Going {
        held: scope.spawn(move || most_held(Path::new("/proc"), &stopped)),
        base: scope.spawn(move || {
            let began = Instant::now();
            let mut ending = Ending::of(&sharing);
            let had = evaluating::sharing(&sharing, true, || get(&mut aside));
            ending.had = had.is_ok();
            drop(ending);
            if let Err(why) = &had {
                eprintln!("changed-checks: {}: {why}", failed_beside());
            }
            (had, aside, began.elapsed())
        }),
        stop,
    };
    Base {
        had: OnceCell::new(),
        going: RefCell::new(Some(going)),
        slots: Some(slots),
        noted: RefCell::new(None),
    }
}

/// The end of a base's thread: as it is dropped nothing is owed the
/// base's side, and the places are given up unless the base was `had`.
/// A thread that panicked passed the giving up by, so the tree evaluated
/// every chunk before the run said so.
struct Ending<'slots> {
    slots: &'slots Slots,
    had: bool,
}

impl<'slots> Ending<'slots> {
    /// The end of a thread whose base isn't had yet.
    fn of(slots: &'slots Slots) -> Self {
        Self { slots, had: false }
    }
}

impl Drop for Ending<'_> {
    fn drop(&mut self) {
        self.slots.ended(self.had);
    }
}

/// What a run says as its base fails beside its tree, before the base's
/// own words: the tree's ordinary checks may be minutes from done, and
/// the failure was said only once they were.
fn failed_beside() -> &'static str {
    "the base wasn't had, so the tree's evaluation stops at the chunks under way"
}

impl Base<'_> {
    /// What `work` gives of the tree's other checks: evaluated in the
    /// chunks the two sides share where the base went beside them, and
    /// not at all once the base is known not to have been had, when the
    /// run has nothing to compare them with.
    pub fn beside<T>(&self, work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        if let Some(Err(why)) = self.had.get() {
            return Err(why.clone());
        }
        match &self.slots {
            Some(slots) => evaluating::sharing(slots, false, work),
            None => work(),
        }
    }

    /// The base's derivations where they were had before the tree's
    /// evaluation began, and nothing where they are still being got
    /// beside it or weren't had: this waits for nothing.
    pub fn had_first(&self) -> Option<&Derivations> {
        self.had.get()?.as_ref().ok()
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

/// What the two sides have of the chunks they share: how many are under
/// way, whether they were given up, how many chunks of the base's side
/// have yet to begin, whether that side is owed first call though no
/// chunk of its is counted, and whether a chunk of its failed.
struct Room {
    under_way: usize,
    given_up: bool,
    ahead: usize,
    owed: bool,
    failed: bool,
}

/// The chunks the two sides of a comparison may have under way between
/// them, where its base is got beside its tree: as many as one evaluation
/// takes on this builder, so the two together take no more than the tree
/// took alone, and whichever side has a chunk to begin takes a place the
/// other leaves. Only one chunk of the two sides' is sure to go, as only
/// one of an evaluation's is: each further one begins only while memory
/// isn't stalling, where each side's first worker asked nothing of it and
/// the two kept two going through a stall. Once the base's side fails they
/// are given up, and the tree's side begins no further chunk. While a
/// chunk of the base's has yet to begin the tree's side takes no place
/// (`Side`), nor while the base's side is owed first call (`owe`), nor
/// from a chunk of the base's failing until its thread has ended.
pub struct Slots {
    most: usize,
    room: Mutex<Room>,
    freed: Condvar,
}

/// One side's chunks of an evaluation, among the places the two share.
/// The base's side goes first: it says how many chunks it has to begin,
/// and the other takes no place until each has begun or the side is done
/// with them, as when one failed.
pub struct Side<'slots> {
    slots: &'slots Slots,
    first: bool,
    /// Its chunks that have yet to begin, of those it goes first with.
    unbegun: AtomicUsize,
}

/// A chunk's place among them, given back as it is dropped.
pub struct Slot<'slots>(&'slots Slots);

/// Why a chunk has no place once the slots are given up.
const GIVEN_UP: &str = "its base wasn't had, so no more of the tree is evaluated";

impl Slots {
    /// Room for `at_once` chunks under way, one at the least.
    pub fn of(at_once: usize) -> Self {
        let (under_way, given_up, ahead, owed, failed) = (0, false, 0, false, false);
        Self {
            most: at_once.max(1),
            room: Mutex::new(Room {
                under_way,
                given_up,
                ahead,
                owed,
                failed,
            }),
            freed: Condvar::new(),
        }
    }

    /// One side's `chunks` of an evaluation: the base's side where it
    /// goes `first`.
    pub fn side(&self, first: bool, chunks: usize) -> Side<'_> {
        let unbegun = if first { chunks } else { 0 };
        if first {
            let mut room = self.room();
            room.ahead += unbegun;
            // Counted, its chunks hold the tree's side back themselves.
            room.owed = false;
            drop(room);
            self.freed.notify_all();
        }
        Side {
            slots: self,
            first,
            unbegun: AtomicUsize::new(unbegun),
        }
    }

    /// What the two sides have, read past a thread that panicked with it.
    fn room(&self) -> std::sync::MutexGuard<'_, Room> {
        self.room.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The base's side is owed first call from here on, though no chunk
    /// of its is counted: as its thread begins its names with its lock
    /// held, which every other run with that base waits on. It is owed
    /// until its chunks are counted (`side`) or its thread has ended
    /// (`ended`), so a base that waits on another run's lock is owed
    /// nothing.
    pub fn owe(&self) {
        self.room().owed = true;
    }

    /// The base's thread has ended: nothing is owed its side, no failed
    /// chunk of its holds the tree's back, and unless its base was `had`
    /// the places are given up, so no chunk takes one from here on and
    /// each that waits for one is told so. All are said under one lock:
    /// told first that nothing was owed, a chunk of the tree's began
    /// before it could be told the places were given up.
    pub fn ended(&self, had: bool) {
        let mut room = self.room();
        room.owed = false;
        room.failed = false;
        room.given_up |= !had;
        drop(room);
        self.freed.notify_all();
    }
}

impl<'slots> Side<'slots> {
    /// Wait for a chunk's place: the one place had while no chunk is
    /// under way, or a further one while `may_begin` says so. The tree's
    /// side has neither while a chunk of the base's has yet to begin,
    /// the base's side is owed first call (`Slots::owe`), or a chunk of
    /// the base's failed and its thread hasn't ended (`failed`).
    ///
    /// # Errors
    ///
    /// Once the slots are given up, saying so, and once `gone` says why
    /// this side's evaluation failed, with that: to one that waited too,
    /// since a chunk that waits was begun by nothing yet.
    pub fn take(
        &self,
        may_begin: impl Fn() -> bool,
        gone: impl Fn() -> Option<String>,
    ) -> Result<Slot<'slots>, String> {
        let slots = self.slots;
        let mut room = slots.room();
        loop {
            if room.given_up {
                return Err(GIVEN_UP.to_owned());
            }
            if let Some(why) = gone() {
                return Err(why);
            }
            let yields = !self.first && (room.ahead > 0 || room.owed || room.failed);
            let free = room.under_way == 0 || (room.under_way < slots.most && may_begin());
            if free && !yields {
                room.under_way += 1;
                if self.unbegun.load(Ordering::Relaxed) > 0 {
                    self.unbegun.fetch_sub(1, Ordering::Relaxed);
                    room.ahead = room.ahead.saturating_sub(1);
                    // The other side may take a place once none is ahead.
                    slots.freed.notify_all();
                }
                return Ok(Slot(slots));
            }
            // Woken as a place is left, and else asked again as often as
            // an evaluation's own workers ask, since what kept a place
            // from it may be a stall, which ends unannounced.
            room = slots
                .freed
                .wait_timeout(room, checks::WAIT_TO_BEGIN)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    /// A chunk of this side's failed. Where it is the base's, the tree's
    /// side takes no place from here until the base's thread has ended
    /// (`Slots::ended`): the one the failed chunk leaves, and those of
    /// the base's chunks still under way, were the tree's to begin
    /// chunks in until then, on a machine that had just killed an
    /// evaluation. Said as owed first call, it was unsaid where the base
    /// was tried again on the same thread, as a carried base is
    /// (`alone::past`), since counting that try's chunks ends what is
    /// owed.
    pub fn failed(&self) {
        if self.first {
            self.slots.room().failed = true;
        }
    }
}

impl Drop for Side<'_> {
    fn drop(&mut self) {
        // Chunks it never began, as after a failure, hold the other
        // side back no longer.
        let unbegun = *self.unbegun.get_mut();
        if unbegun > 0 {
            let mut room = self.slots.room();
            room.ahead = room.ahead.saturating_sub(unbegun);
            drop(room);
            self.slots.freed.notify_all();
        }
    }
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        self.0.room().under_way -= 1;
        // Each that waits asks again: woken alone, one of the tree's that
        // yields to the base's would leave the place idle.
        self.0.freed.notify_all();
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
mod tests;
