//! When a pass gives way to the guard's other work. A guard's passes
//! run one after another, and its step does nothing else while one
//! goes: on 13 December an upkeep on a healthy disk rested 1142 of its
//! 1252 seconds, and for each of them a pass for another disk grown
//! short of room, the thaw of a writer whose disk had room again, or
//! a writers' hold begun since would have waited on it. So a pass
//! looks before each thing it takes, after each batch and at each look
//! of a rest, and once it finds one of them it rests no more and ends
//! before the next thing. A settle or a command under way is the thing
//! at hand, and is finished first.

use crate::band::{Band, Space, Thresholds};
use crate::writers::Frozen;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Another filesystem the guard watches, as it was when a pass began.
/// Passes run one after another, and on 14 November two on the system
/// disk took 11 minutes each while a cargo build image beside it filled to
/// its last 16 KiB, unmeasured until they ended.
pub struct Elsewhere {
    pub path: PathBuf,
    pub thresholds: Thresholds,
    pub band: Band,
    /// Each writer the guard froze for it that stands frozen, which
    /// only a step thaws, before its passes: in the order the step
    /// thaws them.
    pub frozen: Vec<Waiting>,
    /// Whether a pass gave way to it at a step that couldn't
    /// measure it, with no step's measure of it since. None gives
    /// way to it again until a step measures it: its step runs no
    /// pass on a disk it can't measure and thaws by the band last
    /// measured, so a pass ended for it again at every step the
    /// pass alone could read it, and cleared nothing of its own.
    pub given: bool,
}

/// A writer that stands frozen for a disk, and the other disks it
/// waits on too, each by where it's mounted: a writer taken with no
/// record is thawed only once every disk it has a file open on has
/// room.
pub struct Waiting {
    pub writer: Writer,
    pub also: Vec<PathBuf>,
}

/// A frozen writer as a pass that gives way to its thaw names it: by
/// the name its process chose and the unit it runs in. The name is
/// kept as chosen, since a journal's line and a notice each say a
/// name another process chose their own way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Writer {
    pub name: String,
    pub unit: String,
}

/// The filesystems of `watched`, each by where it's mounted, its bands
/// and the band it last measured in, as a pass beside them gives way to
/// them: with each of `frozen` that stands frozen for it, in their
/// order, which waits on no other disk until one is named.
pub fn beside(
    watched: impl IntoIterator<Item = (PathBuf, Thresholds, Band)>,
    frozen: &[Frozen],
) -> Vec<Elsewhere> {
    watched
        .into_iter()
        .map(|(path, thresholds, band)| Elsewhere {
            frozen: frozen
                .iter()
                .filter(|frozen| frozen.path == path)
                .map(|frozen| Waiting {
                    writer: Writer {
                        name: frozen.name.clone(),
                        unit: frozen.unit.clone(),
                    },
                    also: Vec::new(),
                })
                .collect(),
            given: false,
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
    /// frozen `writer` the next step thaws before its passes.
    Thaw { path: PathBuf, writer: Writer },
    /// A writers' hold begun since the pass did, by the mark that
    /// stands and keeps it, or the file another holds locked.
    Mark(PathBuf),
    /// A writers' hold begun since the pass did, by the account's file
    /// that says a call is on.
    Call(PathBuf),
}

/// Which of them a pass gave way to, in a word: for a reader that
/// words it itself, as the bar does in a few words of its own, where
/// [`Way::to`] is a phrase with a path in it and, for a thaw, a name
/// its writer chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Short,
    Thaw,
    Mark,
    Call,
}

/// A way as the status says it, under two keys: `gave_way`, its
/// words, and `way`, its kind.
impl Serialize for Way {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut said = serializer.serialize_map(Some(2))?;
        said.serialize_entry("gave_way", &self.to())?;
        said.serialize_entry("way", &self.kind())?;
        said.end()
    }
}

impl Way {
    /// What it is, as the pass's line and its row in the journal name
    /// it: which disk, which writer or which file. A writer's name is
    /// quoted as a line says any name another process chose: a process
    /// names itself, and a name holding a line break wrote, in the
    /// line of a pass that gave way to its thaw, one that read as the
    /// guard's own.
    #[must_use]
    pub fn to(&self) -> String {
        self.to_with(|name| crate::quoted(Path::new(name)))
    }

