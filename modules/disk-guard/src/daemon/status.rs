//! The status the guard writes for `disk-guard status`, the bar and the
//! shell, with its heartbeat, and the previews it answers.

use super::asked::mark;
pub use super::passes::LastPass;
use super::unmeasured::Moment;
pub use super::who_writes::Writing;
use super::{Guard, Why, ending, held_off, wall_now};
use crate::band::{Band, Space, Thresholds};
use crate::clock::Tick;
use crate::journal::{Line, Ran};
use crate::pass::{Disk, Goal, Learned, Outcome, Reclaimer, pass};
use crate::plan::Candidate;
use crate::state::{self, paths::shown};
use crate::units::{Size, float, whole};
use serde::Serialize;
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, PoisonError};
use std::time::Duration;
use std::{fs, io};

mod beaten;
mod filesystem;
mod out;
mod run;
#[cfg(test)]
mod stepped;
#[cfg(test)]
mod weighed;

use beaten::Asked;
pub use filesystem::FilesystemStatus;
pub(super) use {beaten::Beaten, beaten::held_as_out, beaten::looked_as_out, beaten::stepping};
pub(super) use {out::Asking, out::By};

/// How often the status file is written when nothing in it has changed,
/// so its heartbeat says the guard is alive.
pub(super) const HEARTBEAT_EVERY: f64 = 30.0;

/// How far, as a share of itself, a forecast or the time until full may
/// move before it's written ahead of the heartbeat. Each is remade from
/// the fill's trend at every step, so it moves a little every few
/// seconds; written each time, the desktop woke 26 times a minute to
/// read figures it showed no differently (2026-10-31).
pub(super) const ESTIMATE_DRIFT: f64 = 0.1;

/// The status file's shape. The second added sentences, each disk's use
/// and fill, and what was cleared, beside everything the first had.
pub const STATUS_VERSION: u32 = 2;

/// How many things cleared the status file lists.
pub(super) const CLEARED_SHOWN: usize = 20;

/// What the status file says, for the desktop's disk piece and
/// `disk-guard status`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Status {
    pub version: u32,
    /// When the guard last wrote this, in wall seconds.
    pub heartbeat: f64,
    /// One sentence for the machine as a whole: its worst disk, or how
    /// much room its tightest has.
    pub says: String,
    pub filesystems: Vec<FilesystemStatus>,
    /// The last things cleared, newest first.
    pub cleared: Vec<ClearedStatus>,
    pub last: Option<LastPass>,
    /// Whether a step has looked at the last pass's disk since that
    /// pass ended, measuring it or finding it watched no longer: from
    /// then the disk is told by the step's measure alone, and by
    /// nothing where this holds none of it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub remeasured: bool,
    /// The pass running as this was written, if one is. `last` is the one
    /// before it, which says nothing of what this one has cleared since.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passing: Option<Passing>,
    /// The pass whose clearing failed, while its failing stands: until a
    /// pass on its disk frees some or finds it no longer filling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed: Option<LastPass>,
    /// The writers frozen now, for the desktop to offer to thaw.
    #[serde(serialize_with = "crate::writers::told")]
    pub frozen: Vec<crate::writers::Frozen>,
    /// Who wrote most of the last minute's writes, while a disk is below
    /// healthy and one process did.
    pub writer: Option<Writing>,
    /// What stands to be told now, from any band below healthy, for
    /// whoever reads this file: the desktop is told only once a disk is nearly full.
    pub notice: Option<crate::notices::Notice>,
    /// What holds the disks, biggest first, when they were measured and
    /// since when a measure of them is owed for a disk short of room,
    /// if one is, in wall seconds.
    pub holders: Vec<crate::holders::Holder>,
    pub holders_at: Option<f64>,
    pub holders_owed_since: Option<f64>,
    /// How hard each disk is written and how worn it is, for a guard
    /// given its disks to watch: the machine's.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub disks: Vec<crate::disks::DiskStatus>,
    /// Why each cleanup command the guard won't run now won't, by the
    /// name its offer goes by: what its log said once, while it holds,
    /// a keep's hold judged again as the keeps or those reasons change.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub wont_run: BTreeMap<String, String>,
    /// Who writes, unread: a step that can't read them freezes nobody.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writers_unread: Option<super::who_writes::Unread>,
    /// What routine work waits for, while the power keeps it waiting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routine: Option<super::routine::Waits>,
}

