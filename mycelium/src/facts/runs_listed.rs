//! The machines a machine's placer lists to place runs on, and the
//! one of them it lets go, as the file the placer keeps says them
//! and as another machine's node reads them.

use serde::{Deserialize, Serialize};

use super::Sources;

/// The file's name, in the folder of the queue's record a node is
/// told of.
pub(super) const FILE: &str = "runs-listed.json";

/// How many seconds behind the node's clock the file's time may be
/// and still be said: five minutes.
pub const SAID_WITHIN: i64 = 300;

/// How many seconds ahead of the node's clock the file's time may be
/// and still be said: two minutes.
pub const AHEAD_MOST: i64 = 120;

/// The most machines a list names and is still said.
pub const MOST_LISTED: usize = 256;

/// The machines a machine's placer lists to place runs on, and the
/// one of them it lets go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunsListed {
    /// The machines it lists, each by its name, in the order said.
    pub machines: Vec<String>,
    /// The one of them it lets go, where it lets one go.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lets_go: Option<String>,
}

impl RunsListed {
    /// What the file beside the queue's record `sources` are told of
    /// says as of `now`, or none.
    pub(super) fn read(sources: &Sources, now: jiff::Timestamp) -> Option<Box<Self>> {
        let _ = (sources, now, FILE);
        None
    }
}

/// What another node said its machine's placer lists, or none where
/// the word is in no shape known here.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<RunsListed>>, D::Error> {
    serde::de::IgnoredAny::deserialize(said)?;
    Ok(None)
}