    /// What it is, a writer's name said as `named` says it: a notice
    /// says a name another process chose its own way.
    pub fn to_with(&self, named: impl Fn(&str) -> String) -> String {
        match self {
            Way::Short(path) => format!("{} grown short of room", path.display()),
            Way::Thaw { path, writer } => format!(
                "the thaw of {} ({}), frozen for {}, which has room again",
                named(&writer.name),
                writer.unit,
                path.display()
            ),
            Way::Mark(file) | Way::Call(file) => {
                format!("the writers' hold {} keeps", file.display())
            }
        }
    }

    /// Which kind of thing it is.
    #[must_use]
    pub fn kind(&self) -> Kind {
        match self {
            Way::Short(_) => Kind::Short,
            Way::Thaw { .. } => Kind::Thaw,
            Way::Mark(_) => Kind::Mark,
            Way::Call(_) => Kind::Call,
        }
    }

    /// The line a pass says as it ends for it.
    #[must_use]
    pub fn said(&self) -> String {
        format!("this pass gives way to {}", self.to())
    }

    /// The line a pass that finishes says as it rests no more for it.
    #[must_use]
    pub fn hurries(&self) -> String {
        format!("this pass rests no more, for {}", self.to())
    }
}

/// How often a pass that asks before each thing it takes measures the
/// other filesystems, in seconds: a pass can take thousands of small
/// things.
const LOOK_ELSEWHERE: f64 = 5.0;

// On the pass's own thread alone, so a case's may count its asks; the
// guard's own, `filesystem::Measure`, is shared with the heartbeat's.
type Asks = Box<dyn Fn(&Path) -> io::Result<Space>>;
type Held = Box<dyn Fn() -> Option<Way>>;
type Clock = Box<dyn Fn() -> f64>;

/// What one pass gives way to, looked for at each look of a rest,
/// before each thing the pass takes and after each batch: found once,
/// it stands for the rest of the pass.
pub struct GivingWay {
    /// The band the pass runs in.
    band: Band,
    elsewhere: Vec<Elsewhere>,
    measure: Asks,
    /// The writers' hold that stands, where one does, by the file
    /// that keeps it: for a pass a hold keeps off, and none for another.
    held: Option<Held>,
    /// Monotonic seconds.
    clock: Clock,
    /// When `elsewhere` was last measured, by `clock`.
    looked: Cell<Option<f64>>,
    way: RefCell<Option<Way>>,
    /// Whether the pass finishes all the same, resting no more.
    finishes: bool,
    /// Whether a pass that finishes has said it rests no more.
    told: Cell<bool>,
}

impl GivingWay {
    /// For a pass in `band` beside the filesystems of `elsewhere`.
    #[must_use]
    pub fn new(band: Band, elsewhere: Vec<Elsewhere>) -> Self {
        let began = Instant::now();
        GivingWay {
            band,
            elsewhere,
            measure: Box::new(crate::sys::space),
            held: None,
            clock: Box::new(move || began.elapsed().as_secs_f64()),
            looked: Cell::new(None),
            way: RefCell::new(None),
            finishes: false,
            told: Cell::new(false),
        }
    }

    /// Has `measure` read a filesystem's space in place of the disks.
    #[must_use]
    pub fn measured_by(mut self, measure: Asks) -> Self {
        self.measure = measure;
        self
    }

    /// Has `clock` say the monotonic seconds in place of the machine's.
    #[must_use]
    pub fn timed_by(mut self, clock: Clock) -> Self {
        self.clock = clock;
        self
    }

    /// Gives way to a writers' hold too, which `held` names by the file
    /// that keeps it while one stands: for a pass a hold keeps from
    /// starting, which one begun since must not find still at work.
    #[must_use]
    pub fn heeding(mut self, held: Held) -> Self {
        self.held = Some(held);
        self
    }

    /// For a pass somebody asked for by name, which finishes: what it
    /// finds ends its rests and not the pass, since an ask is spent by
    /// its pass however that ends.
    #[must_use]
    pub fn finishing(mut self) -> Self {
        self.finishes = true;
        self
    }

    /// What the pass gives way to, each filesystem measured now: for a
    /// rest, which looks once a second.
    pub fn looks(&self) -> Option<Way> {
        self.finds(true)
    }