/// One thing cleared, as the status file lists it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClearedStatus {
    /// When, in wall seconds.
    pub at: f64,
    pub kind: String,
    // Serde's own refuses a path that isn't UTF-8, so a trashed folder
    // named in another encoding would keep the status file unwritten
    // until twenty more things were cleared.
    #[serde(serialize_with = "shown")]
    pub path: PathBuf,
    pub bytes: u64,
    pub says: String,
}

/// What a pass on one filesystem would take, in order, done nowhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub path: PathBuf,
    pub band: Band,
    pub free: u64,
    pub total: u64,
    pub target: u64,
    pub end: String,
    pub taken: Vec<crate::plan::Candidate>,
}

/// A pass at work: since when, on which disk, in what band and why. One
/// reaching for room a disk can't give judges every offer it was handed,
/// and on 23 November one ran from 08:51 to past 23:00 while the status
/// still told the pass before it, which freed nothing, and its notice to
/// delete something by hand.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Passing {
    pub since: f64,
    #[serde(serialize_with = "shown")]
    pub path: PathBuf,
    pub band: Band,
    pub why: String,
}

impl Status {
    /// Takes what the beats since the last step's write left in
    /// `beaten` of each disk this one says, as
    /// [`FilesystemStatus::heeds`] does for a step to write at `now`,
    /// and answers whether any differs on whether it can be measured.
    /// The machine's sentence follows its disks'.
    fn heeds(&mut self, beaten: &Status, now: f64, home: Option<&Path>) -> bool {
        let mut differs = false;
        for filesystem in &mut self.filesystems {
            let beat = (beaten.filesystems.iter()).find(|beat| beat.path == filesystem.path);
            differs |= beat.is_some_and(|beat| filesystem.heeds(beat, now, home));
        }
        let rooms: Vec<_> = (self.filesystems.iter())
            .map(|filesystem| filesystem.written(now))
            .collect();
        self.says = crate::words::machine(&rooms, home);
        // Worked out from each disk's band, which a beat's word moves.
        self.notice = crate::notices::standing(self);
        differs
    }
}

/// Whether a status says something the one written didn't, beyond its
/// beats: the heartbeat, each disk's fill rate, and its forecast and time
/// until full or until Nix's floor while each is within `ESTIMATE_DRIFT`
/// of what was written.
/// A forecast that comes or goes is news, and so is anything said in
/// words, which is how a reader sees a forecast cross into another span.
pub fn news(written: &Status, status: &Status, now: f64) -> bool {
    let near = |was: Option<f64>, is: Option<f64>| match (was, is) {
        (None, None) => true,
        (Some(was), Some(is)) => (was - is).abs() <= ESTIMATE_DRIFT * was.abs().max(is.abs()),
        _ => false,
    };
    let left = |full_at: Option<f64>| full_at.map(|at| at - now);
    let drifted = written.filesystems.len() != status.filesystems.len()
        || written
            .filesystems
            .iter()
            .zip(&status.filesystems)
            .any(|(was, is)| {
                !near(was.forecast, is.forecast)
                    || !near(left(was.full_at), left(is.full_at))
                    || !near(left(was.floor_at), left(is.floor_at))
            });
    if drifted {
        return true;
    }
    // The status as written, carrying the estimates it had then, and the
    // same disks' counts, which move every step and are said at each
    // beat; a disk coming or going, or its health read, is news.
    let same_disks = written.disks.len() == status.disks.len()
        && written
            .disks
            .iter()
            .zip(&status.disks)
            .all(|(was, is)| was.name == is.name);
    let disks = if same_disks {
        written
            .disks
            .iter()
            .zip(&status.disks)
            .map(|(was, is)| crate::disks::DiskStatus {
                written_this_boot: was.written_this_boot,
                written_per_hour: was.written_per_hour,
                rated_wear_in: was.rated_wear_in,
                ..is.clone()
            })
            .collect()
    } else {
        status.disks.clone()
    };
    let steady = Status {
        heartbeat: written.heartbeat,
        disks,
        filesystems: written
            .filesystems
            .iter()
            .zip(&status.filesystems)
            .map(|(was, is)| FilesystemStatus {
                forecast: was.forecast,
                fill_per_hour: was.fill_per_hour,
                full_at: was.full_at,
                floor_at: was.floor_at,
                // Which measure read its room moves at every step.
                read: was.read,
                unmeasured: (is.unmeasured.clone())
                    .map(|said| said.found_as(was.unmeasured.as_ref())),
                ..is.clone()
            })
            .collect(),
        ..status.clone()
    };
    steady != *written
}

