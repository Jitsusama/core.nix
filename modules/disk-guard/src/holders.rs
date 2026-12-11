//! What holds a guard's disks, for whoever has to clear what the guard may
//! not: each folder straight under a source's roots, and each cache, store
//! and scratch folder whole, with who it belongs to and whether the guard
//! may clear any of it. A disk the guard has emptied of all it may still
//! fills, and Joel asked why it wasn't helping; the answer is what holds
//! the rest, and whose it is.

use crate::activity::Use;
use crate::anchor::{Counted, Dir, NoSize};
use crate::config::{Config, Source};
use crate::keeps::{Keep, Keeps, covering};
use crate::ledger::{Growth, Noted};
use crate::subvolume::Stamp;
use crate::units::shown;
use crate::words::{span, tilde};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub mod owed;
mod walks;
pub use walks::{
    CLEARS, COSTLY, Clears, Folded, LastWalk, RESTS, SAID, SLOW, Sizing, Taken, Unkept, forget,
    left_short, size, took,
};

/// How many holders a status file lists, biggest first.
pub const SHOWN: usize = 10;

/// How much a holder must have grown in a day to be listed beside the
/// biggest, so a leak shows by name before it's big.
const GROWING: u64 = 5 << 30;

/// How much a quest's scratch may hold before its holder says it's past
/// that and is listed whatever its rank: said, for whoever judges the
/// quest, and never acted on. On 9 December five quests' scratch on one
/// laptop held 10 to 19 GB each, and nothing told them from the rest.
pub const QUEST_BUDGET: u64 = 5 << 30;

/// How much a holder must have grown in a day for its sentence to say so.
const SAID_GROWING: u64 = 1 << 30;

/// Whose a holder is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A quest's workspace, named by the quest.
    Quest,
    /// A git worktree, named by its folder.
    Worktree,
    /// A cache, named by its source.
    Cache,
    /// Container storage.
    Containers,
    /// Anything else: a checkout, a store, scratch, the trash.
    Other,
}

