//! Waiting on what another thread or process does, by what is waited
//! for and never by a time sized to the machine. The guard's count and
//! its measure run at idle priority, and the build that runs the
//! scenarios runs every case at it: on a builder with more to run than
//! cores such a thread has waited past thirty seconds for a turn, so a
//! wait that gives up after ten fails with nothing wrong.
//!
//! A wait is taken as hung by the processor an idle thread was given
//! and not by seconds. While any wait is under way a thread of the
//! suite's own works without rest, at idle priority on Linux as what
//! is waited on is, and a wait fails only once that thread has been
//! given `HUNG` of processor time since the wait began with nothing
//! to show. Threads at one priority share the cores evenly, so what
//! it was given is what the thread waited on could have had: two
//! minutes' work on a quiet host, where that takes two minutes, and
//! the same work on a busy one, however long that takes there. A
//! thread that sleeps between turns keeps nearly its whole pace where
//! one that works is given a twelfth of a core (measured on two cores
//! with twenty-four idle threads working, 2026-12-11), so a count of
//! such turns was a plain two minutes.
//!
//! What it doesn't measure: a wait held up by the disk and not the
//! processor is given two minutes of a quiet processor's work, which
//! the scenarios' check, run on a disk in memory, never meets; and
//! on a Mac, where nothing here is lowered, the thread works at the
//! suite's own priority. A wait is judged at a look, so one that is
//! hung fails up to a pause past its two minutes.
//!
//! What it costs where a wait is truly hung: beside work at ordinary
//! priority the working thread is given nearly nothing, so there a
//! hung wait is never failed by this file. It says in the build's log
//! what it still waits for, at gaps that double, and once a gap has
//! passed the hour this repository's checks let a build be silent,
//! the build is ended, the wait's last word in its log; a build run
//! by hand with no such limit goes on. On a host that gives the
//! thread its share, the first wait taken as hung costs its two
//! minutes and every other a tenth of that from its next look, one
//! under way then as one begun after: a fault that hangs one wait
//! most often hangs each case that waits on the same.

use std::io::Write;
use std::panic::Location;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// The processor time the working thread is given before a wait that
/// began with it is taken as hung: eight times what the whole suite
/// takes on a quiet host.
const HUNG: Duration = Duration::from_mins(2);

/// How many times sooner a wait is taken as hung once another of its
/// run has been: a run that is red already is not kept two minutes
/// more by each case that waits on what the first found hung.
const SOONER: u32 = 10;

/// The pause before a wait's second look, where it names no other.
const FIRST: Duration = Duration::from_millis(1);

/// The longest pause between two looks. Each pause is a quarter
/// longer than the one before up to this, so a wait ends within a
/// quarter more than what it waits for takes, and looks some fifty
/// times in its first two minutes and twice a minute from then: one
/// that steps a guard at each look moves the guard's own clock by as
/// many steps and no more, fewer than the eight hundred looks the
/// loops before these could take, and what a case means by that clock
/// holds through a wait of hours.
const LONGEST: Duration = Duration::from_secs(30);

/// The pause from which a wait says in the build's log what it still
/// waits for: one that long is past forty seconds old, and a builder
/// that ends the build from outside leaves no other word of it.
const SAID: Duration = Duration::from_secs(10);

/// How much the working thread does between two readings of what it
/// was given: a few tens of microseconds' worth.
const PIECE: u32 = 10_000;

/// A thread that works while a wait is under way, and what it says
/// of itself: the suite's, and one of its own for a case that holds
/// what such a thread does.
struct Working {
    /// The processor time its thread has been given, as `kept` keeps
    /// it, when the thread last read it; where it `stands_in`, what a
    /// case says was given.
    given: AtomicU64,
    /// How many waits are under way: the thread works only while one is.
    under_way: AtomicUsize,
    /// How many times its thread went to sleep for want of a wait.
    slept: AtomicU64,
    /// Whether a wait it judged was taken as hung.
    hung: AtomicBool,
    /// Its thread, and whether that runs at idle priority.
    thread: OnceLock<(std::thread::JoinHandle<()>, bool)>,
    /// Whether no thread works for it: a case that holds the rule
    /// itself says what was given.
    stands_in: bool,
}

