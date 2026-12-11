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
//! processor is given two minutes of a quiet processor's work, and
//! on a Mac, where nothing here is lowered, the thread works at the
//! suite's own priority.

use std::io::Write;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// The processor time the working thread is given before a wait that
/// began with it is taken as hung: eight times what the whole suite
/// takes on a quiet host.
const HUNG: Duration = Duration::from_mins(2);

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

/// The processor time the working thread has been given, in
/// nanoseconds, as it last read it.
static GIVEN: AtomicU64 = AtomicU64::new(0);

/// How many waits are under way: the thread works only while one is.
static UNDER_WAY: AtomicUsize = AtomicUsize::new(0);

/// The working thread, and whether it runs at idle priority.
static WORKING: OnceLock<(std::thread::Thread, bool)> = OnceLock::new();

/// The processor time the calling thread has been given.
fn had() -> Duration {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: time is a valid timespec, which the call fills.
    let read = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &raw mut time) };
    assert_eq!(read, 0, "a thread's own processor time is always told");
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

/// Works while a wait is under way, saying in `GIVEN` the processor
/// time it has had, and sleeps while none is. It first says through
/// `ready` whether it runs at idle priority.
fn works(ready: &std::sync::mpsc::Sender<bool>) {
    // At idle priority, as the count and the measure are: it is given
    // a core as often as they are.
    let lowered = lowered();
    // The thread that started this one waits on the word, so it is
    // there to take it.
    ready.send(lowered).unwrap();
    loop {
        while UNDER_WAY.load(Ordering::Acquire) == 0 {
            std::thread::park();
        }
        for piece in 0..PIECE {
            std::hint::black_box(piece);
        }
        let given = u64::try_from(had().as_nanos()).unwrap_or(u64::MAX);
        GIVEN.store(given, Ordering::Relaxed);
    }
}

/// The working thread and whether it runs at idle priority, starting
/// it where none works yet.
fn working() -> &'static (std::thread::Thread, bool) {
    WORKING.get_or_init(|| {
        let (ready, readied) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || works(&ready));
        let lowered = readied
            .recv()
            .unwrap_or_else(|_| panic!("the working thread ended before it began"));
        (thread.thread().clone(), lowered)
    })
}

/// The processor time the working thread has been given since the
/// first wait of this run began.
fn given() -> Duration {
    working();
    Duration::from_nanos(GIVEN.load(Ordering::Relaxed))
}

/// A wait under way: what the working thread had been given as it
/// began, how much more it goes on for, how long it pauses next, and
/// what says how much was given, the working thread but for a case
/// that holds the rule itself.
pub(crate) struct Waited {
    began: Duration,
    patience: Duration,
    pause: Duration,
    given: fn() -> Duration,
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
        Self::judged_by(first, given)
    }

    /// As `pausing`, what `given` says standing for what the working
    /// thread was given.
    fn judged_by(first: Duration, given: fn() -> Duration) -> Self {
        // Under way before it reads where it began, so the thread
        // works from then.
        UNDER_WAY.fetch_add(1, Ordering::Release);
        working().0.unpark();
        Self {
            began: given(),
            patience: HUNG,
            pause: first,
            given,
        }
    }

    /// The same wait, taken as hung only once the working thread has
    /// been given `patience`: for what a quiet host's disk can hold up
    /// past `HUNG`, which no processor time measures.
    pub(crate) fn outlasting(mut self, patience: Duration) -> Self {
        self.patience = patience;
        self
    }

    /// Lets go of the core before another look, for a quarter longer
    /// than the time before: what is waited for is often a thread at idle
    /// priority, which a wait that spins starves on a host with more
    /// to run than cores. Fails only where the wait is taken as hung,
    /// at the line of the case that waits, with what `unmet` says was
    /// still missing; from a pause of `SAID` on it says the same in
    /// the build's log, hung or not.
    #[track_caller]
    pub(crate) fn pauses(&mut self, unmet: impl Fn() -> String) {
        let had = self.goes_on(&unmet);
        if self.pause >= SAID {
            // Straight to the stream, which the harness doesn't keep
            // back as it does what a case prints. One that can't be
            // written is nothing the wait turns on.
            let said = still(had, self.patience, &unmet());
            let _ = writeln!(std::io::stderr(), "{said}");
        }
        // What is waited on has the core while this sleeps, and the
        // look that follows is the caller's.
        std::thread::sleep(self.pause);
        self.lengthens();
    }

    /// Makes the next pause a quarter longer, up to the longest.
    fn lengthens(&mut self) {
        self.pause = (self.pause + self.pause / 4).min(LONGEST);
    }

    /// Fails where the wait is taken as hung, with what `unmet` says
    /// was still missing; otherwise says what the working thread was
    /// given since the wait began.
    #[track_caller]
    fn goes_on(&self, unmet: impl Fn() -> String) -> Duration {
        let had = (self.given)().saturating_sub(self.began);
        assert!(had < self.patience, "{}", hung(had, &unmet()));
        had
    }
}

impl Drop for Waited {
    fn drop(&mut self) {
        UNDER_WAY.fetch_sub(1, Ordering::Release);
    }
}

/// What a wait taken as hung says, a thread at idle priority having
/// been given `had` of processor time since it began with `unmet`
/// still missing.
fn hung(had: Duration, unmet: &str) -> String {
    format!(
        "taken as hung: a thread at idle priority has been given {:.1} s of processor time \
         since the wait began, and there still wasn't {unmet}",
        had.as_secs_f64()
    )
}

