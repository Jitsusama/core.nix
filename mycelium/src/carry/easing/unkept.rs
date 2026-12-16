//! How a node keeps the line of a look, and how often its log is
//! told that one wasn't kept: once in ten minutes, since a folder
//! that can't be written fails each look alike, a machine told to
//! empty gives a line each look, and a log told each time holds
//! little else.

use std::path::Path;
use std::time::{Duration, Instant};

use jiff::Timestamp;
use serde_json::Value;

use super::{DAY_HOLDS, keep};

/// How long after the log is told that a line wasn't kept before
/// it is told so again. A line that isn't kept meanwhile is
/// counted for the next told, and why it wasn't is said of none
/// but the line that is told.
const BETWEEN: Duration = Duration::from_secs(600);

/// When a node's log was last told that a line of its looks wasn't
/// kept, and how many weren't kept since and went untold. It is
/// kept in the node's memory, so a node started again tells the
/// first anew.
#[derive(Debug, Default)]
pub struct Unkept {
    told: Option<Instant>,
    untold: u64,
}

impl Unkept {
    /// Keeps `line`, said `now`, in `folder` ([`keep`]), telling the
    /// log where it can't what [`Self::told`] gives of it.
    pub async fn keep(&mut self, folder: &Path, now: Timestamp, line: Value) {
        let folder = folder.to_owned();
        let kept = tokio::task::spawn_blocking(move || keep(&folder, now, &line, DAY_HOLDS))
            .await
            .map_err(|error| error.to_string())
            .and_then(|kept| kept.map_err(|error| error.to_string()));
        let told = kept
            .err()
            .and_then(|error| self.told(&error, Instant::now()));
        if let Some(told) = told {
            said!("{told}");
        }
    }

    /// What the log is told of `error`, why a line wasn't kept
    /// `at` a time, with how many went untold since it was last
    /// told of one; or nothing sooner than [`BETWEEN`] after that,
    /// the line counted as untold.
    pub(super) fn told(&mut self, error: &str, at: Instant) -> Option<String> {
        if (self.told).is_some_and(|told| at.duration_since(told) < BETWEEN) {
            self.untold += 1;
            return None;
        }
        self.told = Some(at);
        let untold = match std::mem::take(&mut self.untold) {
            0 => String::new(),
            untold => format!(
                "; lines that weren't kept since the log was last told of one, and went untold: \
                 {untold}"
            ),
        };
        Some(format!(
            "what this machine would do to ease itself isn't kept: {error}{untold}"
        ))
    }
}
