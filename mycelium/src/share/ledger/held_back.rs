//! The ledgers a process changed and has yet to write, and how long
//! each may stand so.
//!
//! Two changes come once a file for each worker a hypha is given to:
//! what the worker says it holds, and the copy it was sent. Each is
//! kept as read at once and written later ([`Held::keep_soon`],
//! [`Held::keep_sent_soon`]). What a worker holds is what a share
//! waiting in a process of its own reads the file for, so a ledger
//! holding one back stands unwritten [`UNWRITTEN_FOR`] at the most.
//! A copy sent is read by the process that sent it alone, and tells
//! only a worker's late word of that copy from the worker's own
//! writing, so a ledger holding back nothing else may stand
//! [`SENT_UNWRITTEN_FOR`]: the copy sent goes out in whatever line
//! is written of its ledger first, and costs a line of its own only
//! where nothing else of that ledger moved meanwhile. On a node in
//! use two fifths of the lines its journal took said a copy sent and
//! nothing more.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::stamp::Stamp;
use super::{Held, Ledger, read_before, tried_later};

/// How many changes a ledger holds back to be made again
/// ([`Held::keep_soon`]) before the next is written with them all;
/// one more where that write fails, and none past it.
pub(super) const HELD_BACK_MOST: usize = 1024;

/// How long a ledger changed by what a worker says it holds may stay
/// unwritten ([`Held::keep_soon`]).
pub(super) const UNWRITTEN_FOR: Duration = Duration::from_millis(250);

/// How long a ledger changed only by the copies a worker was sent may
/// stay unwritten ([`Held::keep_sent_soon`]): a process that dies
/// loses that much of them, and a worker's late word of a copy so
/// lost, where this machine's file changed since, is kept beside
/// this machine's copy and laid over nothing.
pub(super) const SENT_UNWRITTEN_FOR: Duration = Duration::from_secs(10);

/// The ledgers this process changed and has yet to write
/// ([`Held::keep_soon`]), by path: how it stands, the ledger, which
/// is the one kept as read, and what makes again each change it
/// holds that its file doesn't, up to one past [`HELD_BACK_MOST`].
static UNWRITTEN: LazyLock<Mutex<Unwritten>> = LazyLock::new(Mutex::default);

/// Each ledger held back unwritten, by its path.
pub(super) type Unwritten = HashMap<PathBuf, (Stood, Arc<Ledger>, Vec<Again>)>;

/// A change kept soon ([`Held::keep_soon`]): what makes it again in
/// a ledger given it.
pub(super) type Again = Arc<dyn Fn(&mut Ledger) + Send + Sync>;

/// The ledgers held back unwritten, whatever a holder that panicked
/// left: each entry is put whole.
pub(super) fn unwritten() -> MutexGuard<'static, Unwritten> {
    UNWRITTEN.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
thread_local! {
    /// How long a test has its own thread leave a ledger unwritten
    /// ([`unwritten_for_here`]).
    static UNWRITTEN_FOR_HERE: std::cell::Cell<Option<Duration>> =
        const { std::cell::Cell::new(None) };
}

/// Has the thread that calls it leave a ledger unwritten for `wait`
/// and no longer, so a test of that wait ends in a moment. One
/// holding back only copies sent stands as long as ever.
#[cfg(test)]
pub(crate) fn unwritten_for_here(wait: Duration) {
    UNWRITTEN_FOR_HERE.set(Some(wait));
}

/// How long this thread leaves a ledger unwritten: [`UNWRITTEN_FOR`].
#[cfg(not(test))]
pub(super) const fn unwritten_for() -> Duration {
    UNWRITTEN_FOR
}

/// How long this thread leaves a ledger unwritten: [`UNWRITTEN_FOR`],
/// but what a test asked of its own thread.
#[cfg(test)]
pub(super) fn unwritten_for() -> Duration {
    UNWRITTEN_FOR_HERE.get().unwrap_or(UNWRITTEN_FOR)
}