impl Kind {
    /// Which of two kinds a place both name is: the one that says more.
    fn rank(self) -> u8 {
        match self {
            Kind::Other => 0,
            Kind::Worktree => 1,
            Kind::Quest | Kind::Cache | Kind::Containers => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Owner {
    pub kind: Kind,
    pub name: String,
}

/// A folder sized as one.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub path: PathBuf,
    pub owner: Owner,
}

/// One holder, as the status file says it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Holder {
    // Told as text, as the status file tells every path: one that isn't
    // UTF-8 refused the whole file, just as a disk filled. Its bytes are
    // told beside it then, since the command line reads a holder back
    // to mark it and the desktop asks a keep or a clear of it by path.
    #[serde(flatten, with = "crate::state::paths::told")]
    pub path: PathBuf,
    pub bytes: u64,
    pub owner: Owner,
    /// What a sentence about it calls it: the quest, worktree or cache's
    /// name, or its folder.
    pub name: String,
    /// Whether any of it is something the guard clears, once it has sat
    /// idle long enough for the disk's band. A keep leaves this as the
    /// guard judged it, so letting go of the keep needs no new judging.
    pub clearable: bool,
    /// How much of it a clear asked for now would take.
    pub clears: u64,
    /// Whether a clear of it, or of part of it, is waiting or under way.
    #[serde(default)]
    pub clearing: bool,
    /// Why the guard may clear none of it, when it may not.
    pub why: Option<String>,
    /// Joel's keep on it, when he keeps it or a folder holding it.
    pub kept: Option<Keep>,
    /// How much it grew within the last day, from the ledger, when it did.
    #[serde(default)]
    pub grew: Option<Growth>,
    /// The budget it's past, when it's a quest's scratch holding more.
    #[serde(default)]
    pub over: Option<u64>,
    /// When its size is of, in wall seconds, where the measure rested it
    /// as costly to walk; none where the measure sized it.
    #[serde(default)]
    pub as_of: Option<f64>,
    /// When a clear was last asked of it, or of part of it, since it
    /// was sized, in wall seconds: its size is from before that clear.
    #[serde(default)]
    pub cleared: Option<f64>,
    pub says: String,
}

/// Every place the sources name, and each folder in a holders root. A
/// folder two of them name is the kind that says more; a folder holding
/// another place is left out, since the places beneath it say whose its
/// space is and it would count them twice.
pub fn places(config: &Config) -> Vec<Place> {
    let mut found = Vec::new();
    for (name, source) in &config.sources {
        let whole = |kind| Place {
            path: resolved(source_path(source).unwrap_or_else(|| Path::new("/"))),
            owner: Owner {
                kind,
                name: name.clone(),
            },
        };
        match source {
            Source::Cargo { roots, .. } | Source::Installs { roots, .. } => {
                for root in roots {
                    found.extend(children(root, |child| {
                        if child.join(".git").is_file() {
                            Kind::Worktree
                        } else {
                            Kind::Other
                        }
                    }));
                }
            }
            Source::Workspaces { path, .. } => found.extend(children(path, |_| Kind::Quest)),
            Source::Cache { .. } => found.push(whole(Kind::Cache)),
            Source::Podman { .. } => found.push(whole(Kind::Containers)),
            // Its links hold the store's space, not their folders', which
            // the sources naming those folders already place.
            Source::Finished { .. } | Source::StoreRoots { .. } => {}
            Source::Git { repos } => found.extend(repos.iter().map(|repo| Place {
                path: resolved(repo),
                owner: Owner {
                    kind: Kind::Other,
                    name: name.clone(),
                },
            })),
            _ => found.push(whole(Kind::Other)),
        }
    }
    // After the sources, so a folder one of them names too is named by it.
    for root in &config.holders.roots {
        found.extend(children(root, |child| {
            if child.join(".git").is_file() {
                Kind::Worktree
            } else {
                Kind::Other
            }
        }));
    }
    let mut places: Vec<Place> = Vec::new();
    for place in found {
        match places.iter_mut().find(|kept| kept.path == place.path) {
            Some(kept) if place.owner.kind.rank() > kept.owner.kind.rank() => *kept = place,
            Some(_) => {}
            None => places.push(place),
        }
    }
    let holding = |place: &Place| {
        places
            .iter()
            .any(|other| other.path != place.path && other.path.starts_with(&place.path))
    };
    places
        .iter()
        .filter(|place| !holding(place))
        .cloned()
        .collect()
}

/// The folder a source that isn't a set of roots names.
fn source_path(source: &Source) -> Option<&Path> {
    Some(match source {
        Source::Cache { path, .. }
        | Source::Scratch { path, .. }
        | Source::Snapshots { path, .. }
        | Source::Workspaces { path, .. }
        | Source::Temp { path }
        | Source::Trash { path }
        | Source::Logs { path }
        | Source::Podman { path, .. }
        | Source::Producer { path, .. }
        | Source::Coredumps { path }
        | Source::NixBuilds { path } => path,
        Source::Cargo { .. }
        | Source::Installs { .. }
        | Source::StoreRoots { .. }
        | Source::Git { .. }
        | Source::Finished { .. } => return None,
    })
}

/// The folders straight under `root`, each named by itself, never through
/// a link.
fn children(root: &Path, kind: impl Fn(&Path) -> Kind) -> Vec<Place> {
    let root = resolved(root);
    let Ok(entries) = fs::read_dir(&root) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| {
            let path = entry.path();
            Place {
                owner: Owner {
                    kind: kind(&path),
                    name: entry.file_name().to_string_lossy().into_owned(),
                },
                path,
            }
        })
        .collect()
}

/// A path with its links resolved, as the survey resolves its roots, so a
/// place and an offer beneath it agree on where they are.
fn resolved(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

/// Where in a guard's state the sizes a measure kept are, across restarts.
pub const SIZED: &str = "sized.json";

/// What each place that lies in a subvolume took when it was last sized,
/// by its path, with the stamp its subvolume had just before, and the
/// boot the stamps were read in, or none before any were; and what each
/// place's last walk cost, whether or not a stamp keeps its size, which
/// a file kept by a guard from before walks were lacks. A guard gone
/// back to writes the file without them, and the costs are learned again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sized {
    pub boot: Option<String>,
    #[serde(with = "crate::state::paths::keys")]
    pub places: BTreeMap<PathBuf, (Stamp, u64)>,
    #[serde(default, with = "crate::state::paths::keys")]
    pub walks: BTreeMap<PathBuf, LastWalk>,
}

