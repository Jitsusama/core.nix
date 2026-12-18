//! What every link of a node may send of files: an allowance earned
//! at a rate, and what a send owes of it.

use std::time::Duration;

/// The most an allowance holds unspent: what a second earns, so a link
/// quiet for an hour can't send a minute's worth at once.
const MOST_HELD: Duration = Duration::from_secs(1);

/// A minute, in milliseconds, which rates are said per.
const MINUTE_MS: u128 = 60_000;

/// What every link may send of files: earned at a rate, held up to what a
/// second earns, and spent as each send is counted, owing what it spends
/// past it, so the send after waits until the debt is paid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allowance {
    per_minute: u64,
    held: i128,
    filled_at: Duration,
}

impl Allowance {
    /// An allowance of `per_minute`, empty at `now`.
    #[must_use]
    pub fn new(per_minute: u64, now: Duration) -> Self {
        Self {
            per_minute: per_minute.max(1),
            held: 0,
            filled_at: now,
        }
    }

    /// How long a send of `bytes` at `now` waits before it goes. It is
    /// counted at once, so a send asked after it waits behind it.
    pub fn take(&mut self, bytes: u64, now: Duration) -> Duration {
        self.fill(now);
        let owed = if self.held >= 0 {
            Duration::ZERO
        } else {
            self.time_for(self.held.unsigned_abs())
        };
        self.held -= i128::from(bytes);
        owed
    }

    /// Earns at `per_minute` from `now` on. What it owes stands and is
    /// paid off at the new rate, so a rate lowered lets go of nothing
    /// sent at the one before, and one put right is waited on no
    /// longer than its bytes take at it.
    pub(in crate::link) fn repaced(&mut self, per_minute: u64, now: Duration) {
        self.fill(now);
        // Time that earned nothing at the rate before earns nothing at
        // this one either: a fill leaves its mark where it earned none.
        self.filled_at = self.filled_at.max(now);
        self.per_minute = per_minute.max(1);
        self.held = self.held.min(self.most());
    }

    /// The most it holds unspent: what [`MOST_HELD`] earns, a byte at
    /// least.
    fn most(&self) -> i128 {
        let most = u128::from(self.per_minute) * MOST_HELD.as_millis() / MINUTE_MS;
        i128::try_from(most).unwrap_or(i128::MAX).max(1)
    }

    /// Grows what it holds by what the time since it last grew earned.
    fn fill(&mut self, now: Duration) {
        let elapsed = now.saturating_sub(self.filled_at).as_millis();
        let earned = u128::from(self.per_minute) * elapsed / MINUTE_MS;
        if earned > 0 {
            let earned = i128::try_from(earned).unwrap_or(i128::MAX);
            self.held = self.held.saturating_add(earned).min(self.most());
            self.filled_at = now;
        }
    }

    /// How long the rate takes to earn `bytes`, to the millisecond above.
    fn time_for(&self, bytes: u128) -> Duration {
        let ms = bytes
            .saturating_mul(MINUTE_MS)
            .div_ceil(u128::from(self.per_minute));
        Duration::from_millis(u64::try_from(ms).unwrap_or(u64::MAX))
    }
}
