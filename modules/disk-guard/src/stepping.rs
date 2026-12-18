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
//! step a disk reads nearer than that or falls a hundredth of the disk
//! in fifteen seconds: a disk falling slower takes over two minutes
//! from there to its band, and is stepped every five seconds for the
//! last tenth of the way. It never waits longer than fifteen. The
//! machine's guard doesn't ease.
//!
//! The room is of free bytes alone. A Btrfs disk short of room for
//! its metadata is critically full whatever is free (`band.rs`), and
//! nothing a status says tells how near that is: an eased guard reads
//! it up to ten seconds later than it did, and steps every five from
//! then.
//!
//! What else goes by a guard's looks keeps the five seconds it was
//! reasoned from. A call's end settles over looks five seconds apart
//! (`calls.rs`), so a guard doesn't ease while a writers' hold stands.
//! The charger's going is doubted only just after a look on it
//! (`moments.rs`), so a guard doesn't ease after a step that itself
//! took as long as a step's wait, and two looks are never further
//! apart than they were.

use crate::band::{Band, Thresholds};
use crate::config::{Bands, Config, Scope};
use crate::daemon::Status;
use crate::units::Size;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How often a guard steps unless it eases.
pub const STEP_EVERY: Duration = Duration::from_secs(5);

/// How often an eased guard steps, and the longest a guard waits
/// between two steps.
pub const EASED_EVERY: Duration = Duration::from_secs(15);

/// How far clear of its first band a disk reads for its guard to
/// ease, as a share of the disk in percent.
const CLEAR_PERCENT: f64 = 10.0;

/// How much less free than the read before a disk reads, over an
/// eased wait, for its guard to ease no longer, as a share of the
/// disk in percent: a third of it over a wait a third as long.
const FALL_PERCENT: f64 = 1.0;

/// What says how long a guard waits after a step.
pub trait Waits {
    /// How long to wait after a step, given the status it left: none
    /// where the step failed, or left a disk it watches unread.
    fn after(&mut self, stepped: Option<&Status>) -> Duration;
}

/// A guard that waits as long after every step.
impl Waits for Duration {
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
    /// How long it has run, as often as it is asked.
    clock: Box<dyn FnMut() -> Duration>,
    /// How long it last said to wait, and when that wait ends by its
    /// clock: none before the first step.
    said: Option<(Duration, Duration)>,
}

impl Eases {
    /// The guard `config` is for, whose disks are judged by its
    /// bands: an account's eases, the machine's never.
    #[must_use]
    pub fn of(config: &Config) -> Self {
        let began = Instant::now();
        Eases {
            bands: (config.scope == Scope::User).then(|| config.bands.clone()),
            free: BTreeMap::new(),
            clock: Box::new(move || began.elapsed()),
            said: None,
        }
    }

    /// The same guard told how long it has run by `clock`, in place of
    /// the machine's own: what a case hands one to say how long each
    /// step took.
    #[must_use]
    pub fn timed_by(mut self, clock: impl FnMut() -> Duration + 'static) -> Self {
        self.clock = Box::new(clock);
        self
    }
}

impl Waits for Eases {
    /// Fifteen seconds where the step read every disk healthy, under
    /// no writers' hold, a tenth of the disk or more clear of its
    /// first band and not fallen as fast as a hundredth of the disk
    /// in fifteen seconds since the step before, and itself took
    /// under five; five otherwise, as after a step that failed, one
    /// that watches no disk or couldn't measure one, and the first to
    /// read a disk, which has no read before to fall from.
    fn after(&mut self, stepped: Option<&Status>) -> Duration {
        let now = (self.clock)();
        let before = std::mem::take(&mut self.free);
        let said = self.said.take();
        let wait = self.bands.as_ref().zip(stepped).zip(said).map_or(
            STEP_EVERY,
            |((bands, status), (waited, ended))| {
                let mut eased =
                    now.saturating_sub(ended) < STEP_EVERY && !status.filesystems.is_empty();
                for disk in &status.filesystems {
                    let share = |percent: f64| Size::Percent(percent).of(disk.size);
                    let clear = Thresholds::new(bands, disk.size)
                        .filling
                        .saturating_add(share(CLEAR_PERCENT));
                    // As fast over the wait before as a hundredth
                    // of the disk over an eased one.
                    let fell = |was: &u64| {
                        u128::from(was.saturating_sub(disk.free)) * EASED_EVERY.as_millis()
                            >= u128::from(share(FALL_PERCENT)) * waited.as_millis()
                    };
                    let steady = before.get(&disk.path).is_some_and(|was| !fell(was));
                    eased &= disk.band == Band::Healthy
                        && disk.unmeasured.is_none()
                        && !disk.held
                        && disk.free >= clear
                        && steady;
                }
                if eased { EASED_EVERY } else { STEP_EVERY }
            },
        );
        // A step that failed leaves none, so the first after it has
        // no read before to fall from.
        for disk in stepped.into_iter().flat_map(|status| &status.filesystems) {
            self.free.insert(disk.path.clone(), disk.free);
        }
        self.said = Some((wait, now.saturating_add(wait)));
        wait
    }
}