/// Makes one `beat` of the heartbeat's thread, which the thread
/// outlives where the beat unwinds: nothing joins that thread, so
/// ended by one measure that unwound it left a guard at work with no
/// heartbeat, its status stamped through no long step after.
pub(super) fn beat_on(beat: &mut (dyn FnMut() + Send)) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(beat)).is_err() {
        let warns = crate::WARNING_LEVEL;
        say!("{warns}disk-guard: a heartbeat unwound; the next is made all the same");
    }
}

/// Writes the status file a guard left again with a fresh heartbeat and
/// all else as it said, or nothing when there's none or none that reads.
pub(super) fn restamp(path: &Path, now: f64) -> io::Result<()> {
    match state::load::<serde_json::Map<String, serde_json::Value>>(path) {
        Ok(Some(mut left)) => {
            left.insert("heartbeat".to_owned(), now.into());
            // A guard only starting has no pass at work and has read
            // nobody and no power, whatever the one before found.
            left.retain(|key, _| !["passing", "writers_unread", "routine"].contains(&&**key));
            // Nor is a moment the last guard told still to come once it
            // has passed, which the broker would pass on as if it were.
            if let Some(serde_json::Value::Array(filesystems)) = left.get_mut("filesystems") {
                for filesystem in filesystems
                    .iter_mut()
                    .filter_map(serde_json::Value::as_object_mut)
                {
                    for moment in ["full_at", "floor_at"] {
                        let at = filesystem.get(moment).and_then(serde_json::Value::as_f64);
                        if at.is_some_and(|at| at <= now) {
                            filesystem.insert(moment.to_owned(), serde_json::Value::Null);
                        }
                    }
                }
            }
            state::save(path, &left)
        }
        _ => Ok(()),
    }
}

/// A disk for a preview, whose free space is what was pretended plus
/// what the pretend reclaimer has freed.
pub(super) struct Pretend {
    pub(super) space: Space,
    pub(super) free: Rc<Cell<u64>>,
}

impl Disk for Pretend {
    fn space(&mut self) -> io::Result<Space> {
        Ok(Space {
            free: self.free.get(),
            ..self.space
        })
    }