/// The suite's working thread, which every wait of a case is judged by.
static SUITE: Working = Working::new(false);

/// What `Working::given` keeps of the processor time `given`.
fn kept(given: Duration) -> u64 {
    u64::try_from(given.as_nanos()).unwrap_or(u64::MAX)
}

/// The processor time that `kept` stands for.
fn read(kept: u64) -> Duration {
    Duration::from_nanos(kept)
}

/// The processor time the calling thread has been given.
fn had() -> Duration {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: time is a valid timespec, which the call fills.
    let read = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &raw mut time) };
    assert_eq!(read, 0, "a thread's own processor time is always told");
    told(&time)
}

/// The processor time `time` tells of, as the clock fills one.
fn told(time: &libc::timespec) -> Duration {
    let seconds = u64::try_from(time.tv_sec).unwrap_or(0);
    let nanoseconds = u32::try_from(time.tv_nsec).unwrap_or(0);
    Duration::new(seconds, nanoseconds)
}

/// Whether the calling thread is at idle priority once asked to be.
#[cfg(target_os = "linux")]
fn lowered() -> bool {
    disk_guard::commands::idle();
    disk_guard::commands::at_idle()
}

/// Never on a Mac, where nothing the suite waits on is lowered.
#[cfg(not(target_os = "linux"))]
fn lowered() -> bool {
    false
}

impl Working {
    /// One no wait is under way for yet, whose thread is started by
    /// its first wait, or never where it `stands_in`.
    const fn new(stands_in: bool) -> Self {
        Self {
            given: AtomicU64::new(0),
            under_way: AtomicUsize::new(0),
            slept: AtomicU64::new(0),
            hung: AtomicBool::new(false),
            thread: OnceLock::new(),
            stands_in,
        }
    }

    /// Works while a wait is under way, saying in `given` the
    /// processor time it has had, and sleeps while none is. It first
    /// says through `ready` whether it runs at idle priority.
    fn works(&self, ready: &std::sync::mpsc::Sender<bool>) {
        // At idle priority, as the count and the measure are: it is given
        // a core as often as they are.
        let lowered = lowered();
        // The thread that started this one waits on the word, so it is
        // there to take it.
        ready.send(lowered).unwrap();
        loop {
            while self.under_way.load(Ordering::Acquire) == 0 {
                self.slept.fetch_add(1, Ordering::Relaxed);
                std::thread::park();
            }
            for piece in 0..PIECE {
                std::hint::black_box(piece);
            }
            self.given.store(kept(had()), Ordering::Relaxed);
        }
    }

    /// Its thread and whether that runs at idle priority, starting it
    /// where none works yet; none where a case's word stands in.
    fn thread(&'static self) -> Option<&'static (std::thread::JoinHandle<()>, bool)> {
        if self.stands_in {
            return None;
        }
        Some(self.thread.get_or_init(|| {
            let (ready, readied) = std::sync::mpsc::channel();
            let thread = std::thread::spawn(move || self.works(&ready));
            let lowered = readied
                .recv()
                .unwrap_or_else(|_| panic!("the working thread ended before it began"));
            (thread, lowered)
        }))
    }

    /// The processor time its thread has been given since its first
    /// wait began, or what a case said was.
    fn given(&self) -> Duration {
        read(self.given.load(Ordering::Relaxed))
    }
}

/// A wait under way: what judges it, the suite's working thread but
/// for a case that holds the rule itself; what that had been given
/// as the wait began; how much more it goes on for; how long it
/// pauses next; the pause from which it says what it still waits
/// for; and how many looks since its last word, of how many its
/// next word waits for.
pub(crate) struct Waited {
    working: &'static Working,
    began: Duration,
    patience: Duration,
    pause: Duration,
    says_from: Duration,
    unsaid: u32,
    quiet: u32,
}

impl Waited {
    /// A wait that begins now and looks again a millisecond on.
    pub(crate) fn begun() -> Self {
        Self::pausing(FIRST)
    }

    /// A wait that begins now and looks again `first` on: for one
    /// whose every look moves a guard's clock far, which so looks the
    /// fewer times.
    pub(crate) fn pausing(first: Duration) -> Self {
        Self::judged_by(first, &SUITE)
    }

