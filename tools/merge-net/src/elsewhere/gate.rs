//! What a round wider than its count builds and names here at once.
//!
//! Where the plan sends every test of a kind, a round runs its own
//! count and as many more as other machines take at once
//! (`Plan::wide`): a test waiting on another machine costs this one
//! nothing. A run no machine took is built here after all, and on a day
//! none takes any, every run of the wider round would be. So such a
//! round makes a `Round` of its own count as it begins, and each of its
//! threads is held by it (`held_by`): no more of the round's tests are
//! built here at once than that count, and no more of their derivations
//! named at once ahead of a sending, whatever its width. A day without
//! other machines is then a slower round and not a machine building
//! past what it was told it holds.
//!
//! The count is the round's from its beginning to its end: nothing
//! read later, a plan gone or changed, widens or narrows it. A thread
//! no wide round holds, a search's, a quick look's beside a round or a
//! settling run's, waits for nothing here, as before there was a gate.

use std::cell::{Cell, RefCell};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long a thread waits for a place before it asks again whether its
/// run is still wanted.
const ASKS_EVERY: Duration = Duration::from_secs(5);

/// One count of things going at once.
#[derive(Debug)]
struct Gate {
    going: Mutex<usize>,
    freed: Condvar,
}

/// What one wide round holds its threads to.
#[derive(Debug)]
pub struct Round {
    /// The most built here at once, and the most named at once.
    most: usize,
    built: Gate,
    named: Gate,
}

/// One place at a round's gate, until it is dropped.
#[derive(Debug)]
pub struct Place {
    round: Arc<Round>,
    named: bool,
}

/// That a run stopped being wanted while it waited for a place.
#[derive(Debug, PartialEq, Eq)]
pub struct Unwanted;

thread_local! {
    /// The round this thread's builds are held by, where one is.
    static HELD_BY: RefCell<Option<Arc<Round>>> = const { RefCell::new(None) };
    /// How long this thread has waited for places since it was last
    /// asked (`waited`).
    static WAITED: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

impl Round {
    /// A round that builds, and names, `most` at once: one at least.
    pub fn of(most: usize) -> Arc<Self> {
        let gate = || Gate {
            going: Mutex::new(0),
            freed: Condvar::new(),
        };
        Arc::new(Self {
            most: most.max(1),
            built: gate(),
            named: gate(),
        })
    }

    fn gate(&self, named: bool) -> &Gate {
        if named { &self.named } else { &self.built }
    }

    /// Wait until fewer than the round's most go, and take a place:
    /// none where `unwanted` said, between two waits, that the run is
    /// wanted no longer.
    fn enter(
        self: &Arc<Self>,
        named: bool,
        asks_every: Duration,
        unwanted: &dyn Fn() -> bool,
    ) -> Result<Place, Unwanted> {
        let gate = self.gate(named);
        loop {
            {
                let mut going = gate.going.lock().unwrap_or_else(PoisonError::into_inner);
                if *going >= self.most {
                    // Woken by a place freed or by the time: either way
                    // the count is read again under its lock.
                    going = gate
                        .freed
                        .wait_timeout(going, asks_every)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0;
                }
                if *going < self.most {
                    *going += 1;
                    return Ok(Place {
                        round: Arc::clone(self),
                        named,
                    });
                }
            }
            // Asked with the count's lock let go: the asking reads files.
            if unwanted() {
                return Err(Unwanted);
            }
        }
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let gate = self.round.gate(self.named);
        let mut going = gate.going.lock().unwrap_or_else(PoisonError::into_inner);
        *going = going.saturating_sub(1);
        drop(going);
        gate.freed.notify_all();
    }
}

/// Hold this thread's builds and namings by `round` from here on. A
/// round says it on each thread it begins, which ends with the round.
pub fn held_by(round: &Arc<Round>) {
    HELD_BY.with(|held| *held.borrow_mut() = Some(Arc::clone(round)));
}

/// A place for one thing of this thread's, a naming where `named` and
/// a build where not: none where no round holds the thread, which then
/// waits for nothing.
fn place(named: bool, unwanted: &dyn Fn() -> bool) -> Result<Option<Place>, Unwanted> {
    let Some(round) = HELD_BY.with(|held| held.borrow().clone()) else {
        return Ok(None);
    };
    let began = Instant::now();
    let entered = round.enter(named, ASKS_EVERY, unwanted);
    WAITED.with(|waited| waited.set(waited.get() + began.elapsed()));
    entered.map(Some)
}

/// A place to build here, kept until what is given is dropped, or that
/// `unwanted` said the run is wanted no longer while it waited.
pub fn built(unwanted: &dyn Fn() -> bool) -> Result<Option<Place>, Unwanted> {
    place(false, unwanted)
}

/// A place to name a derivation here, as `built` gives one to build.
pub fn named(unwanted: &dyn Fn() -> bool) -> Result<Option<Place>, Unwanted> {
    place(true, unwanted)
}

/// How long this thread has waited for places since it was last asked:
/// time a run stood still, which is none of how long its test takes.
pub fn waited() -> Duration {
    WAITED.with(|waited| waited.replace(Duration::ZERO))
}

#[cfg(test)]
mod tests;
