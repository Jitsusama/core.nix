//! Which disks the guard watches: every one a source's folder, or the
//! store, lies on, and each for as long as that folder is there.

mod first;
mod unheld;

use super::outage::{Told, lasted};
use super::status::{Asking, held_as_out, looked_as_out};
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
pub(super) use unheld::Unheld;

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
    fn goes(
        &mut self,
        missing: &mut super::unmeasured::Missing,
        word: (bool, Option<super::Moment>),
    ) {
        let unfound = self.lookups.ends();
        let unfound = unfound.map(|over| {
            let lasted = lasted(&over, "step");
            format!("looking up its folders, {lasted}")
        });
        let unmeasured = self.went_unmeasured(missing, word);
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

impl Guard {
    /// The pool `path` lies on, as the step's thread looks it up
    /// at each look the README lists as held beside a folder's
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
    /// as having answered. What names the disk, and what is said
    /// of a name that may lie below its mount or of an image
    /// that can't be looked up, is `first`'s to work out.
    fn first_watched(&self, path: &Path, device: u64) -> (PathBuf, Option<u64>) {
        let mut image = None;
        let real = held_as_out(&self.beaten, (path, Asking::Place), || {
            image = (self.image)(path);
            fs::canonicalize(path)
        });
        let backing = image.and_then(|file| {
            let backing = first::backed_by((path, &file), device, |file| self.lies(file));
            backing.unwrap_or_else(|unread| {
                say!("{unread}");
                None
            })
        });
        let (at, below) = first::named(path, real, device, |asked| self.lies(asked));
        if let Some(below) = below {
            say!("{below}");
        }
        (at, backing)
    }

    /// Notes every filesystem a source or the store lies on, keeping what
    /// was seen of those already watched, and those whose folder can't
    /// be looked up at this step. A user daemon watches the store
    /// when it looks after an account's generations, which free it.
    /// Answers what is to be said of the folders whose lookup fails
    /// with no disk held for them (`Unheld`), which a step says and a
    /// command's one look doesn't: its guard has found no folder yet,
    /// so each failing lookup of its is unheld, and the line said
    /// there told whoever ran `plan` that no disk was watched for a
    /// folder the running guard held one for.
    pub(super) fn watch(&mut self, tick: &Tick) -> Vec<String> {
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
        let mut unheld: BTreeMap<&Path, Option<String>> = BTreeMap::new();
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
            let was = (path, lay_on.contains_key(path));
            let looked = looked_as_out(&self.beaten, was, || lies_on(path, lookup));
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
                    // With no disk to hold, the failure is said of
                    // the folder itself (`Unheld`).
                    unheld.insert(path, held.is_none().then(|| error.to_string()));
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
        // A folder two sources name is looked up for each, and a
        // fault of the moment fails one look and not the other: found
        // at either, it lies on a disk watched at this step.
        let found = |path: &Path| seen.values().any(|disk| disk.under.contains(path));
        unheld.retain(|path, why| why.is_none() || !found(path));
        let unwatched = self.unheld.looked_up(tick, &unheld);
        // What is left went. The beats measure a disk by its place,
        // and one whose disk has left it is a folder of the disk
        // beneath, which a beat reads: so a read the beats' row or
        // their record says is heeded only of a disk that answers
        // at its place still, looked up before the beats' record is
        // had, and only where its going has a failure to say.
        // Heeded of any, a failing disk unmounted went as one a
        // beat had measured since. A place that won't answer isn't
        // known to hold the disk, which goes as its failure says.
        let here: BTreeSet<u64> = (self.watched.iter())
            .filter(|(_, went)| went.unmeasured_open())
            .filter(|(device, went)| self.lies(&went.path).is_ok_and(|now| now == **device))
            .map(|(device, _)| *device)
            .collect();
        // The beats' record is had behind no more than a beat's
        // write, as at each write of the status.
        let mut beaten = self.beaten.lock().unwrap_or_else(PoisonError::into_inner);
        for (device, watched) in &mut self.watched {
            let word = (here.contains(device), beaten.read_of(&watched.path));
            watched.goes(&mut beaten.missed, word);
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
        unwatched
    }
}

#[cfg(test)]
mod tests {
    use super::{Asking, lies_on, still_at};
    use crate::band::{Band, Space};
    use crate::clock::Tick;
    use crate::config::{Dedupe, Garbage, System};
    use crate::daemon::tests::{looks_answered, looks_of, watched_at};
    use crate::daemon::unmeasured::Missing;
    use crate::pool::pool;
    use crate::socket::Reply;
    use std::collections::BTreeSet;
    use std::fs;
    use std::io;
    use std::os::unix::fs::symlink;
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
        let while_held = guard.watch(&tick).len();
        let held: Vec<u64> = guard.watched.keys().copied().collect();
        let disk = guard.watched.remove(&here).unwrap();
        guard.watched.insert(here.wrapping_add(1), disk);
        // With its hold ended the folder has no disk to say its
        // lookup, so it is said of the folder from that look.
        let unheld: Vec<bool> = (guard.watch(&tick).iter())
            .map(|line| line.contains("; the guard knows no disk it lies on, "))
            .collect();
        assert_eq!(
            (held, guard.watched.len(), while_held, unheld),
            (vec![here], 0, 0, vec![true]),
            "a disk whose folder can't be looked up isn't held, or is held still under \
             a number its mount no longer answers to; or the folder's lookup was said \
             of it while its disk was held, or wasn't once the hold had ended"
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

    // The looks a disk first watched adds to its folder's own go
    // through the one door, each held as out: the image it lives
    // in, asked of the image, and the place its folder's links
    // lead to, asked once before the walk above it. Asked past
    // the door, one that didn't answer left the heartbeat's
    // thread stamping the status of a guard held there; and a
    // folder with no link, asked again as the place it leads to,
    // was looked up twice at every first watch.
    #[test]
    fn a_disk_first_watched_asks_its_image_and_where_its_links_lead_through_the_door() {
        let watched = |linked: bool| {
            let home = tempfile::tempdir().unwrap();
            // A temp folder may itself be reached through a link.
            let root = fs::canonicalize(home.path()).unwrap();
            let (scratch, led) = (root.join("scratch"), root.join("led"));
            let mut guard = crate::daemon::tests::watching(&root);
            if linked {
                fs::create_dir(&led).unwrap();
                fs::remove_dir(&scratch).unwrap();
                symlink(&led, &scratch).unwrap();
            }
            let real = fs::canonicalize(&scratch).unwrap();
            let image = PathBuf::from("/images/builds.img");
            let (file, lies) = (image.clone(), image.clone());
            let (imaged, beaten) = (Arc::new(Mutex::new(Vec::new())), Arc::clone(&guard.beaten));
            let of = Arc::clone(&imaged);
            guard.image_with(Arc::new(move |folder| {
                let held = beaten.lock().unwrap().waits();
                of.lock().unwrap().push((folder.to_owned(), held));
                Some(file.clone())
            }));
            let looks =
                looks_answered(&mut guard, move |path| Ok(if path == lies { 8 } else { 7 }));
            guard.watch(&crate::daemon::put_off::tests::at(0.0));
            let looks = std::mem::take(&mut *looks.lock().unwrap());
            let times = |path: &Path| looks.iter().filter(|(asked, _)| asked == path).count();
            let unheld = looks.iter().filter(|(_, held)| !held).count();
            let disk = guard
                .watched
                .get(&7)
                .map(|disk| (disk.path.clone(), disk.backing));
            let asked = (times(&scratch), times(&image), times(&real));
            let imaged = *imaged.lock().unwrap() == [(scratch.clone(), true)];
            (disk, unheld, asked, (imaged, scratch == real))
        };
        let root = Some((PathBuf::from("/"), Some(8)));
        assert_eq!(
            [watched(true), watched(false)],
            [
                (root.clone(), 0, (1, 1, 1), (true, false)),
                (root, 0, (1, 1, 1), (true, true))
            ],
            "a disk first watched through a linked folder, every look answered as on \
             it but its image's, wasn't named by the root and backed by the image's \
             disk; or a look was made with the step held as out by nothing; or its \
             folder, its image and the place its links lead to weren't each asked \
             once; or which image it lives in wasn't asked once, of the folder, with \
             the step held as out; or through a folder with no link, the folder was \
             asked twice"
        );
    }

    // The looks a step makes for a disk beside those of its watch
    // go through the one door, each held as out: the store's disk
    // as its generations, its garbage, its floor and its dedupe
    // are judged, the disk an account's collecting pass is asked
    // for, and the disks of the guard's state and of a resting
    // pass's folder. Held as out by nothing, one that didn't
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
                Vec::new()
            ),
            "a look for the store's disk, for the disk a collecting pass is asked \
             for or for a resting pass's disks wasn't made, or was made with the \
             step held as out by nothing"
        );
    }

    // What the machine's guard answers a heartbeat is read whole:
    // each path it says it collects on is looked up through the
    // step's one door, held as out, and its disk kept, whichever
    // disks they lie on and with a path between them whose lookup
    // fails, which is on no disk and left out. Read up to the first
    // that failed, a folder gone ahead of the store's took the
    // store's disk from those collected on, and its garbage was
    // offered by nobody. An answer naming fewer collects on those
    // alone, one of another kind is heard and collects on none, and
    // none is no answer heard, each whatever the last collected on.
    #[test]
    fn what_a_heartbeat_hears_is_read_whole_each_path_looked_up_held_as_out() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = crate::daemon::tests::watching(home.path());
        let [gone, one, two] = ["gone", "one", "two"].map(|name| home.path().join(name));
        let (failing, first) = (gone.clone(), one.clone());
        // A folder that can't be looked up, and two on disks of
        // their own, neither of them the machine's.
        let looks = looks_answered(&mut guard, move |path| match path {
            path if path == failing => Err(io::Error::other("gone")),
            path if path == first => Ok(7),
            _ => Ok(9),
        });
        let mut hears = |heard: io::Result<Reply>| {
            guard.heard(heard);
            let looked = std::mem::take(&mut *looks.lock().unwrap());
            (guard.system_heard, guard.collected_on.clone(), looked)
        };
        let paths = vec![one.clone(), gone.clone(), two.clone()];
        let collects = || Ok(Reply::Collects(paths.clone()));
        let collected = hears(collects());
        let other = hears(Ok(Reply::Emptied));
        let again = hears(collects());
        let fewer = hears(Ok(Reply::Collects(vec![two.clone()])));
        let silent = hears(Err(io::Error::other("nobody answers")));
        let held = [one, gone, two.clone()].map(|folder| (folder, true));
        let whole = (true, BTreeSet::from([7, 9]), held.to_vec());
        assert_eq!(
            (collected, other, again, fewer, silent),
            (
                whole.clone(),
                (true, BTreeSet::new(), Vec::new()),
                whole,
                (true, BTreeSet::from([9]), vec![(two, true)]),
                (false, BTreeSet::new(), Vec::new())
            ),
            "the machine's guard wasn't read as heard, or as collecting on the disk \
             of each path it named that could be looked up, one that couldn't \
             standing between them; or a path wasn't looked up once, or was with \
             the step held as out by nothing; or an answer naming fewer kept a \
             disk of the one before; or an answer of another kind wasn't heard, \
             or kept the disks of the last; or none was read as heard, or as \
             collecting on what the answer before it named"
        );
    }

    // A heartbeat asks only where there is a machine's guard to ask
    // and a disk to ask of. With no disk watched it collects on none,
    // whatever the last answer named; with no machine's guard none is
    // heard, so the account's guard collects by itself.
    #[test]
    fn a_heartbeat_with_no_disk_watched_or_nobody_to_ask_asks_nobody() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = crate::daemon::tests::watching(home.path());
        guard.system = Some(home.path().join("nobody answers here"));
        guard.collected_on = BTreeSet::from([9]);
        guard.heartbeat();
        let unwatched = guard.collected_on.clone();
        guard.system = None;
        guard.system_heard = true;
        guard.heartbeat();
        assert_eq!(
            (unwatched, guard.system_heard),
            (BTreeSet::new(), false),
            "a guard watching no disk still collected on the one its last answer \
             named, or one with no machine's guard to ask read as having heard one"
        );
    }

    // A watch notes which watched disk each folder lay on, and
    // a pass's probe, made on Linux alone, which one the guard's
    // state does: what a step that goes out behind the
    // heartbeat's thread says a folder's disk by. Noted by
    // neither, a folder was on a silent disk by its path alone,
    // as every folder is on one mounted at the root. A probe
    // that finds the state on a disk the guard watches nowhere
    // notes it on none.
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
        let disk = guard.watched.values().next().map(|disk| disk.path.clone());
        guard.watched.clear();
        drop(guard.probe(home.path()));
        let let_go = disk.is_some_and(|disk| {
            let beaten = guard.beaten.lock().unwrap();
            beaten.lay.shared((&disk, Asking::Room), written).is_none()
        });
        let linux = cfg!(target_os = "linux");
        assert_eq!(
            (watched, probed, kept, let_go),
            ([true, false], linux, linux, true),
            "a watch didn't note its folder as on the disk it watches there, or \
             noted the guard's state, no folder of a source's; or a pass's probe \
             didn't note the state on that disk, where one is made; or the watch \
             after let it go; or a probe that found the state on a disk watched \
             nowhere left it noted"
        );
    }

    // The beats measure each disk the status they keep says, and a
    // disk that goes leaves it as it goes: its row left there until
    // the step's write, a beat before that write, or after one that
    // failed, measured the place again and said a second going. A
    // place another disk is watched at now keeps its row for that
    // write to say anew. The place of one that goes with a measure's
    // failure open is asked which disk it is, once and with the
    // step held as out, and of one that goes with none nothing is
    // asked: asked past the door, a place that won't answer held a
    // step no beat could name.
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
        let places = [mounted.to_str().unwrap(), "/gone", "/went"];
        for (disk, path) in (here.wrapping_add(1)..).zip(places) {
            let mut watched = watched_at(path, Band::Healthy, Some(room));
            if path == "/gone" {
                watched.measured(&tick, Err(io::Error::other("short")));
            }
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
        let looks = looks_of(&mut guard);
        guard.watch(&tick);
        let went = |path: &Path| path.starts_with("/gone") || path.starts_with("/went");
        let looks = std::mem::take(&mut *looks.lock().unwrap());
        let looks: Vec<_> = (looks.into_iter().filter(|(path, _)| went(path))).collect();
        let beaten = guard.beaten.lock().unwrap();
        let rows = |beaten: &crate::daemon::status::Beaten| -> Vec<PathBuf> {
            let rows = beaten.status.iter().flat_map(|status| &status.filesystems);
            rows.map(|row| row.path.clone()).collect()
        };
        assert_eq!(
            (said, rows(&beaten), beaten.missed == Missing::default()),
            (3, vec![mounted], true),
            "a disk watched no longer kept its row in the status the beats measure by, \
             or took the row of a place another disk is watched at now, or left what \
             its beats missed to be told at the step's write"
        );
        assert_eq!(
            looks,
            vec![(PathBuf::from("/gone"), true)],
            "the place of a disk that went with a measure's failure open wasn't asked \
             once which disk it is, with the step held as out; or the place of one \
             that went with none was asked"
        );
    }
}