/// What a long wait says in the build's log before each pause.
fn still(had: Duration, patience: Duration, unmet: &str) -> String {
    format!(
        "disk-guard's suite still waits for {unmet}: a thread at idle priority has been \
         given {:.1} s of processor time since the wait began, of the {:.0} s it is \
         taken as hung at",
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
    heard_through(Waited::begun(), what, heard)
}

/// As `heard`, through the wait `waited`.
#[track_caller]
fn heard_through<T>(mut waited: Waited, what: &str, heard: &Receiver<T>) -> T {
    loop {
        match heard.recv_timeout(waited.pause) {
            Ok(sent) => return sent,
            Err(RecvTimeoutError::Disconnected) => {
                panic!("its sender ended with no word of {what}")
            }
            Err(RecvTimeoutError::Timeout) => {
                waited.goes_on(|| what.to_owned());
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

thread_local! {
    /// What a case that holds the rule itself says was given, on its
    /// own thread alone.
    static SAID_GIVEN: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
}

/// What the calling case said was given.
fn said_given() -> Duration {
    SAID_GIVEN.get()
}

#[test]
fn a_wait_ends_at_the_look_that_finds_what_it_waits_for() {
    let mut looks = 0;
    until("a fourth look", || {
        looks += 1;
        looks == 4
    });
    assert_eq!(looks, 4, "it looked on until it was so and no further");
    let (says, hears) = std::sync::mpsc::channel();
    let sender = std::thread::spawn(move || says.send(7));
    assert_eq!(heard("a seven", &hears), 7, "what was sent");
    sender.join().unwrap().unwrap();
}

#[test]
fn a_wait_pauses_a_quarter_longer_each_look_up_to_its_longest() {
    let mut waited = Waited::pausing(LONGEST * 16 / 25);
    let mut pauses = Vec::new();
    for _ in 0..4 {
        pauses.push(waited.pause);
        waited.lengthens();
    }
    assert_eq!(
        pauses,
        [LONGEST * 16 / 25, LONGEST * 4 / 5, LONGEST, LONGEST],
        "a quarter longer each time, to the longest"
    );
    let mut quick = Waited::pausing(FIRST * 4);
    quick.pauses(|| "nothing: the wait has only begun".to_owned());
    assert_eq!(quick.pause, FIRST * 5, "a pause taken lengthens the next");
}

#[test]
fn a_wait_goes_on_until_as_much_was_given_since_it_began_as_it_has_patience_for() {
    // Begun with an hour given already, which is none of its own.
    let (hour, nearly) = (Duration::from_hours(1), HUNG.saturating_sub(FIRST));
    SAID_GIVEN.set(hour);
    let mut waited = Waited::judged_by(FIRST, said_given);
    assert_eq!(waited.patience, HUNG, "a wait has the patience all have");
    let unmet = || "a word that never comes".to_owned();
    assert_eq!(waited.goes_on(unmet), Duration::ZERO, "none given yet");
    SAID_GIVEN.set(hour + nearly);
    waited.pauses(unmet);
    assert_eq!(waited.goes_on(unmet), nearly, "short of its patience");
    SAID_GIVEN.set(hour + HUNG);
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| waited.goes_on(unmet)));
    let said = failed.expect_err("it went on with its patience spent");
    let said = said.downcast_ref::<String>().map(String::as_str);
    assert_eq!(
        said,
        Some(hung(HUNG, "a word that never comes").as_str()),
        "what a hung wait says"
    );
    // One given more patience goes on past where the others end.
    let patient = Waited::judged_by(FIRST, said_given).outlasting(HUNG * 2);
    SAID_GIVEN.set(hour + HUNG * 2 + nearly);
    assert_eq!(patient.goes_on(unmet), HUNG + nearly, "within its own");
}

#[test]
#[should_panic(expected = "and there still wasn't an answer")]
fn a_wait_on_a_sender_that_says_nothing_is_taken_as_hung_as_any_other() {
    let (says, hears) = std::sync::mpsc::channel::<u8>();
    // As one whose patience is all spent as it begins.
    let spent = Waited::judged_by(FIRST, said_given).outlasting(Duration::ZERO);
    heard_through(spent, "an answer", &hears);
    drop(says);
}

#[test]
#[should_panic(expected = "its sender ended with no word of an answer")]
fn a_wait_on_a_sender_that_ended_without_a_word_fails_at_once() {
    let (says, hears) = std::sync::mpsc::channel::<u8>();
    drop(says);
    heard("an answer", &hears);
}

/// The one case here that can only pass or never end: nothing but
/// the working thread says it was given a core, and a host that
/// gives it none is the host no wait is hung on.
#[test]
fn the_working_thread_is_given_processor_while_a_wait_is_under_way() {
    let waited = Waited::begun();
    let first = given();
    while given() == first {
        std::thread::yield_now();
    }
    drop(waited);
    assert_eq!(
        working().1,
        cfg!(target_os = "linux"),
        "it works at idle priority wherever what is waited on does"
    );
}

#[test]
fn a_flag_is_set_as_its_holder_leaves_by_a_failure_too() {
    let (left, failed) = (AtomicBool::new(false), AtomicBool::new(false));
    drop(SetOnLeaving(&left));
    assert!(left.load(Ordering::Relaxed), "set as its holder returned");
    let unwound = std::panic::catch_unwind(|| {
        let _set = SetOnLeaving(&failed);
        panic!("a waiter taken as hung");
    });
    assert!(unwound.is_err(), "the holder failed");
    assert!(failed.load(Ordering::Relaxed), "set as its holder failed");
}