    fn settle(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn now(&self) -> f64 {
        0.0
    }
}

/// Frees what learning predicts each candidate would, taking nothing.
pub(super) struct Pretending {
    pub(super) learned: Learned,
    pub(super) free: Rc<Cell<u64>>,
    pub(super) total: u64,
}

impl Reclaimer for Pretending {
    fn reclaim(&mut self, candidate: &Candidate) -> Outcome {
        let freed = whole(float(candidate.size) * self.learned.ratio(candidate.class));
        self.free
            .set(self.free.get().saturating_add(freed).min(self.total));
        Outcome::Reclaimed
    }
}

impl Guard {
    /// What a pass would take now on each filesystem, in `band` and with
    /// `free` bytes free when given, taking nothing. It runs the pass
    /// itself against a disk that frees what learning predicts, so it
    /// shows the order a pass goes in and where it would stop; whether
    /// each would be found in use is only known when it's tried.
    ///
    /// Unless `fresh`, it reads the survey the daemon's last pass kept,
    /// answering when that was, since a survey walks every source and on
    /// a full machine takes minutes.
    pub fn preview(
        &mut self,
        tick: &Tick,
        band: Option<Band>,
        free: Option<Size>,
        fresh: bool,
    ) -> io::Result<(Option<f64>, Vec<Preview>)> {
        self.memory.awake.observe(tick);
        // Its lines are a stepping guard's to say, as `watch` says.
        self.watch(tick);
        let kept = if fresh {
            None
        } else {
            crate::surveyed::load(self.boot.as_deref(), self.state())
        };
        let (surveyed, offers): (_, Vec<(u64, Candidate)>) = match kept {
            Some(kept) => (
                Some(kept.at),
                kept.offered
                    .into_iter()
                    .map(|offered| (offered.device, offered.candidate))
                    .collect(),
            ),
            None => (
                None,
                self.offers(tick, None)?
                    .1
                    .into_iter()
                    .map(|offer| (offer.device, offer.candidate))
                    .collect(),
            ),
        };
        let mut previews = Vec::new();
        for (&device, watched) in &self.watched {
            let Ok(space) = self.space(&watched.path) else {
                continue;
            };
            let thresholds = Thresholds::new(&self.config.bands, space.total);
            // A band asked for alone is pretended by free space just short
            // of it, so a plan for nearly full shows what that band would take.
            let short_of = match band {
                Some(Band::Filling) => Some(thresholds.filling),
                Some(Band::NearlyFull) => Some(thresholds.nearly_full),
                Some(Band::CriticallyFull) => Some(thresholds.critically_full),
                Some(Band::Healthy) | None => None,
            };
            let pretended = match (free, short_of) {
                (Some(free), _) => free.of(space.total),
                (None, Some(start)) => space.free.min(start.saturating_sub(1)),
                (None, None) => space.free,
            };
            let space = Space {
                free: pretended,
                ..space
            };
            let band = band.unwrap_or_else(|| thresholds.band(&space, Band::Healthy));
            let goal = if band == Band::Healthy {
                Goal::Upkeep
            } else {
                Goal::Reach
            };
            let candidates: Vec<_> = offers
                .iter()
                .filter(|(on, _)| *on == device)
                .map(|(_, candidate)| candidate.clone())
                .collect();
            let freed = Rc::new(Cell::new(space.free));
            let mut learned = self.memory.learned.clone();
            let report = pass(
                &mut Pretend {
                    space,
                    free: freed.clone(),
                },
                &mut Pretending {
                    learned: self.memory.learned.clone(),
                    free: freed,
                    total: space.total,
                },
                &candidates,
                &thresholds,
                band,
                goal,
                &mut learned,
            );
            // Looked up by path and kind, since a plan can take tens of
            // thousands of candidates and a search of them each would be
            // quadratic. By the path alone, an entry and a command of
            // one name were both listed as the first of the two.
            let mut offered: HashMap<(&Path, &str), &crate::plan::Candidate> = HashMap::new();
            for candidate in &candidates {
                let key = (candidate.path.as_path(), candidate.class.kind());
                offered.entry(key).or_insert(candidate);
            }
            let found = |acted: &crate::pass::Acted| {
                let key = (acted.path.as_path(), acted.kind);
                offered.get(&key).map(|&found| found.clone())
            };
            let taken = report.actions.iter().filter_map(found).collect();
            previews.push(Preview {
                path: watched.path.clone(),
                band,
                free: space.free,
                total: space.total,
                target: thresholds.target,
                end: ending(&report.end),
                taken,
            });
        }
        Ok((surveyed, previews))
    }

    /// Whether no pass is at work on the disk at `path` now. Under a
    /// writers' hold the only one that can be on a filling disk is a
    /// clear Joel asked for, or one begun nearly full.
    pub(super) fn unpassed(&self, path: &Path) -> bool {
        self.passing
            .as_ref()
            .is_none_or(|passing| passing.path != path)
    }

