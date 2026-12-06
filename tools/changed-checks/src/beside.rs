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
//! got first did. What is no longer waited for is a base another run is
//! evaluating: the tree goes meanwhile, and once the base has few chunks
//! left.
//!
//! A base goes first, as before, on a person's own machine, whose cores
//! are shared with their work; where the base is kept already, since
//! getting it evaluates nothing; and where the tree is a clean commit
//! that holds the base's own tree (`in_turn`). Such a tree evaluates
//! nothing once its base is had, and where it is the base's own commit
//! the two are kept behind one lock, which one thread would hold while
//! it waited for the other. A base that fails beside its tree is said as
//! it fails, and the tree begins no further chunk. What the two sides'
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

/// The end of a base's thread: the places are given up as it is dropped
/// unless the base was `had`. A thread that panicked passed the giving up
/// by, so the tree evaluated every chunk before the run said so.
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
        // A stand-in for the red: a thread that panics gives nothing up.
        if !self.had && !std::thread::panicking() {
            self.slots.give_up();
        }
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
/// way, whether they were given up, and how many chunks of the base's
/// side have yet to begin.
struct Room {
    under_way: usize,
    given_up: bool,
    ahead: usize,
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
/// (`Side`).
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
        let (under_way, given_up, ahead) = (0, false, 0);
        Self {
            most: at_once.max(1),
            room: Mutex::new(Room {
                under_way,
                given_up,
                ahead,
            }),
            freed: Condvar::new(),
        }
    }

    /// One side's `chunks` of an evaluation: the base's side where it
    /// goes `first`.
    pub fn side(&self, first: bool, chunks: usize) -> Side<'_> {
        let unbegun = if first { chunks } else { 0 };
        self.room().ahead += unbegun;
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

    /// Give the slots up: no chunk takes a place from here on, and each
    /// that waits for one is told so.
    pub fn give_up(&self) {
        self.room().given_up = true;
        self.freed.notify_all();
    }
}

impl<'slots> Side<'slots> {
    /// Wait for a chunk's place: the one place had while no chunk is
    /// under way, or a further one while `may_begin` says so. The tree's
    /// side has neither while a chunk of the base's has yet to begin.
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
            // A stand-in for the red: a chunk isn't told its side failed.
            let _ = &gone;
            // A stand-in for the red: the tree's side yields to no chunk,
            // as nothing is given up here.
            let yields = !self.first && room.given_up;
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

    /// The time a busy host is allowed for what takes a moment: long
    /// enough that a place given late was never given.
    fn heard<T>(waiting: &Receiver<T>) -> Option<T> {
        let timed = test_pace::Timed::start();
        waiting
            .recv_timeout(timed.allowed(Duration::from_secs(5)))
            .ok()
    }

    /// A chunk of one side that asks for a place on a thread of its own,
    /// the base's where it goes `first`: when it had one, which it gives
    /// back at once, or why it had none. A case that waits for it through
    /// `heard` fails where the chunk never has a place, and doesn't hang.
    fn asking(
        slots: &Arc<Slots>,
        first: bool,
        may_begin: fn() -> bool,
        gone: impl Fn() -> Option<String> + Send + 'static,
    ) -> Receiver<Result<Instant, String>> {
        let (said, waiting) = mpsc::channel();
        let slots = Arc::clone(slots);
        std::thread::spawn(move || {
            let side = slots.side(first, 1);
            let took = side.take(may_begin, gone).map(|_place| Instant::now());
            let _ = said.send(took);
        });
        waiting
    }

    /// No word that a side failed.
    fn going() -> Option<String> {
        None
    }

    #[test]
    fn a_chunk_waits_for_a_place_the_other_side_leaves() {
        let slots = Arc::new(Slots::of(1));
        let side = slots.side(false, 1);
        let first = side.take(|| true, going).expect("a place");
        let waiting = asking(&slots, false, || true, going);
        // Long enough that a second place given at once would be stamped
        // well before this one is left.
        std::thread::sleep(Duration::from_millis(200));
        let left = Instant::now();
        drop(first);

        let waited = heard(&waiting).map(|took| took.map(|took| took >= left));
        assert_eq!(
            waited,
            Some(Ok(true)),
            "a second chunk began while the one place was taken, or never began"
        );
        assert!(
            side.take(|| true, going).is_ok(),
            "a place given back as its chunk ended wasn't there to take"
        );
    }

    #[test]
    fn while_no_further_chunk_may_begin_the_two_sides_keep_one_going() {
        let slots = Arc::new(Slots::of(8));
        let side = slots.side(false, 2);
        let stalled = || false;
        let only = side.take(stalled, going).expect("the one chunk sure to go");
        let waiting = asking(&slots, false, stalled, going);
        // Long enough that a second place given through the stall would
        // be stamped well before the first is left.
        std::thread::sleep(Duration::from_millis(200));
        let left = Instant::now();
        drop(only);

        let waited = heard(&waiting).map(|took| took.map(|took| took >= left));
        assert_eq!(
            waited,
            Some(Ok(true)),
            "a second chunk began through a stall with one under way, or none began once \
             that one ended"
        );
        let first = side.take(stalled, going).expect("the one chunk sure to go");
        assert!(
            side.take(|| true, going).is_ok(),
            "a further chunk had no place though memory stalled no longer"
        );
        drop(first);
    }