/// What a measure asks as it goes.
pub struct Asking<'a> {
    /// When it began, in wall seconds.
    pub now: f64,
    /// The stamp of the subvolume an open place lies in, or why none.
    pub stamp: &'a dyn Fn(&Path, &Dir) -> Result<Stamp, Unkept>,
    /// Whether to end at the next folder, as a writers' hold has it.
    pub stop: &'a dyn Fn() -> bool,
    /// What walks an open place for its size: `size`, but for a case.
    pub size: &'a Sizing<'a>,
    /// What its thread has read from the disk so far, where that's told.
    pub read: &'a dyn Fn() -> Option<u64>,
    /// Each path a clear took from, with when.
    pub cleared: &'a Clears,
    /// How old a costly walk may be, in seconds, for its place to rest
    /// still: a day, or since the measure's hours began, each walk
    /// before them made again in them. None where no place may rest:
    /// not while a disk is nearly full, where which place grew is
    /// worth every walk.
    pub rest: Option<f64>,
}

/// What a measure found: each place's size, how many were spared the
/// walk, each place rested with when its size is of, in wall seconds,
/// the costliest of the walks it made, and each place a fault left
/// short or with no size, with why (`walks::short`). A place left
/// with no size is among `short` alone: the holders and the ledger
/// take it as not sized, where a nought would read as all it holds
/// having gone, and as all of it grown back at the next measure. One
/// short by a folder is among `sized` too, at what its walk counted.
#[derive(Debug, Default, PartialEq)]
pub struct Measured {
    pub sized: Vec<(Place, u64)>,
    pub spared: usize,
    pub rested: BTreeMap<PathBuf, f64>,
    /// How many places it walked: a place gone, or one that wouldn't
    /// open, is neither walked nor spared nor rested.
    pub walked: usize,
    pub costliest: Vec<(PathBuf, LastWalk)>,
    pub short: Vec<(PathBuf, String)>,
    /// How many of the short wouldn't open for a fault: there still.
    pub unopened: usize,
}

impl Measured {
    /// Keeps this measure, taken at `at`, in the ledger of the state
    /// folder `state`, and says how much each place grew, as
    /// `ledger::record` does, by the places sized whole alone: a size
    /// short by a folder a fault hid would read, once it is the oldest
    /// of the day, as growth by the folder at each measure after. The
    /// ledger keeps such a size apart, for a guard started again to
    /// say as this one does.
    pub fn record(&self, state: &Path, at: f64) -> std::io::Result<crate::ledger::Grown> {
        let short: Vec<&Path> = self
            .short
            .iter()
            .map(|(place, _)| place.as_path())
            .collect();
        crate::ledger::record(state, at, &self.sized, &short, &self.rested)
    }
}