    pub fn status(&self, now: f64) -> Status {
        let home = self.home.as_deref();
        let nix_floor = self.nix_floor();
        let filesystems = self
            .watched
            .iter()
            .filter_map(|(&device, watched)| {
                let ((space, band), unmeasured) = watched.told_by()?;
                let thresholds = Thresholds::new(&self.config.bands, space.total);
                let next = match band {
                    Band::Healthy => Some(thresholds.filling),
                    Band::Filling => Some(thresholds.nearly_full),
                    Band::NearlyFull => Some(thresholds.critically_full),
                    Band::CriticallyFull => None,
                };
                // What a person is told comes from the trend, not the
                // two-minute rate passes are planned by, which a churning
                // disk swings either way by tens of gigabytes an hour.
                // Nix's store's disk counts to the floor Nix keeps while
                // above it: a straight line to empty told a Mac's builds
                // filled it in a day while Nix collected at 50 GiB.
                // Each is counted from the measure that read the room
                // said, and not from `now`, when the step began: a
                // pass's own last read of its disk comes hours after
                // that, and of a disk the step can't measure the room
                // is as old as its last measure.
                let at = watched.read.wall;
                let ahead = watched.fill.forecast(space.free, device, nix_floor, at);
                let mut status = FilesystemStatus {
                    path: watched.path.clone(),
                    band,
                    free: space.free,
                    total: space.total,
                    size: space.total,
                    used: space.total.saturating_sub(space.free),
                    // Nor is it told a band Nix's floor keeps it out of.
                    forecast: next
                        .and_then(|start| watched.fill.band_in(space.free, start, ahead.nix_floor)),
                    fill_per_hour: watched.fill.trend().map(|trend| trend * 3600.0),
                    full_at: ahead.full_at,
                    nix_floor: ahead.nix_floor,
                    floor_at: ahead.floor_at,
                    says: String::new(),
                    exhausted: self.last.as_ref().is_some_and(|last| {
                        last.path == watched.path
                            && self.unpassed(&watched.path)
                            && last.end == "exhausted"
                            && band != Band::Healthy
                            && last.band >= band
                    }) || (matches!(band, Band::Filling | Band::NearlyFull)
                        && self.unpassed(&watched.path)
                        // A worse band than the rest's ends it, so its
                        // pass is due and hasn't found nothing yet.
                        && watched
                            .rest
                            .is_some_and(|rest| rest.emptied && rest.band >= band)),
                    // A clear Joel asked for runs under a hold, and is
                    // told as the clear it is.
                    held: self.writers_held && self.unpassed(&watched.path),
                    waiting: false,
                    unmeasured: None,
                    read: watched.read,
                };
                if let Some(unmeasured) = unmeasured {
                    // A pass on another disk keeps the next step hours
                    // away, and a beat that measures this one before
                    // then has no fill of its own to say.
                    status.held_by_step(at, unmeasured);
                }
                status.waiting = held_off(status.held, status.band);
                status.says = crate::words::filesystem(&status.written(now), home);
                Some(status)
            })
            .collect::<Vec<_>>();
        // The machine's sentence is its worst filesystem's, so the store's
        // counts to Nix's floor there too.
        let rooms: Vec<_> = (filesystems.iter().map(|status| status.written(now))).collect();
        let says = crate::words::machine(&rooms, home);
        let cleared = self
            .journal
            .cleared()
            .into_iter()
            .take(CLEARED_SHOWN)
            .map(|one| ClearedStatus {
                says: crate::words::cleared(&one.kind, &one.path, one.bytes, home),
                at: one.at,
                kind: one.kind,
                path: one.path,
                bytes: one.bytes,
            })
            .collect();
        let mut status = Status {
            version: STATUS_VERSION,
            heartbeat: now,
            says,
            filesystems,
            cleared,
            last: self.last.clone(),
            remeasured: (self.last.as_ref()).is_some_and(|last| last.remeasured(&self.watched)),
            passing: self.passing.clone(),
            failed: self.failed.clone(),
            frozen: self.memory.frozen.clone(),
            writer: self.writing(now),
            notice: None,
            holders: Vec::new(),
            holders_at: None,
            holders_owed_since: None,
            disks: self
                .disks
                .as_ref()
                .map_or_else(Vec::new, crate::disks::Watch::status),
            wont_run: self.wont_run(now),
            writers_unread: self.unread_writers(),
            routine: self.memory.waits.clone(),
        };
        status.notice = crate::notices::standing(&status);
        self.tell_holders(&mut status, home);
        mark(&mut status, self.state(), &self.remeasure.stayed(), home);
        // After the keeps and asks, which say each holder anew.
        let hours = self.config.holders.hours;
        let owed = &self.memory.holders_owed;
        owed.marks(&mut status.holders, home, now, hours);
        status
    }