    /// What the pass gives way to, the filesystems measured at most
    /// every [`LOOK_ELSEWHERE`] seconds and a hold looked for each
    /// time, which costs a few names read: for the ask before each
    /// thing it takes.
    pub fn glances(&self) -> Option<Way> {
        let lately = self
            .looked
            .get()
            .is_some_and(|at| (self.clock)() - at < LOOK_ELSEWHERE);
        self.finds(!lately)
    }

    /// What the pass has found to give way to, looking no further.
    fn found(&self) -> Option<Way> {
        self.way.borrow().clone()
    }

    /// What the pass ends for, of what it has found, looking no
    /// further: nothing for one that finishes, which only rests no
    /// more, so a stop that cuts it isn't told as its giving way.
    pub fn ends_for(&self) -> Option<Way> {
        self.found().filter(|_| !self.finishes)
    }

    /// What a pass that asks before its next thing does: whether it
    /// ends there, and the line it says of what it found. One that
    /// finishes never ends for it, and says only once that it rests no
    /// more: a pass asks before each thing it takes, thousands of times.
    pub fn asked(&self) -> (bool, Option<String>) {
        let Some(way) = self.glances() else {
            return (false, None);
        };
        if !self.finishes {
            return (true, Some(way.said()));
        }
        (false, (!self.told.replace(true)).then(|| way.hurries()))
    }

    /// What stands, or is found now: another filesystem first, each
    /// one measured where `measuring`, and then a hold.
    fn finds(&self, measuring: bool) -> Option<Way> {
        if self.way.borrow().is_none() {
            let elsewhere = || {
                self.looked.set(Some((self.clock)()));
                self.elsewhere.iter().find_map(|other| self.way_to(other))
            };
            let found = measuring.then(elsewhere).flatten().or_else(|| self.hold());
            *self.way.borrow_mut() = found;
        }
        self.found()
    }

    /// The hold a pass that heeds one gives way to.
    fn hold(&self) -> Option<Way> {
        self.held.as_ref().and_then(|held| held())
    }

    /// Whether the disk at `path` has the room a writer is thawed
    /// for: as it measures now, or as it began the pass where it
    /// won't measure, which is the band its step judges it by. Read
    /// as short, a disk last measured with room that stopped
    /// answering kept a pass from the thaw its step would make.
    /// Not one nothing has measured, which is none of the disks
    /// beside the pass: its step holds the writer for it.
    fn roomy(&self, path: &Path) -> bool {
        let beside = self.elsewhere.iter().find(|other| other.path == path);
        beside.is_some_and(|other| {
            let space = (self.measure)(path);
            let now = space.map_or(other.band, |space| {
                other.thresholds.band(&space, other.band)
            });
            now < Band::NearlyFull
        })
    }

    /// Why the pass gives way to `other`, as it measures now. One that
    /// can't be measured is given no way: a pass ended for a disk
    /// nobody can read answers nothing. Nor is one a pass gave way to
    /// already with no step's measure of it since.
    fn way_to(&self, other: &Elsewhere) -> Option<Way> {
        if other.given {
            return None;
        }
        let space = (self.measure)(&other.path).ok()?;
        let now = other.thresholds.band(&space, other.band);
        if now > other.band && now > self.band {
            return Some(Way::Short(other.path.clone()));
        }
        // Only one nearly full as the pass began: this step tried the
        // thaw of a writer whose disk had room then, before any pass,
        // and a pass that gave way to it again would end at every step
        // it failed. Nor for a pass that can't wait itself: a thaw is
        // no pass.
        let thaws = self.band < Band::NearlyFull
            && other.band >= Band::NearlyFull
            && now < Band::NearlyFull;
        // Ended for the one disk its record names, the pass ended for
        // a thaw its step then refused, once for each disk that eased.
        // The first its step would thaw: held to the first frozen for
        // the disk, one that waits on a short disk kept the pass from
        // the thaw of the next, which waits on none.
        let thawed = |waiting: &&Waiting| waiting.also.iter().all(|path| self.roomy(path));
        let waiting = other.frozen.iter().filter(|_| thaws).find(thawed)?;
        Some(Way::Thaw {
            path: other.path.clone(),
            writer: waiting.writer.clone(),
        })
    }
}
