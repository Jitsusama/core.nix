//! What surveys sized, kept from one survey to the next, so a survey walks
//! only what changed since. On 27 November the account's guard read 223 GB
//! in three and a half hours, seven whole surveys walking every candidate
//! afresh for 18 to 20 GB each, though few had changed.
//!
//! A size only says what taking an entry would free: whether it may be
//! taken is dated afresh each survey, so a size kept from an earlier one
//! never makes anything look idle or unused. A change deeper than its
//! stamp reads leaves a size behind until a shallower one or until the
//! size is old enough to be walked again, and a size known this way adds
//! nothing to the survey's shared blocks, so a block two entries share
//! may count in both; either only misstates what a pass frees.
//!
//! The record also carries the entries of quests' scratch found too young
//! to offer, as `crate::scratch::Young` keeps them, so a survey dates one
//! again only once it could be old enough.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How many levels of folders below an entry its stamp reads.
const STAMP_DEPTH: usize = 2;

/// How long before it's read a change must be for its stamp to be kept,
/// in seconds. The kernel stamps a change with a clock that moves a tick
/// at a time, up to 10 ms on Linux, so a change in the tick a stamp was
/// read in can carry the very time the stamp took as newest, and nothing
/// would tell the entry was changed again.
pub const SETTLED: f64 = 0.1;

/// Where in a daemon's state the record is kept across restarts, so the
/// first survey after one walks only what changed while it was down
/// and since the guard before last kept it (`KEEP_EVERY`).
pub const FILE: &str = "sizes.json";

/// The shape of the record's file, its own rather than the state's: a
/// file of any other is read as no record at all.
pub const VERSION: u32 = 1;

/// How old a size may grow, in wall seconds, before a survey walks its
/// entry again though its stamp holds, so a change deeper than the stamp
/// reads, as a new incremental session of a cargo target is, is counted
/// within hours rather than never.
pub const REMEASURE_AFTER: f64 = 6.0 * 3_600.0;

/// The share of the record, one in this many rounded up, a survey walks
/// again for age at most, so walking every old size at once never comes
/// back as the whole walk the record was kept to spare.
pub const REMEASURE_SHARE: usize = 10;

/// How long a survey may spend walking again for age, after which it
/// takes the rest of the old sizes as known, since a few huge entries
/// could take as long as walking everything.
pub const REMEASURE_FOR: Duration = Duration::from_secs(60);

/// The least between two keepings of the record in the file, in wall
/// seconds: a size a survey learned is kept at the first whole survey
/// an hour or more after the last keeping, which waits on that survey
/// and not on the hour: a pressed disk's comes no sooner than the
/// surveys' spacing, up to three hours, and a disk with room has none
/// until upkeep, six hours on. The record was written whole after
/// every whole survey: on 11 December a workstation's was 12.8 MB and
/// its guard surveyed 24 to 208 times a day. A stop keeps nothing, by
/// choice: the guard leaves whatever it is doing a quarter of a second
/// after one (`crate::serve::STOP_PATIENCE`), and how long the record
/// takes to write then is unmeasured. A guard started again
/// walks once more what changed since the last keeping, and its
/// first whole survey counts and says the part of that it can tell.
pub const KEEP_EVERY: f64 = 3_600.0;

/// The sizes of the entries surveys sized, each by the stamp it was sized
/// at, kept by a daemon from one survey to the next.
#[derive(Debug, Default)]
pub struct Sizes {
    /// Each entry's size, by the stamp it was sized at.
    known: BTreeMap<PathBuf, Known>,
    /// The entries asked for since the last survey began.
    asked: BTreeSet<PathBuf>,
    /// How many were walked to be sized, rather than known.
    pub walked: usize,
    /// When the survey under way began, in wall seconds, which each size
    /// it walks is kept as walked at.
    now: f64,
    /// The entries the survey under way walks again for the age of their
    /// sizes, while it has time left for it.
    due: BTreeSet<PathBuf>,
    /// How long the survey under way may still spend walking again.
    left: Duration,
    /// The entries of quests' scratch surveys found too young to offer,
    /// kept here since both spare the next survey a read of what it knows.
    pub young: crate::scratch::Young,
    /// When the survey began whose sizes the file read at the start held,
    /// where it says.
    read_of: Option<f64>,
    /// What the record came to when the file last held it, as read or
    /// as kept.
    held: Option<u64>,
    /// When this guard last kept the record, in wall seconds.
    kept_at: Option<f64>,
    /// What the guard before this one sized and never kept, counted
    /// until this guard's first whole survey says it.
    unkept: Option<Unkept>,
}

