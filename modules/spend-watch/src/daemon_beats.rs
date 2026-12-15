//! The heartbeat: the status last written, said again under a new
//! stamp, so a reader can tell a watch that stopped from one that is
//! quiet or at work. The daemon's loop says it between passes and a
//! pass says it as it begins and as its steps end; both ask here when
//! the next is owed.

use super::{FAILING, HEARTBEAT};
use crate::config::Config;
use crate::status;
use crate::time;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Writes `status` to `path` again under the heartbeat `now`.
pub(super) fn said_again(path: &Path, status: &mut status::Status, now: f64) {
    status.heartbeat = now;
    let text = serde_json::to_string(&*status).unwrap_or_default();
    if let Err(error) = status::write_atomic(path, &text) {
        eprintln!("{error}");
    }
}

/// How long until the status is said again: a heartbeat after it was
/// last `said`, while a pass `worked` within `FAILING`; past that none
/// is owed, and this answers a whole heartbeat, never nothing left. The
/// loop asks this both to say the status again and to sleep until it
/// does, so the two can't disagree and spin.
pub(super) fn until_beat(said: Duration, worked: Duration) -> Duration {
    if worked < FAILING {
        HEARTBEAT.saturating_sub(said)
    } else {
        HEARTBEAT
    }
}

/// The status last written, where and when, for a pass to say again
/// while it works: a pass wrote no status until it ended, so one of
/// much over a minute read as a watch that stopped to a reader that
/// gives it two minutes of silence.
pub(super) struct Beat {
    pub(super) path: PathBuf,
    pub(super) status: status::Status,
    /// When it was last written or said again.
    pub(super) at: Instant,
}

impl Beat {
    /// The status `last` written, said again at once as a pass begins at
    /// `now`, whenever its last beat was: the pass's first step may be
    /// long. None where no status is written yet, where no pass has
    /// worked for `FAILING`, as between passes, or with no folder to
    /// write it in.
    pub(super) fn begun(
        config: &Config,
        last: Option<&(status::Status, Instant, Instant)>,
        now: Instant,
    ) -> Option<Self> {
        let (status, _, worked) = last?;
        if now.saturating_duration_since(*worked) >= FAILING {
            return None;
        }
        let Ok(runtime) = config.runtime() else {
            return None;
        };
        let mut beat = Self {
            path: runtime.join("status.json"),
            status: status.clone(),
            at: now,
        };
        beat.say(now);
        Some(beat)
    }

    /// Says the status again, stamped by the wall's clock, as of `at`.
    pub(super) fn say(&mut self, at: Instant) {
        said_again(&self.path, &mut self.status, time::now());
        self.at = at;
    }
}
