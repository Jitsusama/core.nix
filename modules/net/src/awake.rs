//! How long a source's stamp has stood unchanged, counted in time this
//! machine was awake. eero's daemon and the switch's reader pace their
//! reads on the clock that stops while the machine sleeps, so after a
//! night's suspend their last stamp is hours old by the wall clock, yet
//! each writes again within its own pace. Judged by the wall clock, net
//! would call both stopped for minutes after every wake; judged by how
//! long the stamp has stood while awake, as net's own clock counts it, a
//! live daemon never looks stopped and one that stopped writing does.

use std::time::Instant;

/// The last stamp seen, how old it was then, and when net saw it.
#[derive(Debug, Default)]
pub struct Stamp {
    seen: Option<Seen>,
}

#[derive(Debug)]
struct Seen {
    stamp: u64,
    old: u64,
    at: Instant,
}

impl Stamp {
    /// How long `stamp` has stood at `now`, in seconds, with `awake` this
    /// moment on the clock that stops in a suspend. A stamp first seen is
    /// as old as the wall clock says, as it is when net starts, with no
    /// sleep since a record in a runtime folder was written. A stamp seen
    /// to change was written since the last look, so it's taken as new,
    /// whatever time the source put in it, since a reader stamps a round
    /// when it begins, not when it writes. One already seen ages only while
    /// the machine is awake.
    pub fn age(&mut self, stamp: Option<u64>, now: u64, awake: Instant) -> Option<u64> {
        let stamp = stamp?;
        match &self.seen {
            Some(seen) if seen.stamp == stamp => {
                Some(seen.old + awake.saturating_duration_since(seen.at).as_secs())
            }
            earlier => {
                let old = if earlier.is_some() {
                    0
                } else {
                    now.saturating_sub(stamp)
                };
                self.seen = Some(Seen {
                    stamp,
                    old,
                    at: awake,
                });
                Some(old)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::Stamp;

    const WRITTEN: u64 = 1_800_000_000;

    #[test]
    fn a_stamp_first_seen_is_as_old_as_the_wall_clock_says() {
        let mut stamp = Stamp::default();
        assert_eq!(
            stamp.age(Some(WRITTEN), WRITTEN + 90, Instant::now()),
            Some(90),
            "a record found at net's start wasn't aged by the wall clock"
        );
    }

    #[test]
    fn a_stamp_ages_only_while_the_machine_is_awake() {
        let mut stamp = Stamp::default();
        let looked = Instant::now();
        stamp.age(Some(WRITTEN), WRITTEN + 10, looked);
        // Eight hours asleep move the wall clock, not the awake one, which
        // has gone on 60 s since the look before the suspend.
        let woke = looked + Duration::from_secs(60);
        assert_eq!(
            stamp.age(Some(WRITTEN), WRITTEN + 8 * 3600, woke),
            Some(70),
            "a night's sleep aged a stamp its daemon hadn't yet had the time to renew"
        );
    }

    #[test]
    fn a_stamp_that_changed_is_new_whatever_time_it_says() {
        let mut stamp = Stamp::default();
        let looked = Instant::now();
        stamp.age(Some(WRITTEN), WRITTEN, looked);
        // A slow round, stamped as it began four minutes ago, written now.
        let later = looked + Duration::from_secs(300);
        assert_eq!(
            stamp.age(Some(WRITTEN + 60), WRITTEN + 300, later),
            Some(0),
            "a round written slowly was taken as already old"
        );
        assert_eq!(
            stamp.age(
                Some(WRITTEN + 60),
                WRITTEN + 400,
                later + Duration::from_secs(100)
            ),
            Some(100),
            "a stamp left standing didn't age"
        );
    }

    #[test]
    fn no_stamp_has_no_age() {
        let mut stamp = Stamp::default();
        assert_eq!(
            stamp.age(None, WRITTEN, Instant::now()),
            None,
            "a record with no stamp was given an age"
        );
    }
}