    #[test]
    fn slots_given_up_give_no_place_to_one_that_asks_or_waits() {
        let slots = Arc::new(Slots::of(1));
        let side = slots.side(false, 1);
        let taken = side.take(|| true, going).expect("a place");
        let waiting = asking(&slots, false, || true, going);
        // The other side is let reach its wait, though the case holds
        // either way: given up first, it is refused as it asks.
        std::thread::sleep(Duration::from_millis(100));
        slots.give_up();
        // The place is left only now, so a waiter the giving up didn't
        // refuse takes it.
        drop(taken);

        assert_eq!(
            heard(&waiting).map(|took| took.map(|_| ())),
            Some(Err(GIVEN_UP.to_owned())),
            "a chunk that waited as the slots were given up wasn't told so"
        );
        assert_eq!(
            side.take(|| true, going).map(|_place| ()),
            Err(GIVEN_UP.to_owned()),
            "a place was given after the slots were given up"
        );
    }

    // A base is kept behind a lock that every other run with that base
    // waits on, taken before its evaluation begins. Its chunks took a
    // place as any chunk did, whichever asked first, so beside a tree of
    // many chunks the base went at about half its width, its lock held
    // the while: longer than a run that got its base first held it.
    #[test]
    fn the_trees_side_takes_no_place_while_a_chunk_of_the_bases_has_yet_to_begin() {
        let slots = Arc::new(Slots::of(2));
        let base = slots.side(true, 2);
        let one = base.take(|| true, going).expect("the base's first chunk");
        // A place is free, and the base's second chunk hasn't asked yet.
        let waiting = asking(&slots, false, || true, going);
        // Long enough that a place the tree took at once would be stamped
        // well before the base's is left.
        std::thread::sleep(Duration::from_millis(200));
        let two = base.take(|| true, going).map(|_place| ());
        let left = Instant::now();
        drop(one);

        let waited = heard(&waiting).map(|took| took.map(|took| took >= left));
        assert_eq!(
            (two, waited),
            (Ok(()), Some(Ok(true))),
            "a chunk of the tree's took the place the base's second chunk had yet to ask \
             for, or had none once each of the base's had begun"
        );
        // A base that ends with chunks it never began, as one that failed
        // does, holds the tree back no longer.
        drop(slots.side(true, 3));
        assert!(
            matches!(heard(&asking(&slots, false, || true, going)), Some(Ok(_))),
            "the tree's side had no place once the base's was done with its chunks"
        );
    }

    // A worker takes its chunk and then waits for a place. Once another
    // chunk of its side failed it still had its place in turn and
    // evaluated, for a side that had failed already: on a machine that
    // had just killed an evaluation for memory, as many more began as
    // waited. A chunk that waits is told, and has the failure's words.
    #[test]
    fn a_chunk_that_asks_or_waits_as_its_side_fails_has_no_place() {
        let slots = Arc::new(Slots::of(1));
        let side = slots.side(false, 2);
        let killed = || Some("a chunk was killed".to_owned());
        assert_eq!(
            side.take(|| true, killed).map(|_place| ()),
            Err("a chunk was killed".to_owned()),
            "a chunk that asked once its side had failed was given a place"
        );
        let taken = side.take(|| true, going).expect("a place");
        let failed = Arc::new(Mutex::new(None));
        let told = Arc::clone(&failed);
        let gone = move || told.lock().expect("what failed").clone();
        let waiting = asking(&slots, false, || true, gone);
        // The chunk is let reach its wait, though the case holds either
        // way: told first, it is refused as it asks.
        std::thread::sleep(Duration::from_millis(100));
        *failed.lock().expect("what failed") = Some("a chunk was killed".to_owned());
        // The place is left only now, as the chunk that failed leaves its.
        drop(taken);

        assert_eq!(
            heard(&waiting).map(|took| took.map(|_| ())),
            Some(Err("a chunk was killed".to_owned())),
            "a chunk that waited as another of its side failed took the place it left"
        );
    }

    // A base's thread gave the places up where its base failed, and one
    // that panicked passed that by: the tree evaluated every chunk it
    // had, and the run said the panic only then.
    #[test]
    fn a_bases_thread_that_ends_without_its_base_gives_the_places_up() {
        for panics in [false, true] {
            let slots = Slots::of(2);
            let ended = std::thread::scope(|scope| {
                let ending = scope.spawn(|| {
                    let _ending = Ending::of(&slots);
                    assert!(!panics, "the base's thread panics, as this case has it");
                });
                ending.join().is_ok()
            });
            let side = slots.side(false, 1);
            assert_eq!(
                (ended, side.take(|| true, going).map(|_place| ())),
                (!panics, Err(GIVEN_UP.to_owned())),
                "a base's thread that ended without its base, by a panic where {panics} \
                 says so, left the tree its places"
            );
        }
        let slots = Slots::of(2);
        let mut ending = Ending::of(&slots);
        ending.had = true;
        drop(ending);
        assert!(
            slots.side(false, 1).take(|| true, going).is_ok(),
            "a base's thread that ended with its base gave the places up"
        );
    }
}
