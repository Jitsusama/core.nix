//! When a window's watch that ended is opened again, and when no more.
//!
//! A socket is on the disk a moment before its window answers on it, and
//! a window that starts again answers a moment after it hung up, so a
//! watch that can't be opened, or ends, is opened again: a few times at
//! once, each wait twice the last, then every two seconds, and no more
//! once half a minute has gone with no answer.
//!
//! The half minute is counted from when the window last answered a
//! watch or, where that watch stood on, from when it ended: a window
//! nobody touches says nothing for as long as he leaves it, and is tried
//! again all the same once its watch ends.

use std::time::{Duration, Instant};

/// The first wait before a watch is opened again, doubled at each try.
const FIRST: Duration = Duration::from_millis(10);

/// The longest wait between two tries.
const LONGEST: Duration = Duration::from_secs(2);

/// How long a window is tried with no answer before it's given up.
pub const PATIENCE: Duration = Duration::from_secs(30);

/// How long a watch stood before its end is taken as a window that was
/// answering, and tried afresh, rather than one hanging up on each watch.
const STOOD: Duration = Duration::from_secs(2);

/// The tries of one following.
#[derive(Debug)]
pub struct Tries {
    /// The wait before the next.
    wait: Duration,
    /// Since when the window has been tried with no answer.
    silent_since: Instant,
    /// Whether the watch that is open has answered.
    answered: bool,
}

impl Tries {
    /// A following begun at `now`.
    #[must_use]
    pub fn begun(now: Instant) -> Self {
        Self {
            wait: FIRST,
            silent_since: now,
            answered: false,
        }
    }

    /// Its watch answered.
    pub fn answered(&mut self) {
        self.answered = true;
    }

    /// Its watch, opened at `opened`, ended at `now`: how long to wait
    /// before the next is opened, or none once it's given up.
    pub fn ended(&mut self, opened: Instant, now: Instant) -> Option<Duration> {
        // A watch that answered was a window answering until now, however
        // long ago it last had anything to say.
        if std::mem::take(&mut self.answered) {
            self.silent_since = now;
        }
        if now.saturating_duration_since(self.silent_since) >= PATIENCE {
            return None;
        }
        if now.saturating_duration_since(opened) >= STOOD {
            self.wait = FIRST;
        }
        let wait = self.wait;
        self.wait = (wait * 2).min(LONGEST);
        Some(wait)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_wait_is_twice_the_last_up_to_two_seconds() {
        let began = Instant::now();
        let mut tries = Tries::begun(began);

        let waits: Vec<u128> = (0..10)
            .filter_map(|_| tries.ended(began, began))
            .map(|wait| wait.as_millis())
            .collect();

        assert_eq!(waits, [10, 20, 40, 80, 160, 320, 640, 1280, 2000, 2000]);
    }

    #[test]
    fn a_watch_that_stood_is_tried_afresh() {
        let began = Instant::now();
        let mut tries = Tries::begun(began);
        for _ in 0..5 {
            tries.ended(began, began);
        }

        let wait = tries.ended(began, began + Duration::from_secs(3));

        assert_eq!(wait, Some(FIRST));
    }

    #[test]
    fn a_window_that_answers_nothing_for_half_a_minute_is_given_up() {
        let began = Instant::now();
        let mut tries = Tries::begun(began);
        let nearly = began + Duration::from_secs(29);
        assert_eq!(tries.ended(nearly, nearly), Some(FIRST));

        let at_last = began + Duration::from_secs(30);

        assert_eq!(tries.ended(at_last, at_last), None);
    }

    #[test]
    fn a_window_long_quiet_whose_watch_ends_is_tried_again() {
        let began = Instant::now();
        let mut tries = Tries::begun(began);
        tries.answered();

        // It says nothing more, as a window nobody touches does, and five
        // minutes on its watch ends.
        let ended = began + Duration::from_secs(300);
        let wait = tries.ended(began, ended);

        assert_eq!(wait, Some(FIRST), "a window that was answering is given up");
        let half_a_minute_on = ended + PATIENCE;
        assert_eq!(
            tries.ended(half_a_minute_on, half_a_minute_on),
            None,
            "half a minute with no answer since is tried on"
        );
    }
}
