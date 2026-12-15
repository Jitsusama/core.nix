//! What the heartbeat's thread keeps beside the status, held as out
//! on the guard's state for as long as its keepers write there.

use super::super::super::wall_now;
use super::{Asking, Beaten, By, Out};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

/// What the heartbeat's thread keeps beside the status, held as
/// out on the guard's state from its beginning until it is let
/// go: its keepers write there, on a disk the guard watches and as
/// likely the one a step waits on. Held as out by nothing, a write
/// that didn't return left a step that went out after it with no
/// line, and no thread to name a disk.
pub(in crate::daemon) struct Kept<'a>(&'a Mutex<Beaten>, &'a Path);

impl Beaten {
    /// Begins what the heartbeat's thread keeps in `state`, or
    /// nothing while the step is out: out on the state too, this
    /// thread made no second beat to name the disk that holds the
    /// step. Begun with the status held, so no step goes out
    /// between the look and the first write. The step is looked
    /// for once: one that goes out as the keepers keep finds them
    /// writing still, and says so as it goes.
    pub(in crate::daemon) fn keeps<'a>(
        beaten: &'a Mutex<Beaten>,
        state: &'a Path,
    ) -> Option<Kept<'a>> {
        let mut held = beaten.lock().unwrap_or_else(PoisonError::into_inner);
        if held.waits() {
            return None;
        }
        let out = Out::asked(state, wall_now(), By::Heartbeat).of(Asking::Write);
        held.out.push(out);
        Some(Kept(beaten, state))
    }
}

impl Drop for Kept<'_> {
    fn drop(&mut self) {
        let mut beaten = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let out = beaten.returned(self.1, By::Heartbeat);
        if let Some(back) = out.and_then(|out| out.back(wall_now())) {
            say!("{back}");
        }
    }
}
