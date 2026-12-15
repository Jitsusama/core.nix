//! Which disks the guard watches: every one a source's folder, or the
//! store, lies on, and each for as long as that folder is there.

use super::outage::{Told, lasted};
use super::status::{Asking, held_as_out};
use super::{Guard, Watched};
use crate::WARNING_LEVEL;
use crate::band::Band;
use crate::clock::Tick;
use crate::config::Source;
use crate::decide::Fill;
use crate::pool::pool;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::PoisonError;
use std::{fs, io};

/// The pool the folder `path` lies on. A path that isn't there, or is
/// no folder, lies on none. One that can't be looked up is an error:
/// a device that fails says so of its folders as readily as of its
/// room, and nothing then says the folder has left its disk.
fn lies_on(path: &Path) -> io::Result<Option<u64>> {
    let found = fs::metadata(path).and_then(|meta| {
        if meta.is_dir() {
            pool(path).map(Some)
        } else {
            Ok(None)
        }
    });
    match found {
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        found => found,
    }
}

/// Whether the disk `device` may be the one mounted at `at` still. Not
/// where that place answers as another disk now: the one held has
/// gone from there, and held on, its row would say the other's room
/// for as long as a folder under it failed to look up. A place that
/// won't answer says nothing of it.
fn still_at(at: &Path, device: u64) -> bool {
    !pool(at).is_ok_and(|now| now != device)
}

impl Watched {
    /// Says of the folders on it at `tick` that one can't be looked
    /// up, `unfound` naming the first with why, as that begins and a
    /// day on, and once none has failed for a minute, which a folder
    /// that went brings as one found does: held with a measure that
    /// reads, the disk looks as any other, and nothing else says its
    /// folders went unread.
    fn looked_up(&mut self, tick: &Tick, unfound: Option<&str>) {
        let disk = self.path.display();
        let Some(why) = unfound else {
            if let Some(over) = self.lookups.read(tick) {
                say!(
                    "disk-guard: looking up the folders on {disk} fails no longer: {}",
                    lasted(&over, "step")
                );
            }
            return;
        };
        match self.lookups.failed(tick, why) {
            None => {}
            Some(Told::Begins) => say!(
                "{WARNING_LEVEL}disk-guard: looking up {why}; {disk} stays watched as the \
                 disk it lay on"
            ),
            Some(Told::Lasts { since, failed, .. }) => say!(
                "{WARNING_LEVEL}disk-guard: looking up {why}; {disk} stays watched as the \
                 disk it lay on, {failed} steps since {}",
                crate::clock::stamp(since)
            ),
        }
    }

    /// Says in one line that it is watched no longer, where a lookup
    /// of its folders or a measure of it failed and nothing has said
    /// that over: the last said of it was that it stays, and its row
    /// is gone. A warning as those were, since it goes with something
    /// failing, and one who reads the warnings would end on a disk
    /// that stays. It is named by where it was watched: another disk
    /// may answer there, and be watched there, by now. What failed is
    /// said as still open, not as why it went: a folder removed takes
    /// its disk as a device lost does. What its beats couldn't
    /// measure since the last write, in `missing`, is counted in a
    /// measure's outage still open, and said in a line of its own
    /// where none is.
    fn goes(&mut self, missing: &mut super::unmeasured::Missing, read: Option<super::Moment>) {
        let unfound = self.lookups.ends();
        let unfound = unfound.map(|over| {
            let lasted = lasted(&over, "step");
            format!("looking up its folders, {lasted}")
        });
        let unmeasured = self.went_unmeasured(missing, read);
        let said: Vec<String> = unfound.into_iter().chain(unmeasured).collect();
        if !said.is_empty() {
            say!(
                "{WARNING_LEVEL}disk-guard: the disk watched at {} is watched no longer, \
                 with failures still open: {}",
                self.path.display(),
                said.join("; ")
            );
        }
        if let Some(missed) = missing.went(&self.path) {
            let path = self.path.display();
            say!("{WARNING_LEVEL}disk-guard: measuring {path}: {missed}");
        }
    }
}

/// Where the filesystem holding `path`, the pool `device`, is mounted:
/// the highest directory above it still on that pool, which is how a
/// person knows the disk, so a Btrfs pool is named by its topmost mount
/// rather than by whichever subvolume a source lies in. Failing that,
/// `path` itself.
fn mounted(path: &Path, device: u64) -> PathBuf {
    let Ok(mut top) = fs::canonicalize(path) else {
        return path.to_owned();
    };
    while let Some(above) = top.parent()
        && pool(above).is_ok_and(|above| above == device)
    {
        top = above.to_owned();
    }
    top
}

