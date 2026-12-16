//! The runs a machine holds for placing on others, as the file its
//! placer keeps says them and as another machine's node reads them.
//!
//! A stand-in: what its cases ask for stands as `todo!()`, so each is
//! red until the code is laid.

use serde::{Deserialize, Serialize};

use super::Sources;

/// The file's name, in the folder a door keeps its queue's record in.
pub(super) const FILE: &str = "unplaced.json";

/// How many seconds behind the node's clock the file's time may be
/// and still be said: an hour.
pub const SAID_WITHIN: i64 = 3600;

/// How many seconds ahead of the node's clock the file's time may be
/// and still be said: two minutes.
pub const AHEAD_MOST: i64 = 120;

/// The runs a machine holds for placing on others: those it has sent
/// to no door yet that a machine more would take, as its placer
/// counts them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unplaced {
    /// When its placer said it, as an RFC 3339 time.
    pub said_at: String,
    /// How many runs it holds so.
    pub runs: u32,
    /// The cores of those runs, each as its placer counts it at a
    /// door, summed.
    pub cores: u32,
    /// How long the one that has waited longest has waited, in
    /// seconds.
    pub longest_seconds: u64,
}

impl Unplaced {
    /// What the file beside the queue's record `sources` look for
    /// says as of `now`, or none.
    pub(super) fn read(sources: &Sources, now: jiff::Timestamp) -> Option<Self> {
        let queue = sources.found_queue.as_deref()?;
        todo!("read {FILE} beside {} as of {now}", queue.display())
    }
}

/// What another node said its machine holds unplaced, or none where
/// the word is in no shape known here.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Unplaced>, D::Error> {
    let said = crate::heard::misread::word("unplaced", said)?;
    todo!("read {said} as runs unplaced")
}
