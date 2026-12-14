//! The server's one clock: a thread made once, as the server starts, that
//! rings what it was set to once a time has passed. Every watch the server
//! follows keeps one timer on it (upstream.rs), set as a try begins and
//! again as it connects, and stopped as it is answered or ends, so a
//! daemon that holds a try for ever is still said, and no try costs a
//! thread of its own. A machine that can give the server no thread fails
//! it here, in words, before it serves anything; after that the clock
//! makes nothing that could fail, and setting or stopping a timer is a
//! lock taken and let go, so nothing here can end the thread that follows
//! a daemon. A timer stopped while it rings stays stopped, and one set
//! anew while it rings stands, whatever that ring then asks.

use std::collections::BTreeMap;
use std::io;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// What a timer rings once its time has passed. It answers how long from
/// then it is to be rung again, or none where it has nothing more to say.
type Rings = Box<dyn FnMut() -> Option<Duration> + Send>;

/// One timer: when it is due, and what it then rings.
struct Timer {
    due: Instant,
    rings: Rings,
}

/// Every timer set, by the number of whoever set it, and which one rings.
#[derive(Default)]
struct Timers {
    set: BTreeMap<u64, Timer>,
    /// The number of the timer that rings now, which is out of those set
    /// and rung with this lock let go: none once it is stopped or set
    /// anew meanwhile, so that what its ring asks is dropped.
    ringing: Option<u64>,
}

/// The clock: its timers, and the word that one was set.
#[derive(Default)]
pub struct Clock {
    timers: Mutex<Timers>,
    set: Condvar,
}

impl std::fmt::Debug for Clock {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.debug_struct("Clock").finish_non_exhaustive()
    }
}

impl Clock {
    /// Starts the clock on a thread of its own, the only one it ever makes.
    ///
    /// # Errors
    ///
    /// The machine gave it no thread.
    pub fn start() -> io::Result<Arc<Self>> {
        let clock = Arc::new(Self::default());
        let running = Arc::clone(&clock);
        thread::Builder::new()
            .name("clock".to_owned())
            .spawn(move || running.run())?;
        Ok(clock)
    }

    /// Sets the timer `number` to ring `rings` once `wait` has passed, in
    /// place of whatever it was set to. Set while it rings, it stands as
    /// set here, whatever that ring asks.
    pub fn set(
        &self,
        number: u64,
        wait: Duration,
        rings: impl FnMut() -> Option<Duration> + Send + 'static,
    ) {
        let timer = Timer {
            due: after(wait),
            rings: Box::new(rings),
        };
        let mut timers = self.timers();
        timers.set.insert(number, timer);
        timers.ringing.take_if(|ringing| *ringing == number);
        drop(timers);
        self.set.notify_one();
    }

    /// Stops the timer `number`, which then rings nothing: a ring it is
    /// in the middle of ends, and is not rung again whatever it asks. The
    /// clock isn't woken for it: where it was waiting on this timer it
    /// wakes once at the time it was due, finds nothing to ring and waits
    /// for the next.
    pub fn stop(&self, number: u64) {
        let mut timers = self.timers();
        timers.set.remove(&number);
        timers.ringing.take_if(|ringing| *ringing == number);
    }

    fn timers(&self) -> MutexGuard<'_, Timers> {
        self.timers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Rings each timer as it comes due, the soonest first, for as long as
    /// the server runs.
    fn run(&self) {
        let mut timers = self.timers();
        loop {
            let now = Instant::now();
            let soonest = timers
                .set
                .iter()
                .min_by_key(|(_, timer)| timer.due)
                .map(|(number, timer)| (*number, timer.due));
            timers = match soonest {
                None => self
                    .set
                    .wait(timers)
                    .unwrap_or_else(PoisonError::into_inner),
                Some((_, due)) if due > now => {
                    let (timers, _) = self
                        .set
                        .wait_timeout(timers, due.saturating_duration_since(now))
                        .unwrap_or_else(PoisonError::into_inner);
                    timers
                }
                Some((number, _)) => {
                    let rung = timers.set.remove(&number);
                    timers.ringing = Some(number);
                    // Rung with the timers let go: what it rings takes its
                    // watch's lock, which a follower may hold as it sets one.
                    drop(timers);
                    let again = rung.and_then(|mut timer| {
                        let wait = (timer.rings)()?;
                        timer.due = after(wait);
                        Some(timer)
                    });
                    let mut timers = self.timers();
                    // A stop or a set under this number while it rang took
                    // the mark, and stands: its follower has moved on from
                    // what this one timed, so what the ring asks is dropped.
                    if timers.ringing.take() == Some(number)
                        && let Some(timer) = again
                    {
                        timers.set.insert(number, timer);
                    }
                    timers
                }
            };
        }
    }
}

