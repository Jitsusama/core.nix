//! How a node keeps the line of a look, and what its log is told
//! where one can't be kept.

use std::path::Path;
use std::time::Instant;

use jiff::Timestamp;
use serde_json::Value;

use super::{DAY_HOLDS, keep};

/// What a node's log was told of the lines of its looks that
/// weren't kept.
#[derive(Debug, Default)]
pub struct Unkept;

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

    /// What the log is told of `error`, why a line wasn't kept at
    /// `_at`.
    pub(super) fn told(&mut self, error: &str, _at: Instant) -> Option<String> {
        let _ = self;
        Some(format!(
            "what this machine would do to ease itself isn't kept: {error}"
        ))
    }
}
