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

    /// Says the status again, stamped by the wall's clock, as of `at`.
    pub(super) fn say(&mut self, at: Instant) {
        said_again(&self.path, &mut self.status, time::now());
        self.at = at;
    }
}

/// What a silence is counted from, and whether the journal has been
/// told of it. A pass at work past `FAILING` says no status, so a
/// reader takes it for a watch that stopped, and the unit it points
/// at had nothing saying why until the pass ended. No beat keeps
/// this: a pass that begins past `FAILING` holds no beat, and the one
/// a pass lays as it writes is new (round 000500). And no one pass
/// does: the loop hands it from each pass to the next until one
/// works, so the journal is told once a silence. Kept by the pass,
/// every pass that failed past `FAILING` told it again, a line a pass
/// for as long as an outage lasted (round 000503, F4, F17).
#[derive(Clone, Copy)]
pub(super) struct Lapse {
    /// What the silence is counted from: the end of the clearing of
    /// a pass that worked, or a pass's own write while it is at
    /// work. Until one has worked, the daemon's beginning or the
    /// last status a hold said: counted from nothing, no pass after
    /// a start told the journal until one had worked (F1, F15).
    worked: Instant,
    /// Which of those the count began at, for the line to say.
    from: Origin,
    /// Whether the pass at work has written its own status.
    wrote: bool,
    /// Whether the journal has been told of this silence.
    told: bool,
}

/// What a silence's count began at. The line said «no pass has
/// worked for 11 minutes» of every one, and after a start or a hold
/// none had worked for hours, or ever: the count is of the status
/// last said, and only after a pass that worked is that the pass
/// (round 000510, F3, F8, F13).
#[derive(Clone, Copy)]
enum Origin {
    /// A pass that worked: the end of its clearing, or its write.
    Pass,
    /// The daemon's beginning, no pass having worked since.
    Start,
    /// The last status a start said while it held for a newer
    /// watch's history, no pass having worked since.
    Hold,
}

impl Lapse {
    /// A silence counted from `at`, the end of a pass that worked,
    /// of which the journal isn't told.
    pub(super) const fn since(at: Instant) -> Self {
        Self {
            worked: at,
            from: Origin::Pass,
            wrote: false,
            told: false,
        }
    }

    /// The silence a start is counted from: the daemon's beginning,
    /// `began`, or where it held for a newer watch's history, when it
    /// last said so, `held`. A hold says its status each heartbeat
    /// for as long as it lasts, so counted from the beginning, the
    /// first pass after a hold of hours told the journal no status
    /// had been said for as long (round 000506, F1, F13).
    pub(super) fn after_start(began: Instant, held: Option<Instant>) -> Self {
        Self {
            from: held.map_or(Origin::Start, |_| Origin::Hold),
            ..Self::since(held.unwrap_or(began))
        }
    }

    /// What a pass that failed hands on: what it made of the silence
    /// or, had it written, what it was `lent`. Its write is no pass's
    /// that worked, so the next pass counts from the last that did
    /// and says so in the words of a pass yet to write. No step after
    /// a write can fail today; handed on as made, one that came to
    /// would have had the next pass say it wrote (round 000506, F3,
    /// F12, F15).
    pub(super) const fn failed(self, lent: Self) -> Self {
        if self.wrote { lent } else { self }
    }

    /// The pass at work wrote its own status at `at`, which ends one
    /// silence and begins the count of another: the status is said
    /// again from here, for `FAILING`. Held to once a pass, one that
    /// told before its write said nothing of the second, and the
    /// journal's last word was that a write would end it (F3, F14,
    /// F18).
    pub(super) const fn wrote(&mut self, at: Instant) {
        *self = Self {
            wrote: true,
            ..Self::since(at)
        };
    }

    /// The journal's line as the step `name` ends at `at`, once a
    /// silence: at the first step to end `FAILING` or more after
    /// what the count began at, from where no status is said. It
    /// says which it is: a pass slow after its write, or one yet to
    /// write, and then what the count began at, since after a start
    /// or a hold no pass has worked for longer than the count.
    pub(super) fn line(&mut self, name: &str, at: Instant) -> Option<String> {
        let since = at.saturating_duration_since(self.worked);
        if self.told || since < FAILING {
            return None;
        }
        self.told = true;
        let minutes = since.as_secs() / 60;
        if self.wrote {
            return Some(format!(
                "a pass is at work, its {name} step just ended, {minutes} minutes after \
                 it wrote its status, so the status isn't said again until the pass \
                 ends and the watch reads as stopped meanwhile"
            ));
        }
        let counted = match self.from {
            Origin::Pass => format!("but no pass has worked for {minutes} minutes"),
            Origin::Start => {
                format!("and none has worked in the {minutes} minutes since the watch began")
            }
            Origin::Hold => format!(
                "and none has worked in the {minutes} minutes since the watch last said \
                 it was on hold for a newer watch's history"
            ),
        };
        Some(format!(
            "a pass is at work, its {name} step just ended, {counted}, so no status is \
             said until one writes it and the watch reads as stopped meanwhile"
        ))
    }
}