    /// The folder the guard keeps its memory, journal and Joel's keeps in.
    pub(super) fn state(&self) -> &Path {
        self.memory_path.parent().unwrap_or(Path::new("/"))
    }

    /// Says the guard is alive: the status last written, with a fresh
    /// heartbeat and each filesystem's free space as it is now, so the
    /// desktop neither calls it silent nor shows stale room. For a
    /// pass's pacer alone, which calls it on the step's own thread as
    /// the pass works: a measure it is out on is the step's, and made
    /// on any other thread it stopped the heartbeat's stamps for a
    /// step that waited on nothing. The heartbeat's thread makes
    /// [`Guard::beats`]. Until this guard has written a status of its
    /// own it stamps the one the last guard left, so a restart, whose
    /// first step can take minutes, never reads as a guard that stopped.
    pub fn beating(&self) -> Box<dyn FnMut() + Send> {
        self.beating_by(Arc::clone(&self.measure), By::Step)
    }

    /// The beat of `beating`, whose measures are made by `measure`:
    /// the heartbeat's thread keeps each disk's day from the same
    /// measure its beat makes, and asks none a second time. Each is
    /// held as out `by` whose thread makes the beat.
    pub(super) fn beating_by(
        &self,
        measure: crate::filesystem::Measure,
        by: By,
    ) -> Box<dyn FnMut() + Send> {
        let Some(path) = self.status_path.clone() else {
            return Box::new(|| {});
        };
        let beaten = Arc::clone(&self.beaten);
        let bands = self.config.bands.clone();
        let home = self.home.clone();
        let state = self.state().to_owned();
        let stayed = Arc::clone(&self.remeasure.stayed);
        Box::new(move || {
            let held = || beaten.lock().unwrap_or_else(PoisonError::into_inner);
            // A disk is asked with the status let go: held through
            // its measure, one that won't answer kept the step from
            // every write of the status, a pass at work unjournalled.
            // Each line is said with the status held, so that a disk
            // hasn't answered is never said after its answer is.
            let asked = {
                let mut beaten = held();
                let (asked, unanswered) = beaten.asks(wall_now(), by);
                for unanswered in unanswered {
                    say!("{unanswered}");
                }
                asked
            };
            for disk in &asked {
                if !held().begins(disk, wall_now(), by) {
                    continue;
                }
                let _unwound = Asked(&beaten, disk, by);
                let found = measure(disk);
                let at = Moment::now(wall_now());
                let mut beaten = held();
                let judged = (&bands, home.as_deref());
                if let Some(answered) = beaten.answered((disk, by), (&found, at), judged) {
                    say!("{answered}");
                }
            }
            let (mut beaten, now) = (held(), wall_now());
            // The step out on a measure clears nothing until it
            // answers. Stamped by the heartbeat's thread all the
            // while, a guard one silent disk held for a day read as
            // at work; unstamped, the desktop calls it silent, as it
            // did while that measure held the status. Nor is the
            // status the last guard left stamped again, at a first
            // step held so. The heartbeat's thread alone waits: a
            // pacer's beat is the step's own, at work as it beats.
            if by == By::Heartbeat && beaten.waits() {
                return;
            }
            let saved = match beaten.status.as_mut() {
                None => restamp(&path, now),
                Some(status) => {
                    // Stamped as it is written, once its measures
                    // have answered: stamped before them, a disk slow
                    // to answer aged the heartbeat by as long.
                    status.beats(now);
                    let rooms: Vec<_> = status
                        .filesystems
                        .iter()
                        .map(|filesystem| filesystem.told(now))
                        .collect();
                    status.says = crate::words::machine(&rooms, home.as_deref());
                    // A copy, so nothing that says what stayed waits
                    // on this beat's write.
                    let made = stayed
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .clone();
                    mark(status, &state, &made, home.as_deref());
                    state::share(&path, status)
                }
            };
            if let Err(error) = saved {
                say!("disk-guard: writing its status: {error}");
            }
        })
    }

