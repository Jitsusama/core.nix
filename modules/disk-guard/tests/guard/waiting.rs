//! Waiting on what another thread or process does, by what is waited
//! for and never by a time sized to the machine. The guard's count and
//! its measure run at idle priority, and the package's own build runs
//! every case at it: on a builder with more to run than cores such a
//! thread has waited past thirty seconds for a turn, so a wait that
//! gives up after ten fails with nothing wrong.
//!
//! A wait is taken as hung by turns and not by seconds. A thread of
//! the suite's own, at idle priority as what is waited on is, counts
//! each turn it gets, and a wait fails only once that thread has had
//! `HUNG` turns since the wait began with nothing to show. On a quiet
//! host that is two minutes, so a case whose event can never come
//! says so soon; on one too busy to give an idle thread its turn the
//! count stands still, and the wait goes on with it.

use std::sync::Once;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// How long the counting thread sleeps between two turns.
const TURN: Duration = Duration::from_millis(5);

/// The turns of the counting thread a wait goes on for before it is
/// taken as hung: two minutes of them on a quiet host, eight times as
/// long as the whole suite takes on one, and as long as they take on
/// a busy one.
const HUNG: u64 = 24_000;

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

/// The turns the counting thread has had.
static TURNS: AtomicU64 = AtomicU64::new(0);

/// Whether the counting thread was started.
static COUNTING: Once = Once::new();

/// How many turns a thread at idle priority has had since the first
/// wait of this run began, starting that thread where none counts yet.
fn turns() -> u64 {
    COUNTING.call_once(|| {
        std::thread::spawn(|| {
            // At idle priority, as the count and the measure are: the
            // turns it is given are the turns they are given.
            #[cfg(target_os = "linux")]
            disk_guard::commands::idle();
            loop {
                std::thread::sleep(TURN);
                TURNS.fetch_add(1, Ordering::Relaxed);
            }
        });
    });
    TURNS.load(Ordering::Relaxed)
}

/// A wait under way: the turns counted as it began, how many more it
/// goes on for, and how long it pauses next.
pub(crate) struct Waited {
    began: u64,
    patience: u64,
    pause: Duration,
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
        Self {
            began: turns(),
            patience: HUNG,
            pause: first,
        }
    }

    /// Lets go of the core before another look, for a quarter longer
    /// than the time before: what is waited for is often a thread at idle
    /// priority, which a wait that spins starves on a host with more
    /// to run than cores. Fails only where the wait is taken as hung,
    /// at the line of the case that waits, with what `unmet` says was
    /// still missing.
    #[track_caller]
    pub(crate) fn pauses(&mut self, unmet: impl FnOnce() -> String) {
        self.goes_on(unmet);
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
    /// was still missing, and does nothing else.
    #[track_caller]
    fn goes_on(&self, unmet: impl FnOnce() -> String) {
        let had = turns().saturating_sub(self.began);
        assert!(had < self.patience, "{}", said(had, &unmet()));
    }
}

/// What a wait taken as hung says, a thread at idle priority having
/// had `had` turns since it began with `unmet` still missing.
fn said(had: u64, unmet: &str) -> String {
    format!(
        "taken as hung: a thread at idle priority has had {had} turns since the wait began, \
         and there still wasn't {unmet}"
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
    let mut waited = Waited::begun();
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
fn the_counting_thread_has_its_turns_which_a_wait_counts_from() {
    let first = turns();
    until("the counting thread's next turn", || turns() > first);
}

#[test]
#[should_panic(expected = "and there still wasn't a word that never comes")]
fn a_wait_is_hung_once_an_idle_thread_has_had_its_turns_and_says_what_never_came() {
    let mut waited = Waited::begun();
    // As one whose turns have all been had.
    waited.patience = 0;
    waited.pauses(|| "a word that never comes".to_owned());
}

#[test]
#[should_panic(expected = "its sender ended with no word of an answer")]
fn a_wait_on_a_sender_that_ended_without_a_word_fails_at_once() {
    let (says, hears) = std::sync::mpsc::channel::<u8>();
    drop(says);
    heard("an answer", &hears);
}