/// The entries walked again whose newest change lies after the survey
/// the file's sizes are of began and no later than the last survey of
/// the guard before began: at most what that guard sized at the stamp
/// each has now and stopped before keeping. One it never sized is
/// among them where it changed in that time, as a build in use then
/// or an entry of scratch too young to offer was.
#[derive(Clone, Copy, Debug)]
struct Unkept {
    after: f64,
    until: f64,
    walked: usize,
}

/// An entry's size, the stamp it was sized at, and when it was walked,
/// in wall seconds.
#[derive(Clone, Copy, Debug)]
struct Known {
    stamp: f64,
    size: u64,
    walked: f64,
}

/// The record as its file holds it.
#[derive(Serialize, Deserialize)]
struct Record {
    version: u32,
    sizes: Vec<Kept>,
    /// Each entry found too young to offer and its last write. A file
    /// from before they were kept has none, and each is dated once.
    #[serde(default)]
    young: Vec<(String, f64)>,
    /// When the survey these sizes are of began, in wall seconds. A
    /// file from before it was kept says none.
    #[serde(default)]
    surveyed: Option<f64>,
}

/// One entry's size as the file holds it.
#[derive(Serialize, Deserialize)]
struct Kept {
    path: String,
    stamp: f64,
    size: u64,
    walked: f64,
}

impl Sizes {
    /// The record kept in the state folder `state`, or none when there is
    /// none, it can't be read, or its shape is another's. A failed read is
    /// taken as nothing rather than refusing to start, since a size the
    /// record lacks is only walked again, as every survey did before one
    /// was kept, and a guard that won't start guards no disk.
    pub fn load(state: &Path) -> Sizes {
        let record: Option<Record> = crate::state::load(&state.join(FILE)).ok().flatten();
        let record = record.filter(|record| record.version == VERSION);
        let read_of = record
            .as_ref()
            .and_then(|record| record.surveyed)
            .filter(|surveyed| surveyed.is_finite());
        let (sizes, kept) =
            record.map_or_else(Default::default, |record| (record.sizes, record.young));
        let mut young = crate::scratch::Young::default();
        for (path, written) in kept {
            young.keep(PathBuf::from(path), written);
        }
        let known = sizes
            .into_iter()
            .filter(|kept| kept.stamp.is_finite() && kept.walked.is_finite())
            .map(|kept| {
                let known = Known {
                    stamp: kept.stamp,
                    size: kept.size,
                    walked: kept.walked,
                };
                (PathBuf::from(kept.path), known)
            })
            .collect();
        let mut sizes = Sizes {
            known,
            young,
            read_of,
            ..Sizes::default()
        };
        sizes.held = Some(sizes.digest());
        sizes
    }

    /// Counts, from here to the first whole survey's end, each entry
    /// walked again that the guard before this one had sized and not
    /// kept: `began` is when its last survey did, in wall seconds.
    /// Nothing is counted where the file read doesn't say which survey
    /// its sizes are of. It counts an entry whose stamp moved between
    /// the survey kept and `began`, so it is a part of what the wait
    /// costs and not the whole: a size walked again for its age and
    /// lost unkept isn't in it, and an entry that guard never sized is,
    /// one in use or too young to offer then, or one a survey a stop
    /// cut short never reached, where `began` is of that survey.
    pub fn after_a_guard_surveyed(&mut self, began: f64) {
        self.unkept = self.read_of.map(|after| Unkept {
            after,
            until: began,
            walked: 0,
        });
    }

    /// How many entries were walked again since the guard started that
    /// the guard before it had sized and not kept, said once: none after
    /// the first asking, and none where nothing was counted.
    pub fn unkept_walked(&mut self) -> Option<usize> {
        self.unkept.take().map(|unkept| unkept.walked)
    }

    /// Keeps the record in `state` at the wall time `wall` where it's
    /// due: it differs from what the file holds, and this guard last
    /// kept it [`KEEP_EVERY`] ago or never has. Whether it was kept.
    ///
    /// # Errors
    ///
    /// When the file can't be written, which leaves it due.
    pub fn keep(&mut self, state: &Path, wall: f64) -> io::Result<bool> {
        if self
            .kept_at
            .is_some_and(|at| (wall - at).abs() < KEEP_EVERY)
        {
            return Ok(false);
        }
        let digest = self.digest();
        if self.held == Some(digest) {
            return Ok(false);
        }
        self.save(state)?;
        self.held = Some(digest);
        self.kept_at = Some(wall);
        Ok(true)
    }

    /// What the record comes to, to tell whether the file holds it
    /// without holding a second copy of it.
    fn digest(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        for (path, known) in &self.known {
            path.hash(&mut hasher);
            known.stamp.to_bits().hash(&mut hasher);
            known.size.hash(&mut hasher);
            known.walked.to_bits().hash(&mut hasher);
        }
        for (path, written) in self.young.kept() {
            path.hash(&mut hasher);
            written.to_bits().hash(&mut hasher);
        }
        hasher.finish()
    }

