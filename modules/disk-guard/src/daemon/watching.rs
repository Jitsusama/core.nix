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
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::PoisonError;
use std::{fs, io};

/// The pool the folder `path` lies on, as `lookup` says it. A path
/// that isn't there, or is no folder, lies on none. One that can't
/// be looked up is an error: a device that fails says so of its
/// folders as readily as of its room, and nothing then says the
/// folder has left its disk.
fn lies_on(path: &Path, lookup: impl Fn(&Path) -> io::Result<u64>) -> io::Result<Option<u64>> {
    let found = fs::metadata(path).and_then(|meta| {
        if meta.is_dir() {
            lookup(path).map(Some)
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

/// Whether the disk `device` may be the one mounted at `at` still,
/// as `lookup` says that place now. Not where it answers as another
/// disk: the one held has gone from there, and held on, its row
/// would say the other's room for as long as a folder under it
/// failed to look up. A place that won't answer says nothing of it.
fn still_at(at: &Path, device: u64, lookup: impl Fn(&Path) -> io::Result<u64>) -> bool {
    !lookup(at).is_ok_and(|now| now != device)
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

/// The pool the image `file` lies on, which a disk of the pool
/// `device` that lives in it frees as it frees its own, as `lookup`
/// says it of the file: none where that is the disk's own pool. An
/// image that can't be looked up backs nothing the guard counts,
/// and the line to say of it is the error: unsaid, the disk's
/// passes freed a disk the guard never weighed, with nothing to
/// tell why.
fn backed_by(
    file: &Path,
    device: u64,
    lookup: impl Fn(&Path) -> io::Result<u64>,
) -> Result<Option<u64>, String> {
    let backing = lookup(file).map_err(|error| {
        format!(
            "{WARNING_LEVEL}disk-guard: the image {} couldn't be looked up, so what \
             the disk in it frees is counted for that disk alone: {error}",
            crate::quoted(file)
        )
    })?;
    Ok((backing != device).then_some(backing))
}

/// Where the filesystem holding the folder `real`, the pool
/// `device`, is mounted: the highest directory above it still on
/// that pool as `lookup` says each, which is how a person knows the
/// disk, so a Btrfs pool is named by its topmost mount rather than
/// by whichever subvolume a source lies in. `real` names the folder
/// with every link in its path followed.
fn mounted(real: &Path, device: u64, lookup: impl Fn(&Path) -> io::Result<u64>) -> PathBuf {
    let mut top = real.to_owned();
    while let Some(above) = top.parent()
        && lookup(above).is_ok_and(|above| above == device)
    {
        top = above.to_owned();
    }
    top
}

impl Guard {
    /// The pool `path` lies on, as the step's thread looks it up
    /// at each look the guide lists as held beside a folder's
    /// first: held as out for as long as the look is, as that one
    /// and the step's measures are. The looks it lists as held by
    /// nothing ask the machine themselves. A look that won't answer holds the
    /// step where it is made, and held as out by nothing, the
    /// heartbeat's thread stamped the status of a guard that did
    /// nothing.
    pub(super) fn lies(&self, path: &Path) -> io::Result<u64> {
        held_as_out(&self.beaten, (path, Asking::Place), || (self.lookup)(path))
    }

    /// Where the disk `device` a folder at `path` is first watched
    /// on is mounted, and the pool that backs it, each look held
    /// as out as the folder's first is. Which image it lives in
    /// and where its links lead are one asking of the folder,
    /// read through it. Every look after is an asking of what it
    /// asks, since each may be of another disk: the image, the
    /// folder its links lead to, and each directory above that.
    /// Held as one asking of the folder, one that didn't answer
    /// was said as a folder that had, and one that then failed
    /// as having answered.
    ///
    /// The folder is its own disk's name where its links can't
    /// be followed, where they lead to a name no line may say
    /// (`crate::sayable`), and where what they lead to isn't found on
    /// the disk: links followed twice may lead to two places,
    /// and a walk up from the second names the disk by a
    /// directory of another. A look above that fails ends the
    /// walk below the mount, which is said, since that name
    /// stays for as long as the disk is watched.
    fn first_watched(&self, path: &Path, device: u64) -> (PathBuf, Option<u64>) {
        let mut image = None;
        let real = held_as_out(&self.beaten, (path, Asking::Place), || {
            image = crate::pool::image_of(path);
            fs::canonicalize(path)
        });
        let backing = image.and_then(|file| {
            let backing = backed_by(&file, device, |file| self.lies(file));
            backing.unwrap_or_else(|unread| {
                say!("{unread}");
                None
            })
        });
        let found = |real: &PathBuf| {
            crate::sayable(real) && (real == path || self.lies(real).is_ok_and(|on| on == device))
        };
        let Some(real) = real.ok().filter(found) else {
            return (path.to_owned(), backing);
        };
        let failed = std::cell::Cell::new(None);
        let at = mounted(&real, device, |above| {
            let looked = self.lies(above);
            if let Err(error) = &looked {
                failed.set(Some(format!(
                    "{} couldn't be looked up: {error}",
                    above.display()
                )));
            }
            looked
        });
        if let Some(failed) = failed.take() {
            let named = at.display();
            say!(
                "{WARNING_LEVEL}disk-guard: {named} names its disk, whose mount may lie above \
                 it: {failed}"
            );
        }
        (at, backing)
    }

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
            let lookup = &*self.lookup;
            let looked = held_as_out(&self.beaten, (path, Asking::Place), || {
                lies_on(path, lookup)
            });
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
                        disk.is_some_and(|disk| still_at(&disk.path, *device, |at| self.lies(at)))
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
                let (at, backing) = self.first_watched(path, device);
                let rest = self.emptied_before(tick, &at);
                Watched {
                    path: at,
                    band: Band::Healthy,
                    fill: Fill::default(),
                    space: None,
                    rest,
                    backing,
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
        // Where each folder lay at this watch is what a step
        // that goes out behind the heartbeat's thread says a
        // folder's disk by.
        let lay = seen.values().map(|seen| (seen.path.as_path(), &seen.under));
        beaten.lay.watched(lay);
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
    use super::{Asking, backed_by, lies_on, mounted, still_at};
    use crate::band::{Band, Space};
    use crate::clock::Tick;
    use crate::config::{Dedupe, Garbage, System};
    use crate::daemon::tests::{looks_of, watched_at};
    use crate::daemon::unmeasured::Missing;
    use crate::pool::pool;
    use crate::socket::Reply;
    use std::fs;
    use std::io::{self, BufRead, BufReader, Write};
    use std::os::unix::fs::symlink;
    use std::os::unix::net::UnixListener;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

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
        let found = |name: &str| lies_on(&at(name), pool).map_err(|_| "unread");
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
            still_at(home.path(), here, pool),
            still_at(home.path(), here.wrapping_add(1), pool),
            still_at(&home.path().join("gone"), here, pool),
        ];
        assert_eq!(
            held,
            [true, false, true],
            "a disk isn't held where it answers still, is held where another does, or \
             isn't where nothing answers"
        );
    }

    // A disk is named by the topmost directory above its folder
    // still on it, each asked once and in turn: the walk ends
    // below the first on another disk, below the first that
    // can't be looked up, and at the root, past which nothing is
    // asked. Run on past another disk's directory, a pool was
    // named by a mount of another's.
    #[test]
    fn a_disk_is_named_by_the_topmost_directory_above_its_folder_still_on_it() {
        let real = Path::new("/mnt/pool/home/cache");
        let walk = |answers: &dyn Fn(&Path) -> io::Result<u64>| {
            let asked = std::cell::RefCell::new(Vec::new());
            let top = mounted(real, 7, |above| {
                asked.borrow_mut().push(above.to_owned());
                answers(above)
            });
            (top, asked.into_inner())
        };
        let other = walk(&|above| Ok(if above == Path::new("/mnt") { 8 } else { 7 }));
        let failed = walk(&|above| match above.to_str() {
            Some("/mnt/pool") => Err(io::Error::other("stale")),
            _ => Ok(7),
        });
        let paths = |paths: &[&str]| paths.iter().map(PathBuf::from).collect::<Vec<_>>();
        let above = paths(&["/mnt/pool/home", "/mnt/pool", "/mnt", "/"]);
        assert_eq!(
            [other, failed, walk(&|_| Ok(7))],
            [
                (PathBuf::from("/mnt/pool"), above[..3].to_vec()),
                (PathBuf::from("/mnt/pool/home"), above[..2].to_vec()),
                (PathBuf::from("/"), above.clone()),
            ],
            "a disk wasn't named by the directory below the first above its folder \
             that lies on another disk, or that can't be looked up, or by the root \
             where every directory above is on it; or a directory was asked twice, \
             out of turn, or past where the walk ends"
        );
    }

    // A disk that lives in an image frees the disk its image
    // lies on, which is asked of the image and no other path. One
    // on the disk's own pool backs nothing, and one that can't be
    // looked up backs nothing that is counted, with a line that
    // names it and says why: swallowed, the guard freed a disk it
    // never weighed and nothing told of it.
    #[test]
    fn a_disks_image_backs_it_by_the_pool_the_image_itself_lies_on() {
        let image = Path::new("/var/lib/builds\n.img");
        let asked = std::cell::RefCell::new(Vec::new());
        let backs = |answer: io::Result<u64>| {
            let answer = std::cell::Cell::new(Some(answer));
            backed_by(image, 7, |file| {
                asked.borrow_mut().push(file.to_owned());
                answer.take().unwrap()
            })
        };
        let unread = backs(Err(io::Error::other("stale"))).unwrap_err();
        assert_eq!(
            (backs(Ok(8)), backs(Ok(7)), asked.into_inner()),
            (Ok(Some(8)), Ok(None), vec![image.to_owned(); 3]),
            "an image on another pool didn't back its disk by that pool, or one on \
             the disk's own did; or another path than the image was asked"
        );
        let warns = crate::WARNING_LEVEL;
        assert!(
            unread.starts_with(&format!(
                "{warns}disk-guard: the image \"/var/lib/builds\\n.img\" couldn't be looked up, "
            )) && unread.ends_with(" is counted for that disk alone: stale"),
            "an image that couldn't be looked up wasn't said as one, by its name on \
             one line, with what that means and why: {unread:?}"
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

    // Every look the step makes for the disk a folder lies on is
    // made with the step held as out, as the first of a folder is:
    // where a disk first watched is mounted, each folder above it
    // asked in turn, and whether a disk whose folder fails its
    // lookup is mounted where it was. Held as out by nothing, a
    // look that didn't answer left the heartbeat's thread stamping
    // the status of a guard that did nothing.
    #[test]
    fn every_look_for_a_folders_disk_is_made_with_the_step_held_as_out() {
        let home = tempfile::tempdir().unwrap();
        let scratch = home.path().join("scratch");
        let mut guard = crate::daemon::tests::watching(home.path());
        let real = fs::canonicalize(&scratch).unwrap();
        let looks = looks_of(&mut guard);
        let tick = Tick {
            wall: 0.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        guard.watch(&tick);
        let first = std::mem::take(&mut *looks.lock().unwrap());
        let mounted: Vec<PathBuf> = guard
            .watched
            .values()
            .map(|disk| disk.path.clone())
            .collect();
        fs::remove_dir(&scratch).unwrap();
        symlink(&scratch, &scratch).unwrap();
        guard.watch(&tick);
        // A hold left standing would hide a look held by nothing:
        // what the seam reads is whether any asking of the step's
        // is out, so every look after it would read as held.
        let let_go = !guard.beaten.lock().unwrap().waits();
        let again = std::mem::take(&mut *looks.lock().unwrap());
        let of_it = |path: &PathBuf| *path == scratch || real.starts_with(path);
        let above = first.iter().filter(|(path, _)| of_it(path)).count();
        let begun = first.first().is_some_and(|(path, _)| *path == scratch);
        let unheld = |looks: &[(PathBuf, bool)]| looks.iter().filter(|(_, held)| !held).count();
        let asked = |looks: &[(PathBuf, bool)]| -> Vec<PathBuf> {
            looks.iter().map(|(path, _)| path.clone()).collect()
        };
        assert_eq!(
            (begun, above == first.len(), above >= 2, unheld(&first)),
            (true, true, true, 0),
            "a disk first watched wasn't looked up at its folder first and then above \
             it alone, or a look was made with the step held as out by nothing: \
             {first:?}"
        );
        assert_eq!(
            (asked(&again), unheld(&again), guard.watched.len(), let_go),
            (mounted, 0, 1, true),
            "a disk whose folder failed its lookup wasn't asked where it was mounted, \
             and that alone, or was asked with the step held as out by nothing, or \
             wasn't held; or the step was held as out still, its looks made"
        );
    }

    // The place a folder's links lead to is asked through the
    // door before the walk above it: links followed twice may
    // lead to two places. The folder names its own disk, with
    // no directory above asked, where that place isn't found on
    // the disk or has a name no line may say. Walked up from
    // there, the disk was named by a directory of another, and
    // a name holding a line break wrote a line of its own.
    #[test]
    fn a_linked_folder_names_its_disk_where_its_links_lead_off_it_or_to_no_sayable_name() {
        let named = |target: &str, off: bool| {
            let home = tempfile::tempdir().unwrap();
            let (scratch, led) = (home.path().join("scratch"), home.path().join(target));
            let mut guard = crate::daemon::tests::watching(home.path());
            fs::create_dir(&led).unwrap();
            fs::remove_dir(&scratch).unwrap();
            symlink(&led, &scratch).unwrap();
            let real = fs::canonicalize(&led).unwrap();
            let asked = Arc::new(Mutex::new(Vec::new()));
            let (looked, leads) = (Arc::clone(&asked), real.clone());
            guard.lookup_with(Arc::new(move |path| {
                looked.lock().unwrap().push(path.to_owned());
                let on = pool(path)?;
                Ok(if off && path == leads {
                    on.wrapping_add(1)
                } else {
                    on
                })
            }));
            guard.watch(&crate::daemon::put_off::tests::at(0.0));
            let by_folder = guard.watched.values().any(|disk| disk.path == scratch);
            let asked = std::mem::take(&mut *asked.lock().unwrap());
            let above = asked.iter().any(|look| *look != scratch && *look != real);
            (by_folder, asked.contains(&real), above)
        };
        assert_eq!(
            [
                named("led", false),
                named("led", true),
                named("le\nd", false)
            ],
            [
                (false, true, true),
                (true, true, false),
                (true, false, false)
            ],
            "a folder whose links lead onto its disk named it, or the place they lead \
             to wasn't asked, or no directory above was; or one whose links lead off \
             the disk, or to a name holding a line break, didn't name its disk, or a \
             directory above was asked, or the unsayable place was"
        );
    }

    // The looks a step makes for a disk beside those of its watch
    // go through the one door, each held as out: the store's disk
    // as its generations, its garbage, its floor and its dedupe
    // are judged, the disk an account's collecting pass is asked
    // for, the disks of the guard's state and of a resting pass's
    // folder, and the disk of each path the machine's guard says
    // it collects on. Held as out by nothing, one that didn't
    // answer left the heartbeat's thread stamping the status of a
    // guard held there.
    #[test]
    fn the_looks_a_step_makes_beside_its_watch_are_held_as_out_as_those_are() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = crate::daemon::tests::watching(home.path());
        let looks = looks_of(&mut guard);
        let took = || std::mem::take(&mut *looks.lock().unwrap());
        let tick = Tick {
            wall: 0.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        let (store, state) = (guard.config.nix.store.clone(), guard.state().to_owned());
        fs::create_dir_all(&state).unwrap();
        guard.config.nix.profiles = Some(home.path().join("profiles"));
        drop(guard.generation_offers(&tick));
        drop(guard.garbage_offers(&tick));
        drop(guard.collect(&tick, home.path(), Band::Filling));
        guard.min_free = Some((0.0, Some(1), 0));
        guard.nix_floor();
        let alone = took();
        drop(guard.probe(home.path()));
        let probed = took();
        guard.config.system = Some(System {
            garbage: Garbage::default(),
            dedupe: Dedupe::default(),
            boot: home.path().join("boot"),
        });
        guard.store();
        guard.dedupe(&tick, false, false).unwrap();
        let systems = took();
        // The machine's guard, which answers one asker that the
        // home is collected on. It is joined by nothing: a beat
        // that asked it nothing fails by the looks below, where a
        // join waited on that asker without end.
        let socket = home.path().join("socket");
        let listener = UnixListener::bind(&socket).unwrap();
        let collects = Reply::Collects(vec![home.path().to_owned()]);
        let mut collects = serde_json::to_vec(&collects).unwrap();
        collects.push(b'\n');
        std::thread::spawn(move || {
            let (mut asker, _) = listener.accept().unwrap();
            BufReader::new(&asker)
                .read_line(&mut String::new())
                .unwrap();
            asker.write_all(&collects).unwrap();
        });
        guard.system = Some(socket);
        let nowhere = watched_at("/one", Band::Healthy, None);
        guard.watched.insert(1, nowhere);
        guard.heartbeat();
        let held = |folders: &[&Path]| -> Vec<(PathBuf, bool)> {
            let held = |folder: &&Path| (folder.to_path_buf(), true);
            folders.iter().map(held).collect()
        };
        let home = home.path();
        let resting = [state.as_path(), home];
        let resting = &resting[..if cfg!(target_os = "linux") { 2 } else { 0 }];
        assert_eq!(
            (alone, probed, systems, took()),
            (
                held(&[&store, &store, home, &store]),
                held(resting),
                held(&[&store, &store]),
                held(&[home])
            ),
            "a look for the store's disk, for the disk a collecting pass is asked \
             for, for a resting pass's disks or for one the machine's guard \
             collects on wasn't made, or was made with the step held as out by \
             nothing"
        );
    }

    // A watch notes which watched disk each folder lay on, and
    // a pass's probe, made on Linux alone, which one the guard's
    // state does: what a step that goes out behind the
    // heartbeat's thread says a folder's disk by. Noted by
    // neither, a folder was on a silent disk by its path alone,
    // as every folder is on one mounted at the root.
    #[test]
    fn a_watch_and_a_probe_note_which_disk_a_folder_and_the_state_lie_on() {
        let home = tempfile::tempdir().unwrap();
        let scratch = home.path().join("scratch");
        let mut guard = crate::daemon::tests::watching(home.path());
        let state = guard.state().to_owned();
        fs::create_dir_all(&state).unwrap();
        let tick = Tick {
            wall: 0.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        let on_its_disk = |guard: &crate::daemon::Guard, asked: (&Path, Asking)| {
            let disk = guard.watched.values().next().map(|disk| disk.path.clone());
            let beaten = guard.beaten.lock().unwrap();
            disk.is_some_and(|disk| beaten.lay.shared((&disk, Asking::Room), asked).is_some())
        };
        let (folder, written) = ((scratch.as_path(), Asking::Place), (&*state, Asking::Write));
        guard.watch(&tick);
        let watched = [on_its_disk(&guard, folder), on_its_disk(&guard, written)];
        drop(guard.probe(home.path()));
        let probed = on_its_disk(&guard, written);
        guard.watch(&tick);
        let kept = on_its_disk(&guard, written);
        let linux = cfg!(target_os = "linux");
        assert_eq!(
            (watched, probed, kept),
            ([true, false], linux, linux),
            "a watch didn't note its folder as on the disk it watches there, or \
             noted the guard's state, no folder of a source's; or a pass's probe \
             didn't note the state on that disk, where one is made; or the watch \
             after let it go"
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