/// Each place's size, as it takes the disk: its blocks, with hard links
/// counted once, read beneath it and never through a link. A place whose
/// subvolume `asking.stamp` says is as it was when `kept` sized it takes
/// that size again, nothing beneath it read, and is spared. Of the others
/// one whose last walk was costly and as new as `asking.rest` says rests,
/// taking that walk's size, unless it says none may, the folder there is
/// another than it walked, or a clear took from it since. Any other is walked,
/// and kept by the stamp read before its walk, so a change during the
/// walk moves the stamp past the one kept. A place no stamp is told for,
/// or whose walk failed, is kept by none, and neither is one no longer
/// named, nor one whose walk a fault cut into, as `keeps` says; what each
/// walk cost is kept either way.
///
/// None once `asking.stop` says yes at a folder on the way, as a writers'
/// hold beginning has it say: the walk ends there, `kept` taking what was
/// sized before it and keeping what it held of every place not reached,
/// so the measure that begins again walks only those.
pub fn measure(places: Vec<Place>, kept: &mut Sized, asking: &Asking) -> Option<Measured> {
    let mut sized = BTreeMap::new();
    let mut walks = BTreeMap::new();
    let mut walked = Vec::new();
    let mut measured = Measured::default();
    for place in places {
        let dir = match Dir::open(&place.path) {
            Ok(dir) => dir,
            // A place gone, as most that won't open are, holds nothing.
            Err(error) => {
                let Some(why) = walks::unopened(&error) else {
                    measured.sized.push((place, 0));
                    continue;
                };
                // Still there, for all a fault says: what was kept of
                // it stands, and the measure that next opens it reads
                // its stamp again before sparing it, and which folder
                // it is before resting it.
                let path = place.path;
                sized.extend(kept.places.get(&path).map(|keep| (path.clone(), *keep)));
                walks.extend(
                    kept.walks
                        .get(&path)
                        .map(|last| (path.clone(), last.clone())),
                );
                measured.short.push((path, why));
                measured.unopened += 1;
                continue;
            }
        };
        let stamped = (asking.stamp)(&place.path, &dir);
        let last = kept.walks.get(&place.path);
        // Of the handle the walk goes through, so it costs no read.
        // A device's number is signed on a Mac, and never below nought.
        let folder = rustix::fs::fstat(dir.fd()).ok().and_then(|found| {
            let device = u64::try_from(i128::from(found.st_dev)).ok()?;
            Some((device, found.st_ino))
        });
        if let Some(&(then, bytes)) = kept.places.get(&place.path)
            && stamped == Ok(then)
        {
            measured.spared += 1;
            sized.insert(place.path.clone(), (then, bytes));
            walks.extend(last.map(|last| (place.path.clone(), last.clone())));
            measured.sized.push((place, bytes));
            continue;
        }
        let rests = |last: &&LastWalk| {
            let rests = |within| last.rests(asking.now, within);
            let stands = asking.rest.is_some_and(rests) && last.walked(folder);
            stands && !walks::cleared(asking.cleared, &place.path, last.at)
        };
        if let Some(last) = last.filter(rests) {
            measured.rested.insert(place.path.clone(), last.at);
            walks.insert(place.path.clone(), last.clone());
            measured.sized.push((place, last.bytes));
            continue;
        }
        let (began, before) = (Instant::now(), (asking.read)());
        let mut counted = Counted::default();
        let bytes = match (asking.size)(&dir, &mut counted, asking.stop) {
            Err(NoSize::Stopped) => {
                kept.places.extend(sized);
                kept.walks.extend(walks);
                return None;
            }
            Err(NoSize::Failed(error)) => Err(error),
            Ok(bytes) => Ok(bytes),
        };
        let keep = walks::keeps(stamped, &bytes, &counted);
        let short = walks::short(&bytes, &counted);
        // A place a fault left with no size is given none: a nought
        // would be a size, from which the ledger reads growth.
        let given = bytes.is_ok() || short.is_none();
        measured
            .short
            .extend(short.map(|why| (place.path.clone(), why)));
        let bytes = bytes.unwrap_or(0);
        let walk = LastWalk {
            at: asking.now,
            bytes,
            seconds: began.elapsed().as_secs_f64(),
            read: crate::disk_reads::read_between(before, (asking.read)()),
            unkept: keep.as_ref().err().copied(),
            folder,
        };
        sized.extend(keep.ok().map(|keep| (place.path.clone(), keep)));
        walks.insert(place.path.clone(), walk.clone());
        walked.push((place.path.clone(), walk));
        if given {
            measured.sized.push((place, bytes));
        }
    }
    kept.places = sized;
    kept.walks = walks;
    measured.walked = walked.len();
    measured.costliest = walks::costliest(walked);
    Some(measured)
}

/// What a measure found, or none once `asking.stop` cut it short, as
/// `measure` says, by the sizes kept in the state folder `state`, keeping
/// what this measure sized there. Sizes kept by a stamp in a boot other
/// than `boot`, or when the boot can't be told, are let go, since a
/// machine that went down hard comes back with what was synced and the
/// stamps of before it. What each walk cost stands across boots: it is
/// of the place, and a rested size a day old is no worse for the boot.
pub fn measure_kept(
    state: &Path,
    places: Vec<Place>,
    boot: Option<String>,
    asking: &Asking,
) -> Option<Measured> {
    let file = state.join(SIZED);
    // Sizes that won't read are sized again, as a guard's first are.
    let mut kept = crate::state::load::<Sized>(&file)
        .ok()
        .flatten()
        .unwrap_or_default();
    if boot.is_none() || kept.boot != boot {
        kept.places.clear();
    }
    kept.boot = boot;
    let measured = measure(places, &mut kept, asking);
    // Sizes that won't save cost the next measure its spares and its
    // rests, no more. Flushed by nobody: a file a hard stop left older
    // or unreadable only has more walked, an older walk ending its rest
    // sooner, and a measure runs on a disk short of room, where a flush
    // waits behind whatever is filling it.
    if let Err(error) = crate::state::save_unflushed(&file, &kept) {
        say!("disk-guard: keeping what each holder took: {error}");
    }
    measured
}