/// How a ledger held back stands unwritten: since when, and whether
/// every change it holds back is a copy sent, which may stand
/// longer than a worker's word may.
#[derive(Clone, Copy)]
pub(super) struct Stood {
    since: Instant,
    sent_alone: bool,
}

impl Stood {
    /// One held back from `since`, by a change that is a copy `sent`
    /// or is not.
    fn from(since: Instant, sent: bool) -> Self {
        Self {
            since,
            sent_alone: sent,
        }
    }

    /// One counted from `since`, a moment to come where its write
    /// failed ([`tried_later`]), and tried again a worker's word's
    /// wait after it, whatever it holds back.
    pub(super) fn tried_from(since: Instant) -> Self {
        Self::from(since, false)
    }

    /// This one holding back one change more, a copy `sent` or not:
    /// it stands as a copy sent does only while each is one.
    const fn with(self, sent: bool) -> Self {
        Self {
            sent_alone: self.sent_alone && sent,
            ..self
        }
    }

    /// How long it may stand unwritten.
    fn wait(self) -> Duration {
        if self.sent_alone {
            SENT_UNWRITTEN_FOR
        } else {
            unwritten_for()
        }
    }

    /// Since when it stands.
    pub(super) const fn since(self) -> Instant {
        self.since
    }

    /// When it is due to be written.
    pub(super) fn due_at(self) -> Instant {
        self.since + self.wait()
    }

    /// Whether it has stood as long as it may.
    pub(super) fn is_due(self) -> bool {
        self.since.elapsed() >= self.wait()
    }
}

impl Held {
    /// Keeps the ledger as [`Self::keep_soon`] does, for a change
    /// made only of a copy a worker was sent: where nothing else is
    /// held back of the ledger it may stand unwritten
    /// [`SENT_UNWRITTEN_FOR`], and it is written with the first
    /// other change, kept now or soon.
    ///
    /// # Errors
    ///
    /// As [`Self::keep_soon`].
    pub fn keep_sent_soon(
        &self,
        again: impl Fn(&mut Ledger) + Send + Sync + 'static,
    ) -> io::Result<()> {
        self.held_back(Arc::new(again), true)
    }

    /// Holds a change back to be written soon ([`Self::keep_soon`]),
    /// which `again` makes again: a copy `sent`, or a worker's word.
    pub(super) fn held_back(&self, again: Again, sent: bool) -> io::Result<()> {
        if self.stopped()? {
            return Ok(());
        }
        let held_back = unwritten()
            .get(&self.path)
            .map(|(stood, _, held)| (*stood, held.len()));
        let Ok(metadata) = fs::metadata(&self.path) else {
            return self.keep_anew();
        };
        // Judged with this change among those held back: a worker's
        // word finds a ledger that stood longer than its own wait,
        // holding copies sent, due at once.
        let due = held_back
            .is_some_and(|(stood, held)| stood.with(sent).is_due() || held == HELD_BACK_MOST);
        if due {
            let Err(error) = self.keep_anew() else {
                return Ok(());
            };
            said!(
                "{} isn't written yet, and is tried again: {error}",
                self.path.display()
            );
            tried_later(&self.path);
        }
        let ledger = Arc::new(self.ledger.clone());
        read_before().insert(
            self.path.clone(),
            (Stamp::of(&metadata), Arc::clone(&ledger)),
        );
        let mut held_back = unwritten();
        let (stood, kept, changes) = held_back.entry(self.path.clone()).or_insert_with(|| {
            (
                Stood::from(Instant::now(), sent),
                Arc::clone(&ledger),
                Vec::new(),
            )
        });
        *stood = stood.with(sent);
        *kept = ledger;
        // One past the most is held only of a write that failed
        // at the most, and tells a change after it that the write
        // was tried: none past it is held.
        if changes.len() <= HELD_BACK_MOST {
            changes.push(again);
        }
        Ok(())
    }
}