    /// As `pausing`, judged by what `working` says it was given.
    fn judged_by(first: Duration, working: &'static Working) -> Self {
        // The thread before the count: one that can't be started
        // fails here, with no wait counted that nothing takes back.
        let thread = working.thread();
        // Under way before it reads where it began, so the thread
        // works from then.
        working.under_way.fetch_add(1, Ordering::Release);
        if let Some((thread, _)) = thread {
            thread.thread().unpark();
        }
        Self {
            working,
            began: working.given(),
            patience: HUNG,
            pause: first,
            says_from: SAID,
            unsaid: 0,
            quiet: 0,
        }
    }

    /// Lets go of the core before another look, for a quarter longer
    /// than the time before: what is waited for is often a thread at idle
    /// priority, which a wait that spins starves on a host with more
    /// to run than cores. Fails only where the wait is taken as hung,
    /// at the line of the case that waits, with what `unmet` says was
    /// still missing; from a pause of `SAID` on it says the same in
    /// the build's log, hung or not, as `word` spaces it.
    #[track_caller]
    pub(crate) fn pauses(&mut self, unmet: impl Fn() -> String) {
        // Straight to the stream, which the harness doesn't keep back
        // as it does what a case prints.
        self.looked(unmet, &mut std::io::stderr());
        // What is waited on has the core while this sleeps, and the
        // look that follows is the caller's.
        std::thread::sleep(self.pause);
        self.lengthens();
    }

    /// What a look that found nothing does before its pause, however
    /// the wait pauses: fails where the wait is taken as hung, and
    /// says in `log` what it still waits for where a word is due.
    #[track_caller]
    fn looked(&mut self, unmet: impl Fn() -> String, log: &mut dyn Write) {
        let had = self.goes_on(&unmet);
        if let Some(said) = self.word(had, unmet, Location::caller()) {
            // One that can't be written is nothing the wait turns on.
            let _ = writeln!(log, "{said}");
        }
    }

    /// The word due at this look, if one is: none before a pause of
    /// `says_from`, one at the first look from then, and from then
    /// one after twice as many silent looks as before the last. A
    /// hung wait that spoke at every pause kept its build from ever
    /// going silent, which is what a builder ends a hung build by
    /// where the working thread is given too little to fail it; at
    /// thirty seconds a look the gap passes an hour once the wait is
    /// some seventy minutes old.
    fn word(&mut self, had: Duration, unmet: impl Fn() -> String, at: &Location) -> Option<String> {
        if self.pause < self.says_from {
            return None;
        }
        if self.unsaid < self.quiet {
            self.unsaid += 1;
            return None;
        }
        self.unsaid = 0;
        self.quiet = (self.quiet * 2).max(1);
        Some(still(had, self.patience().0, &unmet(), at))
    }

    /// Makes the next pause a quarter longer, up to the longest.
    fn lengthens(&mut self) {
        self.pause = (self.pause + self.pause / 4).min(LONGEST);
    }

    /// How much the working thread may be given before the wait is
    /// taken as hung, and whether that is sooner than it began with,
    /// another wait judged by the same thread having been.
    fn patience(&self) -> (Duration, bool) {
        if self.working.hung.load(Ordering::Relaxed) {
            (self.patience / SOONER, true)
        } else {
            (self.patience, false)
        }
    }