impl Guard {
    /// Notes every filesystem a source or the store lies on, keeping what
    /// was seen of those already watched, and those whose folder can't
    /// be looked up at this step. A user daemon watches the store
    /// when it looks after an account's generations, which free it.
    pub(super) fn watch(&mut self, tick: &Tick) {
        let mut seen: BTreeMap<u64, Watched> = BTreeMap::new();
        let lay_on: BTreeMap<PathBuf, u64> = self
            .watched
            .iter_mut()
            .flat_map(|(device, watched)| {
                let under = std::mem::take(&mut watched.under);
                under.into_iter().map(move |path| (path, *device))
            })
            .collect();
        let mut unfound: BTreeMap<u64, String> = BTreeMap::new();
        let store = (self.config.system.is_some() || self.config.nix.profiles.is_some())
            .then_some(self.config.nix.store.as_path());
        for path in self
            .config
            .sources
            .values()
            .flat_map(Source::under)
            .chain(store)
        {
            // Each look is held as out, as the step's measures are: a
            // folder that won't be looked up holds the step here,
            // before it has measured any disk, and held as out by
            // nothing that guard read as at work, the disk above the
            // folder answering the heartbeat's thread all the while.
            let looked = held_as_out(&self.beaten, (path, Asking::Place), || lies_on(path));
            // A folder that can't be looked up is held to lie where it
            // last did, so its disk stays watched with all that is
            // held of it, and the step's measure says what the disk
            // itself answers.
            let device = match looked {
                Ok(Some(device)) => device,
                Ok(None) => continue,
                Err(error) => {
                    let held = lay_on.get(path).copied().filter(|device| {
                        let disk = seen.get(device).or_else(|| self.watched.get(device));
                        disk.is_some_and(|disk| still_at(&disk.path, *device))
                    });
                    let Some(device) = held else { continue };
                    unfound
                        .entry(device)
                        .or_insert_with(|| format!("{}: {error}", path.display()));
                    device
                }
            };
            if let Some(watched) = seen.get_mut(&device) {
                watched.under.insert(path.to_owned());
                continue;
            }
            let mut watched = self.watched.remove(&device).unwrap_or_else(|| {
                let at = mounted(path, device);
                let rest = self.emptied_before(tick, &at);
                Watched {
                    path: at,
                    band: Band::Healthy,
                    fill: Fill::default(),
                    space: None,
                    rest,
                    backing: crate::pool::backed_by(path),
                    reach: None,
                    measured_since: false,
                    left: None,
                    read: super::Moment::default(),
                    unmeasured: super::unmeasured::Failing::default(),
                    under: BTreeSet::new(),
                    lookups: super::outage::Outage::default(),
                }
            });
            watched.under.insert(path.to_owned());
            seen.insert(device, watched);
        }
        for (device, watched) in &mut seen {
            watched.looked_up(tick, unfound.get(device).map(String::as_str));
        }
        // What is left went. The beats' record is had behind no
        // more than a beat's write, as at each write of the status.
        let mut beaten = self.beaten.lock().unwrap_or_else(PoisonError::into_inner);
        for watched in self.watched.values_mut() {
            let read = beaten.read_of(&watched.path);
            watched.goes(&mut beaten.missed, read);
            // Its row goes with it, where no disk is watched there
            // now: left until the step's write, a beat before it, or
            // after one that failed, measured the place again and
            // its failure was said as a second going.
            if !seen.values().any(|seen| seen.path == watched.path) {
                beaten.forgets(&watched.path);
            }
        }
        drop(beaten);
        // A guard started with spent builds unjudged knows only that some
        // disk holds them, so every disk it watches judges its own again;
        // a disk no longer watched has none left here to judge.
        if self.memory.spent_due && self.spent_on.is_empty() {
            self.spent_on = seen.keys().copied().collect();
        }
        self.spent_on.retain(|device| seen.contains_key(device));
        self.memory.spent_due = !self.spent_on.is_empty();
        self.watched = seen;
    }
}

#[cfg(test)]
mod tests {
    use super::{lies_on, still_at};
    use crate::band::{Band, Space};
    use crate::clock::Tick;
    use crate::daemon::tests::watched_at;
    use crate::daemon::unmeasured::Missing;
    use crate::pool::pool;
    use std::fs;
    use std::io;
    use std::os::unix::fs::symlink;
    use std::path::{Path, PathBuf};