/// The stamp of the subvolume the open place `dir` lies in, as Btrfs
/// tells it, for `measure`, or why it tells none to go by.
///
/// # Errors
///
/// When no record was told, or one too fresh to tell from a change to
/// come.
pub fn stamped(_place: &Path, dir: &Dir) -> Result<Stamp, Unkept> {
    crate::subvolume::stamp_or_fresh(dir.fd()).map_err(|fresh| match fresh {
        Some(_) => Unkept::Unsettled,
        None => Unkept::Unstamped,
    })
}

/// One thing the last survey offered: where, of which class's kind, how
/// big, and whether a clear asked for now would take it.
#[derive(Clone, Debug, PartialEq)]
pub struct Offered {
    pub path: PathBuf,
    pub kind: &'static str,
    pub size: u64,
    pub now: bool,
}

/// The soonest what holds the disks is measured again, in seconds. Sizing
/// every folder the sources name reads millions of entries, so it's done on
/// a thread at idle priority, and not often.
pub const MEASURED_EVERY: f64 = 1800.0;

/// The longest a measure stands while the disks hold still, in seconds, so
/// the ledger still has one a few hours old to read a day's growth from.
pub const MEASURED_AT_LEAST: f64 = 6.0 * 3600.0;

/// How far the disks' use must move, in bytes, for a measure to be due
/// before `MEASURED_AT_LEAST`. Nothing a measure finds can have grown by
/// more than the disks it lies on have.
pub const MOVED: u64 = 1 << 30;

/// How many times its own length a measure waits before the next, so
/// sizing what holds the disks takes at most a hundredth of the day
/// however much there is to read, a quarter of an hour. At a twentieth a
/// laptop's guard read 98 GB for it in 19.5 hours on 8 December, a third
/// of all it read, and a measure made cheaper only came round sooner.
/// What a clear someone asked for left is measured at once whatever
/// this says.
pub const SPARED: f64 = 100.0;

/// The longest a measure waits for its own length, in seconds, so the
/// ledger, which reads a day's growth from the measure nearest a day
/// old, has one however long a walk of everything takes: the first
/// after a boot.
pub const MEASURED_AT_MOST: f64 = 12.0 * 3600.0;

/// When what holds the disks was last measured, the bytes used on each
/// disk then, by device, and how long that measure took, in seconds, or
/// nothing while it's under way. Kept in the guard's memory, so a guard
/// started again measures only when one is due anyway.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LastMeasure {
    pub at: f64,
    pub used: BTreeMap<u64, u64>,
    pub took: f64,
    /// The names of the sources it sized, or none when a guard from before
    /// they were kept took it, so a source a switch adds, which shows
    /// unsized until a measure reaches it, is measured at once.
    #[serde(default)]
    pub sources: Option<std::collections::BTreeSet<String>>,
    /// Whether a clear someone asked for began it: unfinished as its
    /// guard ends, it is owed at once and not in the measure's hours.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asked: bool,
}

/// Whether what holds the disks is due a measure at `now`, with `used` the bytes on each disk
/// now and a clear unread since the last, as `cleared` says, counted as the disks having moved.
/// At rest they hold still, and a walk that finds what the last one did costs a minute of a core.
pub fn due(last: Option<&LastMeasure>, now: f64, used: &BTreeMap<u64, u64>, cleared: bool) -> bool {
    let Some(last) = last else {
        return true;
    };
    let since = now - last.at;
    // A measure kept from ahead of now, its clock set back since, says
    // nothing of how long ago it was.
    if since < 0.0 {
        return true;
    }
    let wait = MEASURED_EVERY.max((last.took * SPARED).min(MEASURED_AT_MOST));
    if since < wait {
        return false;
    }
    // Each disk's move counts apart, so one filling as another empties
    // doesn't read as stillness.
    let moved: u64 = last
        .used
        .keys()
        .chain(used.keys())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|disk| {
            let then = last.used.get(disk).copied().unwrap_or(0);
            then.abs_diff(used.get(disk).copied().unwrap_or(0))
        })
        .sum();
    cleared || moved >= MOVED || since >= MEASURED_AT_LEAST.max(wait)
}

