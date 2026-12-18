//! How long a guard waits between one step and the next. A step
//! measures each disk and decides by it, and a guard steps every five
//! seconds so that a disk filling fast is answered within them. On a
//! disk far from its first band nothing a step reads calls for an
//! answer that soon, and an account's guard, which runs in every
//! session of its person's all day, spent a third of a processor
//! minute an hour stepping so (19.4 s of processor an hour on one
//! laptop, 18 December 2026). So an account's guard eases to a step
//! every fifteen seconds while every disk it watches reads a tenth of
//! the disk or more clear of its first band, and is back at five the
//! step a disk reads nearer than that or reads a hundredth of the disk
//! less free than the read before: a disk falling slower takes over
//! two minutes from there to its band, and is stepped every five
//! seconds for the last tenth of the way. It never waits longer than
//! fifteen. The machine's guard doesn't ease.

use crate::band::{Band, Thresholds};
use crate::config::Bands;
use crate::daemon::Status;
use crate::units::Size;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

/// How often a guard steps unless it eases.
pub const STEP_EVERY: Duration = Duration::from_secs(5);

/// How often an eased guard steps, and the longest a guard waits
/// between two steps.
pub const EASED_EVERY: Duration = Duration::from_secs(15);

/// How far clear of its first band a disk reads for its guard to
/// ease, as a share of the disk in percent.
const CLEAR_PERCENT: f64 = 10.0;

/// How much less free than the read before a disk reads for its guard
/// to ease no longer, as a share of the disk in percent.
const FALL_PERCENT: f64 = 1.0;

/// What says how long a guard waits after a step.
pub trait Paces {
    /// How long to wait after a step, given the status it left, or
    /// none where the step failed.
    fn after(&mut self, stepped: Option<&Status>) -> Duration;
}

/// A guard that waits as long after every step.
impl Paces for Duration {
    fn after(&mut self, _stepped: Option<&Status>) -> Duration {
        *self
    }
}

/// A guard that eases while every disk it watches is far from its
/// first band, as the module says, or one that never does.
pub struct Eases {
    /// The bands its disks are judged by: none for one that never
    /// eases.
    bands: Option<Bands>,
    /// What each disk read free at the step before, by its path.
    free: BTreeMap<PathBuf, u64>,
}

impl Eases {
    /// A guard whose disks are judged by `bands`, which eases only
    /// where `eases` says so: an account's does, the machine's never.
    #[must_use]
    pub fn when(eases: bool, bands: &Bands) -> Self {
        Eases {
            bands: eases.then(|| bands.clone()),
            free: BTreeMap::new(),
        }
    }
}

impl Paces for Eases {
    /// Fifteen seconds where the step read every disk healthy, a tenth
    /// of the disk or more clear of its first band and less than a
    /// hundredth of the disk down on the step before, with no pass
    /// running; five otherwise, as after a step that failed, one that
    /// watches no disk or couldn't measure one, and the first to read
    /// a disk, which has no read before to fall from.
    fn after(&mut self, stepped: Option<&Status>) -> Duration {
        let before = std::mem::take(&mut self.free);
        let (Some(status), Some(bands)) = (stepped, &self.bands) else {
            return STEP_EVERY;
        };
        let mut eased = status.passing.is_none() && !status.filesystems.is_empty();
        for disk in &status.filesystems {
            let share = |percent: f64| Size::Percent(percent).of(disk.size);
            let clear = Thresholds::new(bands, disk.size)
                .filling
                .saturating_add(share(CLEAR_PERCENT));
            let steady = before
                .get(&disk.path)
                .is_some_and(|was| was.saturating_sub(disk.free) < share(FALL_PERCENT));
            eased &= disk.band == Band::Healthy
                && disk.unmeasured.is_none()
                && disk.free >= clear
                && steady;
            self.free.insert(disk.path.clone(), disk.free);
        }
        if eased { EASED_EVERY } else { STEP_EVERY }
    }
}
