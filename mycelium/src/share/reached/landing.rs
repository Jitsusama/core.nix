//! How long a wait may take: what it was told, whole, or, told no
//! time, as long as files go on landing.
//!
//! A wait told no time once gave up at [`WITHIN`] whatever crossed: a
//! hypha of 8,514 files landing 58 a second was said behind at 120
//! seconds holding 7,009, each look finding more. Told none, its bound
//! is a stall's: it moves out to [`WITHIN`] past each look that finds
//! fewer files lacked than any look before it, so the wait ends behind
//! only once that long passes with none more held. It is judged by
//! the fewest lacked and not by how many are held, so a file written
//! here while it waits, lacked and then held, buys nothing.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use super::WITHIN;

/// How long a wait may take.
#[derive(Debug, Clone)]
pub struct Bound {
    /// What the wait is given where nothing lands, from where its own
    /// clock begins.
    within: Duration,
    /// How long before the wait began its bound counts from, as a
    /// share's does from before its offer.
    before: Duration,
    /// Where the bound of a wait told no time stands, in milliseconds
    /// from where it counts, shared with whoever waits on the wait;
    /// none for a wait told how long.
    stands: Option<Arc<AtomicU64>>,
    /// The fewest files a look has found lacked.
    fewest: Option<usize>,
}

/// `long` in milliseconds, the most a count holds where it is longer.
fn millis(long: Duration) -> u64 {
    u64::try_from(long.as_millis()).unwrap_or(u64::MAX)
}

impl Bound {
    /// As long as `within`, whatever lands.
    #[must_use]
    pub const fn told(within: Duration) -> Self {
        Self {
            within,
            before: Duration::ZERO,
            stands: None,
            fewest: None,
        }
    }

    /// As long as [`WITHIN`], and that long again past each look that
    /// finds fewer files lacked than any before it.
    fn untold() -> Self {
        Self {
            stands: Some(Arc::new(AtomicU64::new(millis(WITHIN)))),
            ..Self::told(WITHIN)
        }
    }

    /// What `told` asks: that many seconds whole, or, told none,
    /// [`WITHIN`], and that long again past each look that finds
    /// fewer files lacked than any before it.
    #[must_use]
    pub fn of(told: Option<u64>) -> Self {
        told.map_or_else(Self::untold, |secs| Self::told(Duration::from_secs(secs)))
    }

    /// This bound for a wait that begins `spent` into it, given what
    /// is left. The two share where the bound stands, so whoever holds
    /// this one reads how far the wait's looks have moved it.
    #[must_use]
    pub fn left_after(&self, spent: Duration) -> Self {
        Self {
            within: self.within.saturating_sub(spent),
            before: self.before.saturating_add(spent),
            stands: self.stands.clone(),
            fewest: None,
        }
    }

    /// What the wait is given where nothing lands, which its reasons
    /// other than behind are judged by.
    pub(super) const fn within(&self) -> Duration {
        self.within
    }

    /// Takes a look made `waited` into the wait that found `lacked`
    /// files lacked, and answers how far into the wait its bound
    /// stands now: told no time, [`WITHIN`] past this look where it
    /// found fewer lacked than any before it.
    pub(super) fn looked(&mut self, lacked: usize, waited: Duration) -> Duration {
        let fewer = self.fewest.is_some_and(|fewest| lacked < fewest);
        self.fewest = Some(self.fewest.map_or(lacked, |fewest| fewest.min(lacked)));
        if let Some(stands) = &self.stands
            && fewer
        {
            let until = self.before.saturating_add(waited).saturating_add(WITHIN);
            stands.fetch_max(millis(until), Ordering::Relaxed);
        }
        self.stands().saturating_sub(self.before)
    }

    /// Where the bound stands now, from where it counts.
    #[must_use]
    pub fn stands(&self) -> Duration {
        self.stands.as_ref().map_or_else(
            || self.before.saturating_add(self.within),
            |stands| Duration::from_millis(stands.load(Ordering::Relaxed)),
        )
    }

    /// How long yet whoever waits on the wait gives it, `spent` since
    /// its bound began to count: until `past` the bound as it stands
    /// now, and nothing once that is gone.
    #[must_use]
    pub fn left(&self, spent: Duration, past: Duration) -> Option<Duration> {
        let left = self.stands().saturating_add(past).saturating_sub(spent);
        (!left.is_zero()).then_some(left)
    }

    /// What `told` says of a wait whose bound began to count at
    /// `began`, waited for until `past` the bound as it stands by
    /// then, read again each time it runs out since the wait's looks
    /// may have moved it.
    ///
    /// # Errors
    ///
    /// When nothing was said by then, or nothing is left to say it.
    pub fn heard<T>(
        &self,
        told: &Receiver<T>,
        began: Instant,
        past: Duration,
    ) -> Result<T, RecvTimeoutError> {
        let waited = |left| told.recv_timeout(left);
        self.heard_by(waited, || began.elapsed(), past)
    }

    /// What [`Self::heard`] hears, by whatever waits and whatever
    /// clock: `waited` is given how long is left `past` the bound
    /// as it stands `spent` since it began to count, and again each
    /// time that runs out with more left.
    pub(super) fn heard_by<T>(
        &self,
        mut waited: impl FnMut(Duration) -> Result<T, RecvTimeoutError>,
        spent: impl Fn() -> Duration,
        past: Duration,
    ) -> Result<T, RecvTimeoutError> {
        let mut left = self.left(spent(), past).unwrap_or_default();
        loop {
            match waited(left) {
                Err(RecvTimeoutError::Timeout) => match self.left(spent(), past) {
                    Some(more) => left = more,
                    None => return Err(RecvTimeoutError::Timeout),
                },
                heard => return heard,
            }
        }
    }
}

impl From<Duration> for Bound {
    fn from(within: Duration) -> Self {
        Self::told(within)
    }
}
