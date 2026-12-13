//! When a pass gives way to the guard's other work. A guard's passes
//! run one after another, and its step does nothing else while one
//! goes: on 13 December an upkeep on a healthy disk rested 1142 of its
//! 1252 seconds, and for each of them a pass for another disk grown
//! short of room, or the thaw of a writer whose disk had room again,
//! would have waited on it. So a pass looks before each thing it takes
//! and at each look of a rest, and once it finds either it rests no
//! more and ends before the next thing.

use crate::band::{Band, Space, Thresholds};
use crate::writers::Frozen;
use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Another filesystem the guard watches, as it was when a pass began.
/// Passes run one after another, and on 14 November two on the system
/// disk took 11 minutes each while a cargo build image beside it filled to
/// its last 16 KiB, unmeasured until they ended.
pub struct Elsewhere {
    pub path: PathBuf,
    pub thresholds: Thresholds,
    pub band: Band,
    /// Whether a writer the guard froze for it stands frozen, which
    /// only a step's end thaws.
    pub frozen: bool,
}

/// The filesystems of `watched`, each by where it's mounted, its bands
/// and the band it last measured in, as a pass beside them gives way to
/// them: with whether one of `frozen` stands frozen for it.
pub fn beside(
    watched: impl IntoIterator<Item = (PathBuf, Thresholds, Band)>,
    frozen: &[Frozen],
) -> Vec<Elsewhere> {
    watched
        .into_iter()
        .map(|(path, thresholds, band)| Elsewhere {
            frozen: frozen.iter().any(|frozen| frozen.path == path),
            path,
            thresholds,
            band,
        })
        .collect()
}

/// What a pass gives way to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// A filesystem grown shorter of room than it was as the pass
    /// began and than the pass's own, whose pass comes first.
    Short(PathBuf),
    /// A filesystem nearly full as the pass began and no longer, whose
    /// frozen writer the step's end thaws.
    Thaw(PathBuf),
}

impl Way {
    /// The line a pass says as it gives way.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Way::Short(path) => format!(
                "{} grew short of room, so this pass gives way to it",
                path.display()
            ),
            Way::Thaw(path) => format!(
                "{} has room again for the writer frozen there, so this pass gives way to \
                 its thaw",
                path.display()
            ),
        }
    }
}

/// How often a pass that asks before each thing it takes measures the
/// other filesystems: a pass can take thousands of small things.
const LOOK_ELSEWHERE: Duration = Duration::from_secs(5);

type Measure = Box<dyn Fn(&Path) -> io::Result<Space>>;

/// What one pass gives way to, looked for from wherever the pass can
/// wait: found once, it stands for the rest of the pass.
pub struct GivingWay {
    /// The band the pass runs in.
    band: Band,
    elsewhere: Vec<Elsewhere>,
    measure: Measure,
    /// When `elsewhere` was last measured.
    looked: Cell<Option<Instant>>,
    way: RefCell<Option<Way>>,
}

impl GivingWay {
    /// For a pass in `band` beside the filesystems of `elsewhere`.
    #[must_use]
    pub fn new(band: Band, elsewhere: Vec<Elsewhere>) -> Self {
        GivingWay {
            band,
            elsewhere,
            measure: Box::new(crate::sys::space),
            looked: Cell::new(None),
            way: RefCell::new(None),
        }
    }

    /// Has `measure` read a filesystem's space in place of the disks.
    #[must_use]
    pub fn measured_by(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }

    /// What the pass gives way to, each filesystem measured now: for a
    /// rest, which looks once a second.
    pub fn looks(&self) -> Option<Way> {
        if self.way.borrow().is_none() {
            self.looked.set(Some(Instant::now()));
            let found = self.elsewhere.iter().find_map(|other| self.way_to(other));
            *self.way.borrow_mut() = found;
        }
        self.way.borrow().clone()
    }

    /// What the pass gives way to, measured at most every
    /// [`LOOK_ELSEWHERE`]: for the ask before each thing it takes.
    pub fn glances(&self) -> Option<Way> {
        let lately = self
            .looked
            .get()
            .is_some_and(|at| at.elapsed() < LOOK_ELSEWHERE);
        if lately {
            return self.way.borrow().clone();
        }
        self.looks()
    }

    /// Why the pass gives way to `other`, as it measures now. One that
    /// can't be measured is given no way: a pass ended for a disk
    /// nobody can read answers nothing.
    fn way_to(&self, other: &Elsewhere) -> Option<Way> {
        let space = (self.measure)(&other.path).ok()?;
        let now = other.thresholds.band(&space, other.band);
        if now > other.band && now > self.band {
            return Some(Way::Short(other.path.clone()));
        }
        // Only one nearly full as the pass began: the step before tried
        // the thaw of a writer whose disk had room then, and a pass
        // that gave way to it again would end at every step it failed.
        // Nor for a pass that can't wait itself: a thaw is no pass.
        let thaws = self.band < Band::NearlyFull
            && other.frozen
            && other.band >= Band::NearlyFull
            && now < Band::NearlyFull;
        thaws.then(|| Way::Thaw(other.path.clone()))
    }
}