    // Which lookups say a folder is gone and which that it couldn't be
    // looked up is the whole of what keeps a disk watched: gone, it
    // lies on no disk; unread, it is held to lie where it did.
    #[test]
    fn a_folder_lies_on_a_disk_on_none_or_cant_be_looked_up() {
        let home = tempfile::tempdir().unwrap();
        let at = |name: &str| home.path().join(name);
        fs::create_dir(at("folder")).unwrap();
        fs::write(at("file"), "").unwrap();
        symlink(at("loop"), at("loop")).unwrap();
        let found = |name: &str| lies_on(&at(name)).map_err(|_| "unread");
        let here = pool(home.path()).unwrap();
        assert_eq!(
            ["folder", "gone", "file", "file/under", "loop"].map(found),
            [Ok(Some(here)), Ok(None), Ok(None), Ok(None), Err("unread")],
            "a folder isn't on its disk, one that is gone, is a file or lies under a \
             file is on some disk, or one that can't be looked up is taken for gone"
        );
    }

    // A disk held for a folder that can't be looked up is measured at
    // where it was mounted: once another disk answers there, the one
    // held has gone, and what can't be asked says nothing either way.
    #[test]
    fn a_disk_is_held_only_while_no_other_answers_where_it_was_mounted() {
        let home = tempfile::tempdir().unwrap();
        let here = pool(home.path()).unwrap();
        let held = [
            still_at(home.path(), here),
            still_at(home.path(), here.wrapping_add(1)),
            still_at(&home.path().join("gone"), here),
        ];
        assert_eq!(
            held,
            [true, false, true],
            "a disk isn't held where it answers still, is held where another does, or \
             isn't where nothing answers"
        );
    }

    // The guard asks that at each look: a disk it holds under a
    // number that no longer answers at its mount goes, though its
    // folder still can't be looked up, where the same folder held it
    // a look before.
    #[test]
    fn a_held_disk_another_answers_for_is_watched_no_longer() {
        let home = tempfile::tempdir().unwrap();
        let (scratch, here) = (home.path().join("scratch"), pool(home.path()).unwrap());
        let mut guard = crate::daemon::tests::watching(home.path());
        let tick = Tick {
            wall: 0.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        guard.watch(&tick);
        fs::remove_dir(&scratch).unwrap();
        symlink(&scratch, &scratch).unwrap();
        guard.watch(&tick);
        let held: Vec<u64> = guard.watched.keys().copied().collect();
        let disk = guard.watched.remove(&here).unwrap();
        guard.watched.insert(here.wrapping_add(1), disk);
        guard.watch(&tick);
        assert_eq!(
            (held, guard.watched.len()),
            (vec![here], 0),
            "a disk whose folder can't be looked up isn't held, or is held still under \
             a number its mount no longer answers to"
        );
    }

    // The beats measure each disk the status they keep says, and a
    // disk that goes leaves it as it goes: its row left there until
    // the step's write, a beat before that write, or after one that
    // failed, measured the place again and said a second going. A
    // place another disk is watched at now keeps its row for that
    // write to say anew.
    #[test]
    fn a_disk_that_goes_takes_its_row_and_what_its_beats_missed_with_it() {
        let home = tempfile::tempdir().unwrap();
        let here = pool(home.path()).unwrap();
        let mut guard = crate::daemon::tests::watching(home.path());
        let tick = Tick {
            wall: 0.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        guard.watch(&tick);
        let mounted = guard.watched.remove(&here).unwrap().path;
        let room = Space {
            total: 100,
            free: 50,
            btrfs: None,
        };
        let places = [mounted.to_str().unwrap(), "/gone"];
        for (disk, path) in (here.wrapping_add(1)..).zip(places) {
            let watched = watched_at(path, Band::Healthy, Some(room));
            guard.watched.insert(disk, watched);
        }
        let status = guard.status(0.0);
        let said = status.filesystems.len();
        let mut beaten = guard.beaten.lock().unwrap();
        beaten.status = Some(status);
        let short = io::Error::other("short");
        // At the place another disk is watched at now too: left for
        // the write, it was told of that disk.
        for path in [Path::new("/gone"), mounted.as_path()] {
            beaten.missed.beat(path, Some(&short), 5.0);
        }
        drop(beaten);
        guard.watch(&tick);
        let beaten = guard.beaten.lock().unwrap();
        let rows = |beaten: &crate::daemon::status::Beaten| -> Vec<PathBuf> {
            let rows = beaten.status.iter().flat_map(|status| &status.filesystems);
            rows.map(|row| row.path.clone()).collect()
        };
        assert_eq!(
            (said, rows(&beaten), beaten.missed == Missing::default()),
            (2, vec![mounted], true),
            "a disk watched no longer kept its row in the status the beats measure by, \
             or took the row of a place another disk is watched at now, or left what \
             its beats missed to be told at the step's write"
        );
    }
}