    /// Keeps the record in the state folder `state`, whole, for the guard
    /// after a restart. A path that isn't UTF-8 has no place in the file,
    /// so its entry is only walked again then.
    pub fn save(&self, state: &Path) -> io::Result<()> {
        let sizes = self
            .known
            .iter()
            .filter_map(|(path, known)| {
                Some(Kept {
                    path: path.to_str()?.to_owned(),
                    stamp: known.stamp,
                    size: known.size,
                    walked: known.walked,
                })
            })
            .collect();
        let young = self
            .young
            .kept()
            .filter_map(|(path, written)| Some((path.to_str()?.to_owned(), written)))
            .collect();
        let record = Record {
            version: VERSION,
            sizes,
            young,
            surveyed: Some(self.now),
        };
        crate::state::save(&state.join(FILE), &record)
    }

    /// Starts a survey at `now`, in wall seconds, choosing which sizes it
    /// walks again for their age: those walked more than six hours ago,
    /// oldest first, a tenth of the record at most, with a minute to do it.
    pub fn began(&mut self, now: f64) {
        self.now = now;
        self.left = REMEASURE_FOR;
        let mut old: Vec<_> = self
            .known
            .iter()
            .filter(|(_, known)| now - known.walked > REMEASURE_AFTER)
            .collect();
        old.sort_by(|(_, one), (_, other)| one.walked.total_cmp(&other.walked));
        let most = self.known.len().div_ceil(REMEASURE_SHARE);
        self.due = old
            .into_iter()
            .take(most)
            .map(|(path, _)| path.clone())
            .collect();
    }

    /// Whether an earlier survey sized `path` at `stamp`, as it does only
    /// what it offers.
    pub(crate) fn sized_at(&self, path: &Path, stamp: f64) -> bool {
        (self.known.get(path)).is_some_and(|known| known.stamp.to_bits() == stamp.to_bits())
    }

    /// What an earlier survey sized `path` as at `stamp`, where one did,
    /// walking nothing, whatever its size's age: asked for, so the
    /// record keeps it.
    pub(crate) fn known_at(&mut self, path: &Path, stamp: f64) -> Option<u64> {
        self.asked.insert(path.to_owned());
        let known = self.known.get(path)?;
        (known.stamp.to_bits() == stamp.to_bits()).then_some(known.size)
    }

    /// What `path`, stamped `stamp`, holds: known when an earlier survey
    /// sized it at that stamp, `measure`d otherwise, as is one whose size
    /// is due again for its age while the survey has time for it. A stamp
    /// that isn't finite is never known, as the entry may be changing.
    /// What a walk a stop cut short gave, which `measure` answers as none,
    /// counted only part of the entry, so it's kept nowhere and counts as
    /// nothing.
    pub(crate) fn of(
        &mut self,
        path: &Path,
        stamp: f64,
        measure: impl FnOnce() -> Option<u64>,
    ) -> u64 {
        self.asked.insert(path.to_owned());
        let again = self.due.remove(path) && !self.left.is_zero();
        let known = self
            .known
            .get(path)
            .filter(|known| known.stamp.to_bits() == stamp.to_bits())
            .copied();
        if let Some(known) = known
            && !again
        {
            return known.size;
        }
        self.walked += 1;
        if let Some(unkept) = &mut self.unkept
            && known.is_none()
            && stamp > unkept.after
            && stamp <= unkept.until
        {
            unkept.walked += 1;
        }
        let began = Instant::now();
        let measured = measure();
        // Only a walk again for age spends the time for it: a changed
        // entry is walked however long it takes, as before any was known.
        if known.is_some() {
            self.left = self.left.saturating_sub(began.elapsed());
        }
        match measured {
            Some(size) if stamp.is_finite() => {
                let walked = self.now;
                self.known.insert(
                    path.to_owned(),
                    Known {
                        stamp,
                        size,
                        walked,
                    },
                );
                size
            }
            Some(size) => {
                self.known.remove(path);
                size
            }
            None => {
                self.known.remove(path);
                0
            }
        }
    }

    /// Forgets every entry the survey just ended never asked for, gone or
    /// no longer offered, so what's kept is only what the next may ask.
    pub fn ended(&mut self) {
        let asked = std::mem::take(&mut self.asked);
        self.known.retain(|path, _| asked.contains(path));
        self.young.ended();
    }
}

