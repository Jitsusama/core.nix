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
/// does, so the two can't disagree and spin, and a step of a pass asks
/// it as it ends ([`Beat::owed`]), so a pass at work vouches for the
/// pass before no longer than the loop would.
pub(super) fn until_beat(said: Duration, worked: Duration) -> Duration {
    if worked < FAILING {
        HEARTBEAT.saturating_sub(said)
    } else {
        HEARTBEAT
    }
}

/// How long until the loop says `last` again, the status it last wrote
/// with when that was last said and when a pass last worked, as of
/// `now`: a whole heartbeat where no status is written yet.
pub(super) fn until_next<T>(last: Option<&(T, Instant, Instant)>, now: Instant) -> Duration {
    last.map_or(HEARTBEAT, |(_, said, worked)| {
        until_beat(
            now.saturating_duration_since(*said),
            now.saturating_duration_since(*worked),
        )
    })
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
    /// When the pass that wrote it worked, which `FAILING` is counted
    /// from: the end of its clearing for a pass before this one, the
    /// write for this pass's own.
    pub(super) worked: Instant,
    /// Whether the journal has been told this pass's beats have ended.
    told: bool,
}

impl Beat {
    /// `status` as a pass wrote it to `path` at `at`, which is a pass
    /// that worked then.
    pub(super) fn written(path: PathBuf, status: &status::Status, at: Instant) -> Self {
        Self {
            path,
            status: status.clone(),
            at,
            worked: at,
            told: false,
        }
    }

    /// A pass that failed said the status when `beat` last did, so the
    /// loop counts its next beat from then and not from its own last.
    pub(super) fn handed_back<T>(beat: Option<&Self>, kept: &mut Option<(T, Instant, Instant)>) {
        if let (Some(beat), Some((_, said, _))) = (beat, kept) {
            *said = (*said).max(beat.at);
        }
    }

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
            worked: *worked,
            told: false,
        };
        beat.say(now);
        Some(beat)
    }

    /// Whether the status is said again at `at`: a heartbeat after it
    /// was last said, while the pass that wrote it worked within
    /// `FAILING` ([`until_beat`]).
    pub(super) fn owed(&self, at: Instant) -> bool {
        let said = at.saturating_duration_since(self.at);
        let worked = at.saturating_duration_since(self.worked);
        until_beat(said, worked).is_zero()
    }

    /// The step `name` of the pass ended at `at`: says the status again
    /// where that is owed, and tells the journal where it no longer is.
    pub(super) fn step(&mut self, name: &str, at: Instant) {
        if self.owed(at) {
            self.say(at);
        } else if let Some(line) = self.lapsed(name, at) {
            eprintln!("{line}");
        }
    }

    /// The journal's line, once a pass, as its first step ends past
    /// `FAILING` from the pass that worked: from there the pass says
    /// no status, so a reader takes a pass at work for a watch that
    /// stopped, and the unit it points at had nothing saying why.
    pub(super) fn lapsed(&mut self, name: &str, at: Instant) -> Option<String> {
        let since = at.saturating_duration_since(self.worked);
        if self.told || since < FAILING {
            return None;
        }
        self.told = true;
        Some(format!(
            "a pass is at work, its {name} step just ended, but no pass has worked for {} \
             minutes, so the status isn't said again until one writes it and the watch \
             reads as stopped meanwhile",
            since.as_secs() / 60
        ))
    }

    /// Says the status again, stamped by the wall's clock, as of `at`.
    pub(super) fn say(&mut self, at: Instant) {
        said_again(&self.path, &mut self.status, time::now());
        self.at = at;
    }
}