/// What the last survey offered, kept in order of path. Everything beneath
/// a place then lies in one run starting at the place itself, found by
/// halving: the status matched each holder against every offer, three
/// times a step, and that held 44% of the guard's processor on 7 November.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offers(Vec<Offered>);

impl Offers {
    pub fn new(mut offered: Vec<Offered>) -> Self {
        offered.sort_by(|one, other| one.path.cmp(&other.path));
        Self(offered)
    }

    /// Forgets what was offered at `path` as a `kind`, once it's gone.
    pub fn forget(&mut self, path: &Path, kind: &str) {
        self.0
            .retain(|offer| offer.path != path || offer.kind != kind);
    }

    /// The offers at `place` or beneath it.
    fn beneath(&self, place: &Path) -> &[Offered] {
        let start = self.0.partition_point(|offer| offer.path.as_path() < place);
        let length = self.0[start..].partition_point(|offer| offer.path.starts_with(place));
        &self.0[start..start + length]
    }
}

/// The budget a place holding `bytes` is past, when it has one and is.
fn over(place: &Place, bytes: u64) -> Option<u64> {
    (place.owner.kind == Kind::Quest && bytes > QUEST_BUDGET).then_some(QUEST_BUDGET)
}

/// The biggest holders, and any that grew fast or is past its budget,
/// from what was measured, what the last survey offered, none before the
/// first, the trees it kept for their use, and what the measure `noted`
/// beside the sizes: how much each grew in the last day, and when the
/// size of each it rested is of.
pub fn holders(
    measured: &[(Place, u64)],
    offered: Option<&Offers>,
    kept: &[(PathBuf, Use)],
    noted: &Noted,
    home: Option<&Path>,
) -> Vec<Holder> {
    let grew = &noted.grew;
    // The shown are chosen first, by size alone, and only they are matched
    // with what's offered and worded: the status is built three times a
    // step, every five seconds, and doing it for every place measured
    // held 40% of a core on 29 October.
    let surveyed = offered.is_some();
    let mut sized: Vec<&(Place, u64)> = measured.iter().filter(|(_, bytes)| *bytes > 0).collect();
    sized.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    sized
        .into_iter()
        .enumerate()
        .filter(|(rank, (place, bytes))| {
            *rank < SHOWN
                || over(place, *bytes).is_some()
                || grew
                    .get(&place.path)
                    .is_some_and(|grew| grew.bytes >= GROWING)
        })
        .map(|(_, (place, bytes))| {
            let inside = offered.map_or(&[][..], |offers| offers.beneath(&place.path));
            let clears: u64 = inside
                .iter()
                .filter(|offer| offer.now)
                .map(|offer| offer.size)
                .sum();
            let offered: u64 = inside.iter().map(|offer| offer.size).sum();
            let why = match offered {
                _ if !surveyed => Some(UNSURVEYED.to_owned()),
                0 => Some(why(place, kept)),
                _ => None,
            };
            let mut holder = Holder {
                path: place.path.clone(),
                bytes: *bytes,
                owner: place.owner.clone(),
                name: match place.owner.kind {
                    Kind::Other => tilde(&place.path, home),
                    _ => place.owner.name.clone(),
                },
                clearable: why.is_none(),
                clears: clears.min(*bytes),
                clearing: false,
                why,
                kept: None,
                grew: grew.get(&place.path).copied(),
                over: over(place, *bytes),
                as_of: noted.sized_at.get(&place.path).copied(),
                cleared: None,
                says: String::new(),
            };
            holder.says = says(&holder, home);
            holder
        })
        .collect()
}