/// When anything near the top of `path` last changed, or, for a folder
/// that is a Btrfs subvolume of its own holding no other, when anything
/// in it did, at any depth, as the subvolume's record says
/// (`subvolume::whole`): one question, where the listing below read
/// every folder two levels down of each of 1,690 work trees a survey
/// then spared.
///
/// Any other is listed: the newest change time of the entry and of the
/// folders one and two levels below it that a walk goes into, its own
/// filesystem and any writable subvolume `pool::within` lets through,
/// each such subvolume dated whole by its record where one says so, or
/// a plain file's own. A file made, renamed or deleted
/// in any of those folders moves it, as does a write to a plain file; a
/// write to a file already in a folder doesn't, nor a change three levels
/// down or deeper. Cargo writes each new file of a target in a profile's
/// `deps`, `build`, `incremental` or `.fingerprint`, two levels down, so a
/// target is stamped in a few dozen reads rather than a walk of 100,000
/// files. Not a number when the entry or a folder in reach can't be read,
/// or when the newest change is too recent to tell from one to come.
///
/// It lists folders by path, so a folder swapped for a link between its
/// check and its listing is followed. That's safe only over folders the
/// guard's own account, or root, alone writes, as every source that sizes
/// is today; a source over a folder other accounts write would need it
/// read through `anchor`'s no-follow opens instead.
pub fn stamp(path: &Path) -> f64 {
    if let Some(changed) = crate::subvolume::whole(path) {
        return changed;
    }
    let read = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(f64::NAN, |since| since.as_secs_f64());
    let Ok(meta) = fs::symlink_metadata(path) else {
        return f64::NAN;
    };
    let mut newest = changed(&meta);
    if meta.is_dir() {
        // Each folder goes with its own device, as in the walk, so a
        // subvolume is judged once, where the device changes.
        let mut level = vec![(path.to_owned(), meta.dev())];
        for _ in 0..STAMP_DEPTH {
            let mut deeper = Vec::new();
            for (dir, device) in level {
                let Ok(entries) = fs::read_dir(&dir) else {
                    return f64::NAN;
                };
                for entry in entries {
                    let Ok(entry) = entry else {
                        return f64::NAN;
                    };
                    if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                        continue;
                    }
                    // A folder gone since it was listed changed the one
                    // listing it, whose own time says so.
                    let Ok(meta) = entry.metadata() else { continue };
                    // A walk goes into a writable subvolume, as a tree a
                    // broker clones is, but no other filesystem, so its
                    // size holds nothing a mount changed.
                    let path = entry.path();
                    if meta.dev() != device {
                        if !crate::pool::within(&dir, &path) {
                            continue;
                        }
                        // A work tree under a root of them: its record
                        // says more than its listing would, unread.
                        if let Some(whole) = crate::subvolume::whole(&path) {
                            if whole.is_nan() {
                                return f64::NAN;
                            }
                            newest = newest.max(whole);
                            continue;
                        }
                    }
                    newest = newest.max(changed(&meta));
                    deeper.push((path, meta.dev()));
                }
            }
            level = deeper;
        }
    }
    if newest <= read - SETTLED {
        newest
    } else {
        f64::NAN
    }
}

/// When an entry last changed, in wall seconds.
fn changed(meta: &fs::Metadata) -> f64 {
    crate::units::wall(meta.ctime(), meta.ctime_nsec())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A record of one entry and one too young to offer.
    fn record(known: Known, written: f64) -> Sizes {
        let mut sizes = Sizes::default();
        sizes.known.insert(PathBuf::from("/t/target"), known);
        sizes.young.keep(PathBuf::from("/q/tmp/lab"), written);
        sizes
    }

    #[test]
    fn whatever_the_file_keeps_of_a_record_changes_what_it_comes_to() {
        let known = Known {
            stamp: 1.0,
            size: 2,
            walked: 3.0,
        };
        let same = record(known, 4.0).digest();
        assert_eq!(
            record(known, 4.0).digest(),
            same,
            "one record came to two things, so every survey would keep it"
        );
        let others = [
            (
                "stamp",
                record(
                    Known {
                        stamp: 1.5,
                        ..known
                    },
                    4.0,
                ),
            ),
            ("size", record(Known { size: 5, ..known }, 4.0)),
            (
                "walk",
                record(
                    Known {
                        walked: 3.5,
                        ..known
                    },
                    4.0,
                ),
            ),
            ("young entry's write", record(known, 4.5)),
        ];
        for (what, other) in others {
            assert_ne!(
                other.digest(),
                same,
                "a record with another {what} came to the same, so it would never be kept"
            );
        }
        let mut more = record(known, 4.0);
        more.known.insert(PathBuf::from("/t/other"), known);
        assert_ne!(more.digest(), same, "an entry more came to the same");
        let mut moved = Sizes::default();
        moved.known.insert(PathBuf::from("/t/other"), known);
        moved.young.keep(PathBuf::from("/q/tmp/lab"), 4.0);
        assert_ne!(
            moved.digest(),
            same,
            "the same size of another entry came to the same"
        );
    }
}
