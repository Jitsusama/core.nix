//! How long a carry's hands sleep between two looks at what a wait
//! is for.
//!
//! A carry waits by looking: for its sessions' done files, for the
//! other machine to say it holds them, for the sessions here to end
//! and for each start to run there. Most of these are so within
//! moments, so a wait's first look comes soon and each after it twice
//! as late, until they come [`super::LOOK_EVERY`] apart. A wait that
//! is over soon is found over within tens of milliseconds, and one
//! that runs long looks as often as it did at that steady pace, but
//! for the few looks it begins with.

use std::thread;
use std::time::Duration;

/// How long a wait sleeps before its first look.
const FIRST: Duration = Duration::from_millis(50);

/// What ended a look's sleep.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Woke {
    /// A done file or a refusal landed in the handover.
    Landed,
    /// Its own time came.
    Slept,
    /// The watch on the handover was laid only now.
    Laid,
}

/// What ended each look's sleep on this thread since this was last
/// asked, in order.
#[cfg(test)]
pub(super) fn woke() -> Vec<Woke> {
    todo!("the looks keep what ended each")
}

/// How long the next look of the wait in hand is slept for.
#[derive(Debug)]
pub(super) struct Looks(Duration);

impl Default for Looks {
    fn default() -> Self {
        Self(FIRST)
    }
}

impl Looks {
    /// Sleeps until the wait's next look and says for how long: the
    /// look after it comes twice as late, and none later than
    /// [`super::LOOK_EVERY`].
    pub(super) fn sleep(&mut self) -> Duration {
        let slept = self.0;
        self.0 = (slept * 2).min(super::LOOK_EVERY);
        thread::sleep(slept);
        slept
    }

    /// Begins close again, as the carry goes on to wait for something
    /// else.
    pub(super) fn anew(&mut self) {
        *self = Self::default();
    }
}