/// Marks each holder with the keep that covers it, or none, and with
/// whether a clear of it, or of part of it, is asked, and says it again.
/// Marking is the same however often it's done, so each writer of the
/// status file marks what it writes with the keeps and asks as they are.
pub fn mark(holders: &mut [Holder], keeps: &Keeps, clearing: &[PathBuf], home: Option<&Path>) {
    for holder in holders {
        holder.kept = covering(keeps, &holder.path).cloned();
        holder.clearing = clearing
            .iter()
            .any(|asked| asked.starts_with(&holder.path) || holder.path.starts_with(asked));
        holder.says = says(holder, home);
    }
}

/// What a holder says: whose it is, how much it holds, what keeps it or
/// how much of it the guard clears, the budget it's past, how much it
/// grew in a day, when its size is of where the measure rested it, and
/// that a clear was asked of it since.
fn says(holder: &Holder, home: Option<&Path>) -> String {
    let said = held(holder, home);
    let said = match holder.over {
        Some(budget) => format!(
            "{said} That's past the {} a quest's scratch is meant to stay under.",
            shown(budget)
        ),
        None => said,
    };
    let said = match holder.grew {
        Some(grew) if grew.bytes >= SAID_GROWING => {
            format!(
                "{said} It grew {} in {}.",
                shown(grew.bytes),
                span(grew.over)
            )
        }
        _ => said,
    };
    let said = match holder.as_of {
        Some(at) => format!(
            "{said} That's its size on {}: costly to size, it's sized at most once a day.",
            dated(at)
        ),
        None => said,
    };
    owed::cleared_since(said, holder.cleared.map(dated))
}

/// The day and minute `at`, in wall seconds, falls on in UTC, as
/// `2026-12-09 at 14:23 UTC`.
fn dated(at: f64) -> String {
    // As `swap::day` reads a wall clock's seconds.
    let seconds = i64::try_from(crate::units::whole(at)).unwrap_or(i64::MAX);
    let stamp = terminal_kit::time::rfc3339(seconds);
    match (stamp.get(..10), stamp.get(11..16)) {
        (Some(day), Some(minute)) => format!("{day} at {minute} UTC"),
        _ => stamp,
    }
}

/// One sentence for a holder: whose it is, how much it holds, and what
/// keeps it or how much of it the guard clears.
fn held(holder: &Holder, home: Option<&Path>) -> String {
    let name = called(&holder.owner, &holder.path, home);
    let bytes = shown(holder.bytes);
    match (&holder.kept, &holder.why) {
        (Some(keep), _) => format!("{name} holds {bytes}; you keep it: {}.", keep.reason),
        (None, Some(why)) => format!("{name} holds {bytes}; {why}."),
        (None, None) if holder.clears == 0 => format!(
            "{name} holds {bytes}; the guard clears some of it once it has sat idle long \
             enough."
        ),
        (None, None) => format!(
            "{name} holds {bytes}, of which {} can be cleared now.",
            shown(holder.clears)
        ),
    }
}

/// Why a holder measured before the guard's first survey can't say how
/// much of it the guard clears.
const UNSURVEYED: &str = "the guard hasn't yet looked at what of it it could clear";

/// Why the guard may clear none of a place.
fn why(place: &Place, kept: &[(PathBuf, Use)]) -> String {
    let used = kept
        .iter()
        .filter(|(path, _)| path.starts_with(&place.path))
        .map(|(_, used)| *used)
        .find(|used| matches!(used, Use::Busy(_) | Use::Unknown(_)));
    match (used, place.owner.kind) {
        (Some(Use::Busy(pid)), _) => format!("a build is using it (process {pid})"),
        (Some(Use::Unknown(pid)), _) => {
            format!("process {pid} may be using it, and the guard can't read what it does")
        }
        (_, Kind::Quest) => "its quest is still open, or only just finished".to_owned(),
        (_, Kind::Containers) => "podman prunes only images no container uses".to_owned(),
        (_, Kind::Cache) => "it's empty, or being refilled".to_owned(),
        _ => "nothing in it is a build or cache the guard clears".to_owned(),
    }
}

/// A holder as a sentence opens with it.
fn called(owner: &Owner, path: &Path, home: Option<&Path>) -> String {
    match owner.kind {
        Kind::Quest => format!("{}'s workspace", owner.name),
        Kind::Worktree => format!("The worktree {}", owner.name),
        Kind::Cache => format!("The {} cache", owner.name),
        Kind::Containers => "Container storage".to_owned(),
        Kind::Other => tilde(path, home),
    }
}