    /// Fails where the wait is taken as hung, with what `unmet` says
    /// was still missing, and where the working thread has ended,
    /// which leaves nothing to take a wait as hung by; otherwise says
    /// what the working thread was given since the wait began.
    #[track_caller]
    fn goes_on(&self, unmet: impl Fn() -> String) -> Duration {
        if let Some((thread, _)) = self.working.thread.get() {
            assert!(
                !thread.is_finished(),
                "the suite's working thread ended, so no wait is taken as hung by it: there \
                 still wasn't {}",
                unmet()
            );
        }
        let had = self.working.given().saturating_sub(self.began);
        let (patience, sooner) = self.patience();
        if had >= patience {
            self.working.hung.store(true, Ordering::Relaxed);
            panic!("{}", hung(had, sooner, &unmet()));
        }
        had
    }
}

impl Drop for Waited {
    fn drop(&mut self) {
        self.working.under_way.fetch_sub(1, Ordering::Release);
    }
}

/// What a wait taken as hung says, the working thread having been
/// given `had` of processor time since it began with `unmet` still
/// missing; `sooner` where another wait's verdict shortened its own.
fn hung(had: Duration, sooner: bool, unmet: &str) -> String {
    let sooner = if sooner {
        " sooner, another wait of this run having been"
    } else {
        ""
    };
    format!(
        "taken as hung{sooner}: the suite's working thread has been given {:.1} s of \
         processor time since the wait began, and there still wasn't {unmet}",
        had.as_secs_f64()
    )
}

/// What a long wait says in the build's log: what it waits for, and
/// which case waits where, since several waits share their words and
/// cases side by side say theirs between each other's.
fn still(had: Duration, patience: Duration, unmet: &str, at: &Location) -> String {
    let thread = std::thread::current();
    let case = thread.name().unwrap_or("a thread with no name");
    format!(
        "disk-guard's suite still waits for {unmet}, in {case} at {}:{}: its working thread \
         has been given {:.1} s of processor time since the wait began, of the {:.0} s it \
         is taken as hung at",
        at.file(),
        at.line(),
        had.as_secs_f64(),
        patience.as_secs_f64()
    )
}

/// Looks for `done` until it is so, pausing between looks, and fails
/// only where the wait for `what` is taken as hung.
#[track_caller]
pub(crate) fn until(what: &str, mut done: impl FnMut() -> bool) {
    let mut waited = Waited::begun();
    while !done() {
        waited.pauses(|| what.to_owned());
    }
}

/// What `heard` is sent, however long its sender takes over it. Fails
/// where the sender ended without a word, and where the wait for
/// `what` is taken as hung.
#[track_caller]
pub(crate) fn heard<T>(what: &str, heard: &Receiver<T>) -> T {
    heard_through(Waited::begun(), what, heard, &mut std::io::stderr())
}

/// As `heard`, through the wait `waited`, which says in `log` what
/// it still waits for as a wait that pauses does.
#[track_caller]
fn heard_through<T>(mut waited: Waited, what: &str, heard: &Receiver<T>, log: &mut dyn Write) -> T {
    loop {
        match heard.recv_timeout(waited.pause) {
            Ok(sent) => return sent,
            Err(RecvTimeoutError::Disconnected) => {
                panic!("its sender ended with no word of {what}")
            }
            Err(RecvTimeoutError::Timeout) => {
                waited.looked(|| what.to_owned(), log);
                waited.lengthens();
            }
        }
    }
}

/// Sets its flag as it is let go, however the one holding it leaves:
/// by returning, or by a failure that unwinds past it. A waiter and
/// what it waits beside each tell the other they are done through
/// one, so neither waits out a side that failed.
pub(crate) struct SetOnLeaving<'flag>(pub(crate) &'flag AtomicBool);

impl Drop for SetOnLeaving<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Runs `works` while `waits` waits beside it on a thread of its
/// own, and gives what `works` did. Each is handed the flag that
/// says the other has left, by returning or by a failure: a waiter
/// taken as hung so stands down the work it was to stop, and work
/// that failed frees the waiter that waits on it.
pub(crate) fn beside<T>(
    waits: impl FnOnce(&AtomicBool) + Send,
    works: impl FnOnce(&AtomicBool) -> T,
) -> T {
    let (waited, worked) = (AtomicBool::new(false), AtomicBool::new(false));
    // Under the case's name, which a wait's word says: a waiter on a
    // thread with none said nothing of which case it waited for.
    let named = std::thread::Builder::new();
    let named = match std::thread::current().name() {
        Some(case) => named.name(case.to_owned()),
        None => named,
    };
    std::thread::scope(|scope| {
        let started = named.spawn_scoped(scope, || {
            let _waited = SetOnLeaving(&waited);
            waits(&worked);
        });
        started.expect("a thread for the waiter to wait on");
        let _worked = SetOnLeaving(&worked);
        works(&waited)
    })
}

mod tests;
