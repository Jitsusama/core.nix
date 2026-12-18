//! Which files' bytes wait at the pace while a carry's bytes cross.
//!
//! Every link of a node sends its files on the one allowance
//! ([`crate::link::share_pace`]), each asking as its file comes up,
//! so the bytes of a session carried to a worker shared it with
//! whatever else the node was sending: as a session moved off a
//! paced machine waited on its log and its scratch, the same two
//! files were crossing to another machine of the person's that only
//! keeps them, and each piece sent there was time the session's
//! waited. A session started where it was carried waits on its
//! quest's handover and on nothing else, and a worker is sent a
//! carry's files only where the carry goes to it. So the bytes of a
//! handover's file that go to a worker go first: a file's bytes on
//! any other link of the node wait while such bytes are due to go or
//! went a moment ago. A link waits on none of its own.
//!
//! They aren't kept waiting for good. A carry of many gigabytes, or
//! carries one after another, would hold every document a worker
//! asks for behind them. One byte that yields goes for every
//! [`CARRIED_TO_ONE`] of a carry's, so a small file waits on a few
//! kilobytes of a carry, and a copy as large as the carry takes a
//! sixteenth of the pace beside it.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use crate::share::exchange::{HANDOVER, Say};

/// How long after a carry's bytes went the files that yield still
/// wait on it. Its next piece is asked for by the machine it goes
/// to, a trip there and back after the last, and a link that took
/// each such gap for the carry's end would send a piece into it.
const QUIET_AFTER: Duration = Duration::from_secs(2);

/// How many bytes of carries go for each byte that yields to them.
const CARRIED_TO_ONE: u64 = 15;

/// How often a file that waits on a carry's bytes looks again.
const LOOKS_EVERY: Duration = Duration::from_millis(250);

/// The carries' bytes that the files a node's other links send at
/// its pace yield to.
#[derive(Default)]
pub(in crate::link) struct Yields {
    state: Mutex<State>,
}

/// What is kept of the carries' bytes, behind its lock.
#[derive(Default)]
struct State {
    /// When the bytes of a carry last asked of the pace go, by the
    /// machine they go to.
    going: BTreeMap<String, Instant>,
    /// How many bytes of carries were counted since a file that
    /// yields to them last went.
    gone: u64,
}

impl Yields {
    /// What is kept, as a link that panicked left it: each change is
    /// one number or one entry, so it is whole.
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Counts `bytes` of a carry's file that go to `to` at `at`.
    pub(in crate::link) fn carried(&self, to: &str, bytes: u64, at: Instant) {
        let mut state = self.state();
        state.gone = state.gone.saturating_add(bytes);
        let going = state.going.entry(to.to_owned()).or_insert(at);
        *going = (*going).max(at);
    }

    /// How long `bytes` of a file wait before the link to `to` looks
    /// again, and none once it may ask the pace of them: where they
    /// are a carry's own, as `carried` says, where no other link's
    /// carry is crossing, or where the carries have had their share
    /// since a file that yields last went.
    pub(in crate::link) fn waits(&self, to: &str, bytes: u64, carried: bool) -> Option<Duration> {
        if carried {
            return None;
        }
        let now = Instant::now();
        let mut state = self.state();
        state.going.retain(|_, goes| now < *goes + QUIET_AFTER);
        let until = (state.going.iter())
            .filter(|(machine, _)| machine.as_str() != to)
            .map(|(_, goes)| *goes + QUIET_AFTER)
            .max();
        let Some(until) = until else {
            if state.going.is_empty() {
                state.gone = 0;
            }
            return None;
        };
        if state.gone >= CARRIED_TO_ONE.saturating_mul(bytes) {
            state.gone = 0;
            return None;
        }
        Some(LOOKS_EVERY.min(until.saturating_duration_since(now)))
    }
}

/// Whether `say` carries bytes of a file of a quest's handover, which
/// a carry leaves for the machine it goes to ([`HANDOVER`]).
pub(in crate::link) fn of_a_handover(say: &Say) -> bool {
    let (Say::Piece { file, .. } | Say::File { file, .. }) = say else {
        return false;
    };
    file.strip_prefix("scratch/")
        .and_then(|path| path.strip_prefix(HANDOVER))
        .is_some_and(|rest| rest.starts_with('/'))
}