/// The moment `wait` from now. A wait past what the clock can count, which
/// no feed may name, is taken as none rather than stopping the clock.
fn after(wait: Duration) -> Instant {
    let now = Instant::now();
    now.checked_add(wait).unwrap_or(now)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, Receiver, Sender};

    use super::*;

    /// How long a case waits for a ring it is owed.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// A wait short enough to sit out and long enough to tell from none,
    /// one a few times longer, and one no case could sit out. No case
    /// holds any as a time not to pass, and each sets its timers soonest
    /// first, so a machine that stalls between two lines rings them in
    /// the same order: each reads the rings it is owed, in that order.
    const SOON: Duration = Duration::from_millis(100);
    const LATER: Duration = Duration::from_millis(400);
    const NEVER: Duration = Duration::from_hours(1);

    fn clock() -> Arc<Clock> {
        Clock::start().expect("a thread for the clock")
    }

    /// Every ring `heard` until no timer is left that could ring: each
    /// timer holds a way to say it rang, and lets it go once it is done
    /// with, stopped or set anew.
    fn all<Said>(heard: &Receiver<Said>) -> Vec<Said> {
        let mut all = Vec::new();
        while let Ok(said) = heard.recv_timeout(PATIENCE) {
            all.push(said);
        }
        all
    }

    #[test]
    fn a_timer_rings_once_and_no_sooner_than_its_time() {
        let clock = clock();
        let (rang, heard) = mpsc::channel();
        let set = Instant::now();
        clock.set(1, LATER, move || {
            let _ = rang.send(Instant::now());
            None
        });
        let after: Vec<Duration> = all(&heard)
            .iter()
            .map(|at| at.duration_since(set))
            .collect();
        assert_eq!(after.len(), 1, "a timer set once rang at {after:?}");
        assert!(
            after[0] >= LATER,
            "a timer set for {LATER:?} rang {:?} after it was set",
            after[0]
        );
    }

    #[test]
    fn timers_ring_each_at_its_own_time() {
        let clock = clock();
        let (rang, heard) = mpsc::channel();
        for (number, wait, said) in [(2, SOON, "the sooner"), (1, LATER, "the later")] {
            let rang = rang.clone();
            clock.set(number, wait, move || {
                let _ = rang.send(said);
                None
            });
        }
        drop(rang);
        assert_eq!(
            all(&heard),
            ["the sooner", "the later"],
            "two timers rang otherwise than each at its time"
        );
    }

    #[test]
    fn a_timer_stopped_rings_nothing() {
        let clock = clock();
        let (rang, heard) = mpsc::channel();
        // The clock is held in a first ring, due before any other, until
        // one timer is set and stopped and another set for after it, as a
        // follower stops its timer from a thread of its own. So however
        // the machine stalls the one is stopped before its time, and by
        // the other's ring that time has passed.
        let (go, held) = mpsc::channel::<()>();
        clock.set(0, Duration::ZERO, move || {
            let _ = held.recv();
            None
        });
        for (number, wait, said) in [(1, SOON, "the stopped"), (2, LATER, "the other")] {
            let rang = rang.clone();
            clock.set(number, wait, move || {
                let _ = rang.send(said);
                None
            });
        }
        drop(rang);
        clock.stop(1);
        go.send(()).expect("the clock is held in its first ring");
        assert_eq!(all(&heard), ["the other"], "a timer stopped still rang");
    }

    #[test]
    fn a_timer_set_again_rings_only_what_it_was_last_set_to() {
        let clock = clock();
        let (rang, heard) = mpsc::channel();
        for (wait, said) in [(NEVER, "as first set"), (SOON, "as last set")] {
            let rang = rang.clone();
            clock.set(1, wait, move || {
                let _ = rang.send(said);
                None
            });
        }
        drop(rang);
        assert_eq!(
            all(&heard),
            ["as last set"],
            "a timer set twice under one number rang otherwise than as last set"
        );
    }

    #[test]
    fn a_timer_is_rung_again_for_as_long_as_it_asks_and_no_sooner_than_it_asks() {
        let clock = clock();
        let (rang, heard) = mpsc::channel();
        let mut rings = 0;
        // Set for one wait and asking a longer one, so a ring that came
        // again after the first, or after none, is told from one that
        // waited what it was asked.
        clock.set(1, SOON, move || {
            rings += 1;
            let _ = rang.send(Instant::now());
            (rings < 3).then_some(LATER)
        });
        let rang = all(&heard);
        assert_eq!(
            rang.len(),
            3,
            "a timer that asked twice to be rung again, then no more, rang at {rang:?}"
        );
        for pair in rang.windows(2) {
            let waited = pair[1].duration_since(pair[0]);
            assert!(
                waited >= LATER,
                "a timer that asked to be rung again {LATER:?} on was rung {waited:?} on"
            );
        }
    }

    /// Sets the timer 1 to ring at once, saying "the older" as each ring
    /// begins and asking twice to be rung again, its first ring held
    /// until the case lets it go by what this answers. What a case does
    /// between hearing that ring begin and letting it go, it does while
    /// the timer rings, as a follower does from a thread of its own.
    fn held_in_its_ring(clock: &Clock, rang: Sender<&'static str>) -> Sender<()> {
        let (go, held) = mpsc::channel::<()>();
        let mut rings = 0;
        clock.set(1, Duration::ZERO, move || {
            rings += 1;
            let _ = rang.send("the older");
            if rings == 1 {
                let _ = held.recv();
            }
            (rings < 3).then_some(SOON)
        });
        go
    }

    #[test]
    fn a_timer_stopped_while_it_rings_is_not_rung_again() {
        let clock = clock();
        let (rang, heard) = mpsc::channel();
        let go = held_in_its_ring(&clock, rang);
        let began = heard.recv_timeout(PATIENCE);
        assert_eq!(began, Ok("the older"), "the timer's first ring");
        clock.stop(1);
        go.send(()).expect("the clock is held in the timer's ring");
        assert_eq!(
            all(&heard),
            [""; 0],
            "a timer stopped while it rang was put back by what its ring asked, and rang on"
        );
    }

    #[test]
    fn a_timer_set_anew_while_it_rings_stands() {
        let clock = clock();
        let (rang, heard) = mpsc::channel();
        let go = held_in_its_ring(&clock, rang.clone());
        let began = heard.recv_timeout(PATIENCE);
        assert_eq!(began, Ok("the older"), "the timer's first ring");
        clock.set(1, SOON, move || {
            let _ = rang.send("the newer");
            None
        });
        go.send(()).expect("the clock is held in the timer's ring");
        assert_eq!(
            all(&heard),
            ["the newer"],
            "a timer set anew while it rang was written over by what its ring asked"
        );
    }

    #[test]
    fn a_ring_that_panics_ends_no_clock() {
        let clock = clock();
        let (rang, heard) = mpsc::channel();
        clock.set(1, SOON, || panic!("its own words"));
        clock.set(2, LATER, move || {
            let _ = rang.send("the other");
            None
        });
        assert_eq!(
            all(&heard),
            ["the other"],
            "a ring that panicked ended the clock, and a timer due after it never rang"
        );
    }
}
