//! How long a kind's records rest once built, before a watch may
//! have them built anew: in proportion to the processor time its
//! builds take.

use std::time::Duration;

/// How many times the processor time a kind's builds take it rests
/// before it is built anew.
pub const RESTS: u32 = 1_500;

/// The longest a kind rests, however long its builds take.
pub const RESTS_AT_MOST: Duration = Duration::from_secs(5);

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

    /// How long the kind rests after its newest build.
    #[must_use]
    pub fn rests(self) -> Duration {
        todo!("a kind's rest, of what {self:?} took")
    }
}

#[cfg(test)]
mod tests {
    use super::super::BETWEEN_SENDS;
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
        let fourth = [40, 40, 40, 2].map(Duration::from_millis);
        let fourth = fourth.into_iter().fold(Took::default(), Took::with);
        assert_eq!(
            fourth.rests(),
            RESTS_AT_MOST,
            "a fourth build lets the first go, and the middle of the last three stands"
        );
    }
}
