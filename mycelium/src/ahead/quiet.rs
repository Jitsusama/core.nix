//! How the looks of a pass are paced, and when a pass whose parts
//! stand still is given up: the sum a road's wait goes by, with no
//! clock of its own, so its cases sleep for nothing.
//!
//! A look that found the parts further on begins the count of
//! stillness anew and is followed soon, since a small pass ends in
//! well under a second. A look that found them where they were is
//! followed twice as late, up to [`EVERY`], and the pass is given up
//! once such looks have slept the whole of its quiet bound between
//! them: bytes still crossing never give it up, however long they
//! take.

use std::time::Duration;

/// How long a wait sleeps before a look that follows one which moved.
const FIRST: Duration = Duration::from_millis(50);

/// The longest a wait sleeps before any look.
pub const EVERY: Duration = Duration::from_secs(1);

/// How long the next look is slept for, and for how long the looks
/// since the last that moved have slept.
#[derive(Debug)]
pub struct Quiet {
    /// How long the next look is slept for.
    next: Duration,
    /// For how long the parts have stood still.
    still: Duration,
    /// For how long they may.
    most: Duration,
}

impl Quiet {
    /// A pass whose parts may stand still for `most`.
    #[must_use]
    pub const fn of(most: Duration) -> Self {
        Self {
            next: FIRST,
            still: Duration::ZERO,
            most,
        }
    }

    /// How long to sleep before the next look, told whether the last
    /// found the parts further on than the one before: nothing once
    /// they have stood still for as long as they may.
    pub fn sleeps(&mut self, moved: bool) -> Option<Duration> {
        if moved {
            (self.next, self.still) = (FIRST, Duration::ZERO);
        } else if self.still >= self.most {
            return None;
        }
        let slept = self
            .next
            .min(self.most.saturating_sub(self.still).max(FIRST));
        self.still += slept;
        self.next = (slept * 2).min(EVERY);
        Some(slept)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{EVERY, FIRST, Quiet};

    /// Each sleep of `looks` looks that found nothing further on.
    fn still(quiet: &mut Quiet, looks: usize) -> Vec<Option<Duration>> {
        (0..looks).map(|_| quiet.sleeps(false)).collect()
    }

    #[test]
    fn looks_that_find_nothing_further_on_come_twice_as_late_up_to_a_second() {
        let mut quiet = Quiet::of(Duration::from_secs(120));

        let slept = still(&mut quiet, 7);

        let millis = |ms| Some(Duration::from_millis(ms));
        assert_eq!(
            slept,
            [
                millis(50),
                millis(100),
                millis(200),
                millis(400),
                millis(800),
                Some(EVERY),
                Some(EVERY)
            ],
            "looks at parts that stand still aren't spaced out to a second and no further"
        );
    }

    // The bound is of stillness, so the looks between them sleep
    // exactly that long and the next is none.
    #[test]
    fn parts_that_stood_still_their_whole_bound_are_given_up_and_no_sooner() {
        let mut quiet = Quiet::of(Duration::from_millis(400));

        let slept = still(&mut quiet, 5);

        let millis = |ms| Some(Duration::from_millis(ms));
        assert_eq!(
            slept,
            [millis(50), millis(100), millis(200), millis(50), None],
            "a pass is given up before its parts stood still for 400 ms, or waited on past it"
        );
    }

    // Gigabytes take minutes: a pass whose bytes still cross is
    // never given up, and is looked at soon again.
    #[test]
    fn a_look_that_found_the_parts_further_on_begins_the_stillness_anew() {
        let mut quiet = Quiet::of(Duration::from_millis(150));
        let _ = still(&mut quiet, 2);

        let after_moving = quiet.sleeps(true);
        let then = still(&mut quiet, 2);

        assert_eq!(
            after_moving,
            Some(FIRST),
            "a look that moved isn't followed soon, or gives the pass up"
        );
        let millis = |ms| Some(Duration::from_millis(ms));
        assert_eq!(
            then,
            [millis(100), None],
            "the stillness before a look that moved counts toward the bound, or the sleep \
             after it doesn't"
        );
    }
}
