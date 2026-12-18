//! The ledgers a process changed and has yet to write, and how long
//! each may stand so.
//!
//! Two changes come once a file for each worker a hypha is given to:
//! what the worker says it holds, and the copy it was sent. Each is
//! kept as read at once and written later ([`Held::keep_soon`]).
//! What a worker holds is what a share waiting in a process of its
//! own reads the file for, and the copy sent is all that tells a
//! worker's late word of that copy from the worker's own writing,
//! which a process that dies before writing it loses: so a ledger
//! holding either back stands unwritten [`UNWRITTEN_FOR`] at the
//! most. A copy sent that stands alone takes a line of the journal
//! to itself by that, one line in twenty-eight on a node in use,
//! too few for a longer wait to be worth what dies with a node.
//! One word is kept at once, with all held back before it: the
//! one that leaves a worker holding the last file of a hypha just
//! given it, which a share waits on (the exchange's `caught_up`).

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

/// How long a ledger changed only by what a worker was sent or says
/// it holds may stay unwritten ([`Held::keep_soon`]): a process that
/// dies loses that much of them.
pub(super) const UNWRITTEN_FOR: Duration = Duration::from_millis(250);

/// The ledgers this process changed and has yet to write
/// ([`Held::keep_soon`]), by path: since when, the ledger, which is
/// the one kept as read, and what makes again each change it holds
/// that its file doesn't, up to one past [`HELD_BACK_MOST`].
static UNWRITTEN: LazyLock<Mutex<Unwritten>> = LazyLock::new(Mutex::default);

/// Each ledger held back unwritten, by its path.
pub(super) type Unwritten = HashMap<PathBuf, (Instant, Arc<Ledger>, Vec<Again>)>;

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
/// and no longer, so a test of that wait ends in a moment.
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

impl Held {
    /// Holds a change back to be written soon ([`Self::keep_soon`]),
    /// which `again` makes again.
    pub(super) fn held_back(&self, again: Again) -> io::Result<()> {
        if self.stopped()? {
            return Ok(());
        }
        let held_back = (unwritten().get(&self.path)).map(|(since, _, held)| (*since, held.len()));
        let Ok(metadata) = fs::metadata(&self.path) else {
            return self.keep_anew();
        };
        let due = held_back.is_some_and(|(since, held)| {
            since.elapsed() >= unwritten_for() || held == HELD_BACK_MOST
        });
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
        let (_, kept, changes) = held_back
            .entry(self.path.clone())
            .or_insert_with(|| (Instant::now(), Arc::clone(&ledger), Vec::new()));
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
