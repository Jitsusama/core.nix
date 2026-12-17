//! The account's guard saying a disk past its bound into the count the
//! agents' harness keeps of a machine's pains (`pain.rs`): at the step
//! that first reads a disk past healthy, and not again until a step has
//! read that disk healthy and clear of filling by the bands' margin.

use super::Guard;
use crate::band::{Space, Thresholds};
use crate::config::Config;
use crate::journal::Line;
use crate::pain::{Pain, Past, Read, Starts};
use std::path::Path;

/// What a guard told to say its pain says it by, and of which disks
/// it has.
pub(super) struct Pained {
    pain: Pain,
    past: Past,
}

impl Pained {
    /// What a guard of `config` says its pain by, with what the guard
    /// before kept in `state`; none where its config names no script,
    /// which keeps and says nothing.
    pub(super) fn by(config: &Config, state: &Path) -> Option<Pained> {
        let by = config.pain.clone()?;
        Some(Pained {
            pain: Pain::by(by),
            past: Past::kept_in(state),
        })
    }
}

impl Guard {
    /// Has `starts` start the thread of each saying of a pain in place
    /// of the guard's own: what a case hands a guard to wait for a
    /// saying it made, or to prove what it does where no thread starts.
    pub fn pain_started_by(&mut self, starts: Starts) {
        if let Some(pained) = &mut self.pained {
            pained.pain.started_by(starts);
        }
    }

    /// Says the guard's pain once where a disk this step `measured`
    /// left healthy, on the bands just read and before any pass, which
    /// may run for minutes, and journals that it spoke, at `now` in
    /// wall seconds. Nothing of it is the step's to fail for. Where
    /// the script is no file no disk is kept as past its bound, so the
    /// first step to find one says what is past its bound by then.
    pub(super) fn says_pain(&mut self, measured: &[(u64, Space, Thresholds)], now: f64) {
        let Some(Pained { pain, past }) = &mut self.pained else {
            return;
        };
        let watched = &self.watched;
        let reads = measured.iter().filter_map(|(device, space, thresholds)| {
            let watched = watched.get(device)?;
            Some(Read {
                path: &watched.path,
                band: watched.band,
                clear: space.free >= thresholds.filling.saturating_add(thresholds.margin),
            })
        });
        let Some((path, band)) = past.read(reads, || pain.can_say()) else {
            return;
        };
        if !pain.say() {
            return;
        }
        let line = Line::Pain {
            at: now,
            band,
            path,
        };
        if let Err(error) = self.journal.write(&line) {
            say!("disk-guard: journalling a pain said: {error}");
        }
    }
}
