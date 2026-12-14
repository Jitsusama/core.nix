//! What the status says of who writes: the one that writes most, and
//! that they are unread.

use super::status::Writing;
use super::{Guard, WRITING_WINDOW};

/// Who writes as unread, as the status file says it for as long as
/// the outage lasts: since when, in wall seconds, why a sample failed
/// as the journal last said, and whether this guard freezes writers,
/// so that none is frozen at a step that can't read them.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Unread {
    pub since: f64,
    pub why: String,
    pub freezes: bool,
}

impl Guard {
    /// The one process that writes most of what is written at `now`.
    pub(super) fn writing(&self, now: f64) -> Option<Writing> {
        let writer = self.writers.dominant(WRITING_WINDOW, now)?;
        Some(Writing {
            name: writer.name,
            pid: writer.pid,
            rate: writer.rate,
        })
    }

    /// Who writes as unread, where an outage of the samples lasts.
    pub(super) fn unread_writers(&self) -> Option<Unread> {
        let (since, why) = self.writers_unread.unread()?;
        Some(Unread {
            since,
            why: why.to_owned(),
            freezes: self.freeze.is_some(),
        })
    }
}
