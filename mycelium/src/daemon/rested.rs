//! How long a kind's records rest once built, before a watch may
//! have them built anew: in proportion to the processor time its
//! builds take.
//!
//! A kind built once each [`BETWEEN_SENDS`] costs its node whatever
//! its builds take, each second, and a build takes longer the more
//! the realm holds: a node of 334 sessions built its carries in 17 ms
//! and its networks in 15 ms, each about once a second, and its
//! watches' builds were a fifth of the processor time it took. A
//! kind that rests [`RESTS`] times what its builds take costs one
//! part in [`RESTS`] of a core however much the realm holds, until
//! its rest reaches [`RESTS_AT_MOST`], past which the cost grows and
//! what a viewer is shown grows no older.
//!
//! What a build takes is its thread's processor time, not the time
//! that passed: a core's share is what the rest bounds, and a build
//! a busy machine kept waiting cost the node no more for the wait.
//! It is the build as it fell, with whatever its daemon made in it
//! for the kinds built beside it: the kind built first at a moment
//! is charged a making the others are handed, and the middle of
//! three builds passes over one such build in three and no more.

use std::time::Duration;

use rustix::time::{ClockId, clock_gettime};

use super::BETWEEN_SENDS;

/// How many times the processor time a kind's builds take it rests
/// before it is built anew.
pub const RESTS: u32 = 1_500;

/// The longest a kind rests, however long its builds take. A watch
/// then waits a window at the most for the moment the kinds are built
/// at, so a change is built five seconds after it was made at the
/// most: what a viewer looks at is no older.
pub const RESTS_AT_MOST: Duration = Duration::from_secs(4);

/// The processor time this thread has taken so far, as its kernel's
/// clock of it says: what a build took is the difference of two.
#[must_use]
pub fn spent() -> Duration {
    let spent = clock_gettime(ClockId::ThreadCPUTime);
    let seconds = u64::try_from(spent.tv_sec).unwrap_or_default();
    let nanoseconds = u32::try_from(spent.tv_nsec).unwrap_or_default();
    Duration::new(seconds, nanoseconds)
}

/// The processor time a kind's latest builds took, the oldest first:
/// the three its rest is counted from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Took([Option<Duration>; 3]);

impl Took {
    /// These, once one more build took `took`: the oldest is let go.
    #[must_use]
    pub const fn with(self, took: Duration) -> Self {
        let [_, middle, newest] = self.0;
        Self([middle, newest, Some(took)])
    }

    /// How long the kind rests after its newest build: [`RESTS`]
    /// times what the middle one of its last three took, so that one
    /// build held up, or one that found little to do, moves nothing;
    /// no less than [`BETWEEN_SENDS`], which it rests until three are
    /// known, and no more than [`RESTS_AT_MOST`].
    #[must_use]
    pub fn rests(self) -> Duration {
        let [Some(oldest), Some(middle), Some(newest)] = self.0 else {
            return BETWEEN_SENDS;
        };
        let mut took = [oldest, middle, newest];
        took.sort_unstable();
        let rests = took[1].saturating_mul(RESTS);
        rests.clamp(BETWEEN_SENDS, RESTS_AT_MOST)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What three builds that took so many microseconds each rest
    /// their kind for, the oldest first.
    fn rests_after(microseconds: [u64; 3]) -> Duration {
        let took = microseconds.map(Duration::from_micros);
        let all = took.into_iter().fold(Took::default(), Took::with);
        all.rests()
    }

    // A kind whose builds take a tenth of a millisecond costs a
    // ten-thousandth of a core built once a second, and is left at
    // that pace; one whose builds take two milliseconds would cost
    // two thousandths, and rests until its builds cost one part in
    // RESTS of a core.
    #[test]
    fn a_kind_rests_as_many_times_what_its_builds_take_and_a_window_at_the_least() {
        assert_eq!(
            rests_after([100, 100, 100]),
            BETWEEN_SENDS,
            "a kind built in a tenth of a millisecond rests a window, as every kind did"
        );
        assert_eq!(
            rests_after([2_000, 2_000, 2_000]),
            Duration::from_secs(3),
            "and one built in 2 ms rests 1,500 times that"
        );
    }

    // What a viewer looks at is never older than the longest rest,
    // whatever a build costs: past it the cost grows, not the wait.
    #[test]
    fn no_kind_rests_longer_than_the_longest_rest() {
        assert_eq!(rests_after([40_000, 40_000, 40_000]), RESTS_AT_MOST);
    }

    // One build a busy machine held up says nothing of what the kind
    // costs, and neither does one that found nothing to do.
    #[test]
    fn a_rest_is_counted_from_the_middle_of_a_kinds_last_three_builds() {
        assert_eq!(
            rests_after([2_000, 900_000, 1_000]),
            Duration::from_secs(3),
            "the slowest and the quickest of the three are passed over"
        );
        let two = Took::default()
            .with(Duration::from_millis(40))
            .with(Duration::from_millis(40));
        assert_eq!(
            two.rests(),
            BETWEEN_SENDS,
            "and a kind built twice rests a window, three builds not yet known"
        );
        let fourth = [40, 40, 1, 1].map(Duration::from_millis);
        let fourth = fourth.into_iter().fold(Took::default(), Took::with);
        assert_eq!(
            fourth.rests(),
            Duration::from_millis(1_500),
            "a fourth build lets the first go: of 40 ms, 1 ms and 1 ms the middle is 1 ms, \
             where the first three would rest it the longest"
        );
    }
}
