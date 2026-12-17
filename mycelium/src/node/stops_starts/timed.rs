//! How long an armed node's start or stop of a machine took, step
//! by step. A stand-in the cases that ask it are built over: it
//! times nothing yet.

use std::time::Duration;

use jiff::Timestamp;
use tokio::time::Instant;

use crate::facts;
use crate::timings::Record;

/// For how long after its asking a machine started is watched for
/// a room that lacks nothing.
pub(super) const READY_WITHIN: Duration = Duration::from_secs(20 * 60);

/// For how long after it was ready a machine started is watched
/// for its first work.
pub(super) const TAKEN_WITHIN: Duration = Duration::from_secs(10 * 60);

/// Where a start being timed stands once the node has read what it
/// holds of its machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stands {
    /// Its machine is watched still.
    Watched,
    /// Its line is whole: it reached each step it had to.
    Whole,
    /// Its line ends at the step named, which it never reached.
    Short(&'static str),
}

/// A start being timed.
#[derive(Debug)]
pub(super) struct Timed;

impl Timed {
    /// A start asked at `now` of a machine the node held `before`
    /// as its record stood then.
    pub(super) fn asked(before: Option<&facts::Machine>, now: Instant) -> Self {
        let _ = (before, now);
        todo!("no start is timed yet")
    }

    /// Keeps that its provider's call returned at `now`.
    pub(super) fn provider(&mut self, now: Instant) {
        let _ = now;
        todo!("no start is timed yet")
    }

    /// Takes what the node holds of the machine, `one`, at `now`,
    /// `said` being the time its record is weighed against, and
    /// answers where the start stands then.
    pub(super) fn hears(
        &mut self,
        one: Option<&facts::Machine>,
        (now, said): (Instant, Timestamp),
    ) -> Stands {
        let _ = (one, now, said);
        todo!("no start is timed yet")
    }

    /// The line of this start of `machine`, asked by `from`'s node,
    /// as it ended at `at`, `failed` the step it never reached.
    pub(super) fn record(
        self,
        (machine, from): (&str, &str),
        failed: Option<&str>,
        at: Timestamp,
    ) -> Record {
        let _ = (machine, from, failed, at);
        todo!("no start is timed yet")
    }
}