    /// Beats on a thread of its own for as long as the process runs, so
    /// the status file's heartbeat says what the unit's state does: that
    /// the guard is running, however long a step, a delete Nix holds up
    /// or a restart's first look takes. The desktop calls a guard silent
    /// two minutes after its last heartbeat.
    pub fn beat_always(&self) -> io::Result<()> {
        let mut beat = self.beats();
        std::thread::Builder::new()
            .name("heartbeat".to_owned())
            .spawn(move || {
                loop {
                    beat_on(&mut beat);
                    std::thread::sleep(Duration::from_secs_f64(HEARTBEAT_EVERY));
                }
            })?;
        Ok(())
    }

    pub(super) fn write_status(&mut self, now: f64) -> io::Result<()> {
        let Some(path) = self.status_path.clone() else {
            return Ok(());
        };
        let mut status = self.status(now);
        // Stamped as it's written, not as its step began: a step can run
        // for minutes, and a status written old reads as a guard stopped.
        status.heartbeat = wall_now();
        // One writer at a time, since a beat saves through the same file.
        let mut beaten = Beaten::stepped(&self.beaten);
        // What a beat said since is in the file and not in `written`:
        // judged by that alone, a step that measured a disk a beat
        // couldn't left it said unmeasured until the next beat.
        let home = self.home.as_deref();
        let heeded = (beaten.status.as_ref()).is_some_and(|beat| status.heeds(beat, now, home));
        // Told whether or not the status is written again: what the
        // beats missed is news to the journal alone.
        let unmeasured = |disk: &FilesystemStatus| disk.unmeasured.is_some();
        let still = |path: &Path| {
            let said = |disk: &&FilesystemStatus| disk.path == path;
            status.filesystems.iter().find(said).is_some_and(unmeasured)
        };
        beaten.missed.told(self.watched.values_mut(), still, now);
        let unchanged = self.written.as_ref().is_some_and(|(at, written)| {
            now - at < HEARTBEAT_EVERY && !news(written, &status, now)
        });
        if unchanged && !heeded {
            return Ok(());
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        state::share(&path, &status)?;
        beaten.status = Some(status.clone());
        drop(beaten);
        self.written = Some((now, status));
        Ok(())
    }

    /// Tells the status a pass is at work on `path` for `why` in `band`,
    /// from when the first of its steps began, its survey or its judging,
    /// and writes it, telling none if the write fails. The pass goes on
    /// whatever the write did: a disk too full for the status file is the
    /// one most in need of its pass, and saying so is only a courtesy. A
    /// pass is journalled as started at its first telling, and a journal
    /// that can't be written is told of as the pass goes on. Answers
    /// when and where the pass runs, for its row.
    pub(super) fn tell_passing(&mut self, tick: &Tick, path: &Path, band: Band, why: Why) -> Ran {
        // Kept apart from the telling, which a status unwritten ends, as
        // does another disk's pass run between this one's survey and its
        // judging: either journalled its start twice, and gave the
        // pass's row a later start than its start line says.
        let told = self.started.get(path).copied();
        let since = told.unwrap_or_else(wall_now);
        if told.is_none() {
            self.started.insert(path.to_owned(), since);
            let line = Line::Start {
                // As its own line is, so the journal, sorted by time,
                // keeps the start before it.
                at: tick.wall,
                began: since,
                band,
                path: path.to_owned(),
                why: why.word(),
            };
            if let Err(error) = self.journal.write(&line) {
                say!("disk-guard: journalling a pass's start: {error}");
            }
        }
        self.passing = Some(Passing {
            since,
            path: path.to_owned(),
            band,
            why: why.word().to_owned(),
        });
        if let Err(error) = self.write_status(tick.wall) {
            say!("disk-guard: telling the pass at work: {error}");
            self.end_passing();
        }
        Ran {
            at: tick.wall,
            began: since,
            disk: path.to_owned(),
        }
    }
}
