//! The quests' records and the scratch folders a link shares, watched for
//! changes, so a look walks only what changed rather than every file of
//! every quest.
//!
//! A record or folder that can't be watched, one newly named, and every one
//! after the watch fails or overflows, is walked anyway, so a watch that
//! misses something costs a walk, never a change. A named folder that is
//! not on the disk is the one not walked at every look for being
//! unwatched: it is walked once as a look finds it gone, again at the
//! look that finds it there, and whenever everything is walked, and each
//! look asks the disk which it is, so nothing in it waits on a watch.
//!
//! Every quest new to a look is watched in one batch as the look begins
//! ([`Watch::begin`]), its record and those of its folders there to watch, so
//! macOS's watcher, which starts its stream again for each change while the
//! look waits on it, starts it once for them all rather than once a quest
//! (see [`crate::watching`]). What a quest looked at before has yet to have
//! watched, a folder newly named of it among it, is watched as that quest is
//! looked at, so a look at which no quest is new and nothing is unwatched
//! asks nothing. Records are asked for before folders: a watcher that runs
//! out of watches partway, as Linux's can, then holds the records, which are
//! small and are what a look reads a quest's README by.
//!
//! A watcher whose stream doesn't start hears nothing of any path it holds,
//! as macOS's doesn't past a twelfth of the process's limit on open files in
//! paths. Asked again for every quest at every look it kept a Mac's end of a
//! link on a whole core, while what it watched before the stream stopped went
//! unwalked (7 December). So a watch whose stream stopped is deaf: it takes
//! nothing as watched, has each quest walked once in fifteen looks, and has
//! one quest ask the watcher again as often, until the stream starts.
//!
//! Long because its tests sit beside it: each case drives a watch through
//! looks and forgets with a counting watcher, and they share its helpers.

mod covered;
mod rest;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
#[cfg(test)]
use std::time::Duration;

use notify::event::ModifyKind;
use notify::{EventKind, RecursiveMode, Watcher};

use super::tree::{Place, Shared, crosses};
use crate::watching::Answer;

/// A quest's scratch folder, by the quest's id and the folder's name.
pub type Folder = (String, String);

/// How many looks of a quest a deaf watch lets pass from one walk of it to
/// the next: at a look a second, a change there crosses within fifteen
/// seconds, and walking every quest costs a fifteenth of what it did at
/// every look.
const DEAF_WALKS_EVERY: u32 = 15;

/// The quests' records and shared scratch folders being watched.
pub struct Watch {
    /// The quests' scratch folders, one a quest, by its id.
    scratch: Root,
    /// The quests' records, one a quest, by its id.
    records: Root,
    /// The watcher, unless one couldn't be made, when every record and
    /// every folder that is there is walked at every look.
    watcher: Option<Box<dyn Watcher + Send>>,
    /// The folders watched.
    watched: BTreeSet<Folder>,
    /// The records watched, by their quests' ids.
    records_watched: BTreeSet<String>,
    /// The folders the watcher may hold though they aren't watched: one
    /// heard gone or made anew, or one a batch failed to start. Each is
    /// given back when its quest is forgotten, unless watched again first.
    /// One whose watch the watcher refused stays among them only while the
    /// watcher still holds it, since giving back a path it doesn't hold
    /// would split the forget's batch in two.
    stale: BTreeSet<Folder>,
    /// The records it may hold though they aren't watched, likewise.
    records_stale: BTreeSet<String>,
    /// The folders not watched that a look found not on the disk, and
    /// walked once for it: none is walked again for being unwatched
    /// until it is there. Emptied whenever anything may have been
    /// missed, so each is walked once more.
    absent: BTreeSet<Folder>,
    /// What the watcher heard, not yet taken.
    heard: mpsc::Receiver<Heard>,
    /// What was taken from `heard` early, by a wait, to be taken again.
    early: Vec<Heard>,
    /// The folders heard to change, not yet walked.
    changed: BTreeSet<Folder>,
    /// The records heard to change, not yet walked, by their quests' ids.
    records_changed: BTreeSet<String>,
    /// How many times a record was heard to change or taken to watch,
    /// which only rises, and what that read as each record was last
    /// either, by its quest's id: one that reads the same at two asks
    /// had nothing heard of it between them
    /// ([`Self::record_heard_at`]).
    beats: u64,
    /// See `beats`.
    records_heard: BTreeMap<String, u64>,
    /// How each quest is walked while the watcher's stream isn't running,
    /// and none while it is, or was never found stopped.
    deaf: Option<Deaf>,
    /// The quests the last batch put to the watcher ([`Self::begin`]),
    /// which a look makes as it begins: one of them asks for nothing
    /// more as it is looked at, unless the watch is deaf by then.
    begun: BTreeSet<String>,
}

/// A watch whose watcher's stream didn't start, so it hears nothing: each
/// quest is walked whole on a pace of its own looks instead, and one
/// quest asks the watcher again as it is walked.
#[derive(Default)]
struct Deaf {
    /// The quest that asks the watcher again at each of its walks, once a
    /// walk has taken that on.
    asker: Option<String>,
    /// Each quest walked since, by the looks of it left to pass before
    /// its next walk and the folders it shared at its last.
    paced: BTreeMap<String, (u32, BTreeSet<String>)>,
}

impl Deaf {
    /// Whether this look of quest `id`, sharing `folders`, walks it, and
    /// if so whether it asks the watcher again too. A quest not walked
    /// since the stream stopped is, and so is one sharing other folders
    /// than at its last walk; any other waits its pace out.
    fn walks(&mut self, id: &str, folders: &BTreeSet<String>) -> Option<bool> {
        if let Some((left, shared)) = self.paced.get_mut(id)
            && shared == folders
            && *left > 0
        {
            *left -= 1;
            return None;
        }
        self.paced
            .insert(id.to_owned(), (DEAF_WALKS_EVERY - 1, folders.clone()));
        Some(self.asker.get_or_insert_with(|| id.to_owned()) == id)
    }
}

/// What a batch showed of the watcher's stream.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stream {
    /// It runs: a path of the batch is watched.
    Runs,
    /// It didn't start, so nothing the watcher holds is heard.
    Stopped,
    /// Nothing says: the batch named nothing that was there to watch, or
    /// the watcher took none of it.
    Unsaid,
}

/// A folder holding one folder a quest, as a watch names changes in it.
struct Root {
    /// The folder.
    path: PathBuf,
    /// `path` with every link in it resolved, once it is there. macOS's
    /// watcher names a change by this path, so a folder reached through a
    /// link, as `/var` is `/private/var` on a Mac, is matched by it.
    resolved: Option<PathBuf>,
}

impl Root {
    const fn new(path: PathBuf) -> Self {
        Self {
            path,
            resolved: None,
        }
    }

    /// Resolves its links, once it is there.
    fn resolve(&mut self) {
        if self.resolved.is_none() {
            self.resolved = fs::canonicalize(&self.path).ok();
        }
    }

    /// The names of `path` below it, by the path as given or as resolved.
    fn names_of<'a>(&self, path: &'a Path) -> Option<Vec<&'a str>> {
        let within = path
            .strip_prefix(&self.path)
            .ok()
            .or_else(|| path.strip_prefix(self.resolved.as_deref()?).ok())?;
        within.iter().map(|name| name.to_str()).collect()
    }
}

/// What the watcher heard.
enum Heard {
    /// Something changed at this path.
    At(PathBuf),
    /// The watch failed or overflowed, so anything may have changed.
    Anything,
}

impl Watch {
    /// A watch of the quests' scratch folders in `scratch` and their
    /// records in `records`, watching none until a look names them.
    #[must_use]
    pub fn new(scratch: PathBuf, records: PathBuf) -> Self {
        Self::watched_by(scratch, records, |hears| {
            let watcher = crate::watching::watcher(hears)?;
            Ok(super::remade::Remade::boxed(watcher))
        })
    }

    /// A watch of `scratch` and `records` by `counting`, the counting
    /// watcher ([`crate::watching::counting`]) or one a test wraps it
    /// in to keep what it is asked, for a test of what a link's
    /// looks ask of a watcher. A watch asks by `update_paths` and
    /// reads what is held by `watched_paths`, and by nothing else of
    /// a watcher's, so a wrapper hands both on.
    #[cfg(test)]
    pub(super) fn counted(
        scratch: PathBuf,
        records: PathBuf,
        counting: impl Watcher + Send + 'static,
    ) -> Self {
        Self::watched_by(scratch, records, |_| {
            let watcher: Box<dyn Watcher + Send> = Box::new(counting);
            Ok(watcher)
        })
    }

    /// A watch of `scratch` and `records` by the watcher `make` makes,
    /// telling what it hears to `hears`.
    fn watched_by(
        scratch: PathBuf,
        records: PathBuf,
        make: impl FnOnce(Hears) -> notify::Result<Box<dyn Watcher + Send>>,
    ) -> Self {
        let (sender, heard) = mpsc::channel();
        let watcher = make(Hears(sender))
            .inspect_err(|error| {
                said!(
                    "shared scratch folders that are there are walked at every look, \
                     unwatched: {error}"
                );
            })
            .ok();
        Self {
            scratch: Root::new(scratch),
            records: Root::new(records),
            watcher,
            watched: BTreeSet::new(),
            records_watched: BTreeSet::new(),
            stale: BTreeSet::new(),
            records_stale: BTreeSet::new(),
            absent: BTreeSet::new(),
            heard,
            early: Vec::new(),
            changed: BTreeSet::new(),
            records_changed: BTreeSet::new(),
            beats: 0,
            records_heard: BTreeMap::new(),
            deaf: None,
            begun: BTreeSet::new(),
        }
    }

    /// When quest `id`'s record was last heard to change, or taken to
    /// watch, as a count that only rises: the same answer at two asks
    /// says nothing was heard of the record between them, whatever a
    /// look took of what was heard meanwhile. None while the record
    /// isn't watched, as before a look first names it, once it is
    /// heard gone or made anew, and while the watcher's stream isn't
    /// running: nothing can then be said of what changed in it.
    pub fn record_heard_at(&mut self, id: &str) -> Option<u64> {
        self.take_heard();
        if self.deaf.is_some() || !self.records_watched.contains(id) {
            return None;
        }
        self.records_heard.get(id).copied()
    }

    /// Keeps that quest `id`'s record was heard to change, or taken to
    /// watch, just now ([`Self::record_heard_at`]).
    fn record_heard(&mut self, id: &str) {
        self.beats += 1;
        self.records_heard.insert(id.to_owned(), self.beats);
    }

    /// Whether quest `id` is one a look's batch may take
    /// ([`Self::begin`]): its record isn't watched, and the watcher's
    /// stream isn't known to be stopped, which one quest alone asks
    /// after ([`Self::ask_again`]). Never where no watcher was made.
    #[must_use]
    pub fn to_begin(&self, id: &str) -> bool {
        self.watcher.is_some() && self.deaf.is_none() && !self.records_watched.contains(id)
    }

    /// Watches, as a look begins, the record of each quest in
    /// `quests`, those new to the look that [`Self::to_begin`] names,
    /// and the folders named with each that aren't watched, where
    /// they are there to watch: the watcher is asked for them
    /// together, in one ask unless it refuses a path, where the
    /// rest go in another. None of those quests asks for anything
    /// more as it is looked at, so a look calls this each time it
    /// begins, with no quest too: a folder made or named between
    /// this and its quest's look is walked there and watched a
    /// look later. What changed in a folder before this was never
    /// heard, so each asked for is walked by its quest's look as
    /// one heard to change, and stays so marked through a look
    /// that fails before reaching it; a record's quest, being new
    /// to the look, is walked whole whatever its watch says. A
    /// batch whose stream doesn't start leaves the watch deaf, as
    /// any does ([`Self::deafen`]).
    pub fn begin(&mut self, quests: &[(String, BTreeSet<String>)]) {
        self.begun = quests.iter().map(|(id, _)| id.clone()).collect();
        let records: Vec<&str> = quests.iter().map(|(id, _)| id.as_str()).collect();
        let named = |(id, shared): &(String, BTreeSet<String>)| {
            let id = id.clone();
            shared
                .clone()
                .into_iter()
                .map(move |folder| (id.clone(), folder))
        };
        let unwatched = |named: &Folder| !self.watched.contains(named);
        let folders: Vec<Folder> = quests.iter().flat_map(named).filter(unwatched).collect();
        self.start(&folders, &records);
        self.changed.extend(folders);
    }

    /// What of quest `id` to walk at this look: the folders among
    /// `folders`, those it shares, that changed since the last or aren't
    /// watched yet, and whether its record did or isn't. One not watched
    /// that is not on the disk is walked at the one look that finds it
    /// gone, and not again until a look finds it there. Those not watched
    /// yet are watched from now on, in one batch, where they can be, but
    /// those of a quest this look's batch put to the watcher already
    /// ([`Self::begin`]), which are asked for once a look. While
    /// the watcher's stream isn't running it is all of them and the
    /// record, once in fifteen looks of the quest, and at once for a
    /// quest not walked since the stream stopped or sharing other folders
    /// than it did.
    pub fn to_look_at(&mut self, id: &str, folders: &BTreeSet<String>) -> (BTreeSet<String>, bool) {
        self.look(id, folders, true)
    }

    /// Whether quest `id`'s record is to be walked, as
    /// [`Self::to_look_at`] says, for a test of the record alone.
    #[cfg(test)]
    pub fn record_to_walk(&mut self, id: &str) -> bool {
        self.look(id, &BTreeSet::new(), true).1
    }

    /// The folders of quest `id` to walk, as [`Self::to_look_at`] says,
    /// for a test of its folders alone.
    #[cfg(test)]
    pub fn to_walk(&mut self, id: &str, folders: &BTreeSet<String>) -> BTreeSet<String> {
        self.look(id, folders, false).0
    }

    /// What of quest `id` to walk, its record too when `with_record`.
    fn look(
        &mut self,
        id: &str,
        folders: &BTreeSet<String>,
        with_record: bool,
    ) -> (BTreeSet<String>, bool) {
        self.take_heard();
        if let Some(deaf) = self.deaf.as_mut() {
            let Some(asks) = deaf.walks(id, folders) else {
                return (BTreeSet::new(), false);
            };
            if asks {
                self.ask_again(id, folders, with_record);
            }
            return (folders.clone(), with_record);
        }
        let mut walk = BTreeSet::new();
        let mut new = Vec::new();
        for folder in folders {
            let named = (id.to_owned(), folder.clone());
            if self.changed.remove(&named) {
                walk.insert(folder.clone());
            }
            if self.watched.contains(&named) {
                continue;
            }
            // One not on the disk holds no file to find, and each walk
            // has the look hold the quest's ledger. It is walked once
            // as a look finds it gone, since that walk is what forgets
            // a clone kept under it and lets go what was passed over
            // there, and again at the look that finds it there. One
            // that can't be told to be there or not is walked as any
            // not watched is.
            if matches!(self.folder_path(&named).try_exists(), Ok(false)) {
                if self.absent.insert(named) {
                    walk.insert(folder.clone());
                }
                continue;
            }
            self.absent.remove(&named);
            new.push(named);
            walk.insert(folder.clone());
        }
        let unwatched = with_record && !self.records_watched.contains(id);
        let record = with_record && (self.records_changed.remove(id) || unwatched);
        // A quest this look's batch put to the watcher asks no more.
        if !self.begun.contains(id) {
            self.start(&new, unwatched.then_some(id).as_slice());
        }
        (walk, record)
    }

    /// Asks the watcher for quest `id`'s folders and record again, which
    /// starts its stream if it can start by now, and hears again if it
    /// did. A quest with nothing there to ask by leaves the asking to the
    /// next quest walked.
    fn ask_again(&mut self, id: &str, folders: &BTreeSet<String>, with_record: bool) {
        let named: Vec<Folder> = folders
            .iter()
            .map(|folder| (id.to_owned(), folder.clone()))
            .collect();
        match self.start(&named, with_record.then_some(id).as_slice()) {
            Stream::Runs => {
                self.deaf = None;
                said!(
                    "shared hyphae's watch started again, so each hypha is walked once \
                     more and then as it is heard to change"
                );
            }
            Stream::Stopped => {}
            Stream::Unsaid => {
                if let Some(deaf) = self.deaf.as_mut() {
                    deaf.asker = None;
                }
            }
        }
    }

    /// Takes nothing as watched from now on, the watcher's stream having
    /// failed to start as `why` says: what was watched is held unheard,
    /// so it is walked as what never was watched is. Said once, as it
    /// goes deaf.
    fn deafen(&mut self, why: &notify::Error) {
        self.stale.append(&mut self.watched);
        self.records_stale.append(&mut self.records_watched);
        // What comes and goes while nothing is heard is walked while
        // it is there, so its going is walked once the stream runs.
        self.absent.clear();
        if self.deaf.is_none() {
            self.deaf = Some(Deaf::default());
            said!(
                "shared hyphae's watch didn't start, so it hears nothing: each hypha is \
                 walked once in {DEAF_WALKS_EVERY} looks instead, and the watch asked \
                 for again as often, until it starts: {why}"
            );
        }
    }

    /// Stops watching quest `id`'s record and folders, once it is shared
    /// no longer, giving back in one batch every one the watcher holds,
    /// watched or stale.
    pub fn forget(&mut self, id: &str) {
        let ours = |(quest, _): &Folder| quest == id;
        let mut gone: Vec<PathBuf> = self
            .watched
            .iter()
            .chain(&self.stale)
            .filter(|folder| ours(folder))
            .map(|folder| self.folder_path(folder))
            .collect();
        let held = self.records_watched.remove(id);
        if self.records_stale.remove(id) || held {
            gone.push(self.records.path.join(id));
        }
        if let Some(watcher) = self.watcher.as_mut() {
            // What's already gone is no longer watched anyway.
            crate::watching::watch_all(watcher.as_mut(), &gone, &[]);
        }
        self.watched.retain(|folder| !ours(folder));
        self.stale.retain(|folder| !ours(folder));
        self.absent.retain(|folder| !ours(folder));
        self.changed.retain(|folder| !ours(folder));
        self.records_changed.remove(id);
        self.records_heard.remove(id);
        if let Some(deaf) = self.deaf.as_mut() {
            // Shared again, it is walked at once, and asks no more.
            deaf.paced.remove(id);
            if deaf.asker.as_deref() == Some(id) {
                deaf.asker = None;
            }
        }
    }

    /// Takes it that anything may have changed, as when the watch
    /// overflows, so the next look walks every record and folder watched,
    /// for a test asking what crosses rather than when a look walks.
    #[cfg(test)]
    pub fn hear_anything(&mut self) {
        self.early.push(Heard::Anything);
    }

    /// Waits up to `within` for the watcher to hear a change, for a test
    /// that must see one heard before it looks.
    #[cfg(test)]
    pub fn wait(&mut self, within: Duration) -> bool {
        match self.heard.recv_timeout(within) {
            Ok(heard) => {
                self.early.push(heard);
                true
            }
            Err(_) => false,
        }
    }

    /// Waits up to `within` for the watcher to hear of `path` itself,
    /// keeping what it hears before for the next look. What it hears comes
    /// in order, so once it has heard of `path`, everything it was to hear
    /// of earlier, such as macOS telling late of folders made just before
    /// the watch, has come too.
    #[cfg(test)]
    pub fn wait_for(&mut self, path: &Path, within: Duration) -> bool {
        let resolved = fs::canonicalize(path).ok();
        let deadline = std::time::Instant::now() + within;
        loop {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            let Ok(heard) = self.heard.recv_timeout(left) else {
                return false;
            };
            let found =
                matches!(&heard, Heard::At(at) if at == path || resolved.as_ref() == Some(at));
            self.early.push(heard);
            if found {
                return true;
            }
        }
    }

    /// Waits up to `within` for the watcher to hear of each of
    /// `paths` itself, in whatever order they come, keeping what it
    /// hears for the next look. [`Self::wait_for`] takes all that
    /// the watcher hears to come in order; a gate's run of 10
    /// December 2026 ended as if one watched folder's own going
    /// had not been heard when a mark made later in another was,
    /// which was never seen again. So a test that needs several
    /// things heard under more than one watch waits for each by
    /// name. Word that anything may have changed counts as hearing
    /// of them all, since every folder is then walked. A path that
    /// isn't there as the wait begins is matched by its folder's
    /// resolved name too, as the watcher may tell it. On macOS the
    /// late word of a folder made just before the watch names that
    /// folder as its going does, so a test first waits for
    /// something made after the watch began.
    ///
    /// # Errors
    ///
    /// Those of `paths` it didn't hear of in that time.
    #[cfg(test)]
    pub fn wait_for_each(&mut self, paths: &[&Path], within: Duration) -> Result<(), Vec<PathBuf>> {
        let resolved = |path: &Path| {
            fs::canonicalize(path).ok().or_else(|| {
                let folder = fs::canonicalize(path.parent()?).ok()?;
                Some(folder.join(path.file_name()?))
            })
        };
        let mut unheard: Vec<(PathBuf, Option<PathBuf>)> = paths
            .iter()
            .map(|path| (path.to_path_buf(), resolved(path)))
            .collect();
        let deadline = std::time::Instant::now() + within;
        while !unheard.is_empty() {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            let Ok(heard) = self.heard.recv_timeout(left) else {
                return Err(unheard.into_iter().map(|(path, _)| path).collect());
            };
            match &heard {
                Heard::Anything => unheard.clear(),
                Heard::At(at) => {
                    unheard.retain(|(path, resolved)| at != path && resolved.as_ref() != Some(at));
                }
            }
            self.early.push(heard);
        }
        Ok(())
    }

    /// Where `folder` is.
    fn folder_path(&self, (id, folder): &Folder) -> PathBuf {
        self.scratch.path.join(id).join(folder)
    }

    /// Starts watching each of `folders`, and the record of each quest
    /// in `records`, in one batch, where they can be, answering what
    /// that showed of the watcher's stream. A stream that didn't start
    /// leaves the watch deaf ([`Self::deafen`]).
    fn start(&mut self, folders: &[Folder], records: &[&str]) -> Stream {
        if !folders.is_empty() {
            self.scratch.resolve();
        }
        if !records.is_empty() {
            self.records.resolve();
        }
        // A folder that is a git clone crosses as its remote, and walking it
        // only finds its `.git`, where watching it whole could spend the
        // watches a machine has on a large clone's every folder. One not
        // there is left out here: a look walks it once as it finds it
        // gone, and walks and watches it at the look that finds it there.
        let folders: Vec<&Folder> = folders
            .iter()
            .filter(|folder| {
                let at = self.folder_path(folder);
                at.exists() && !at.join(".git").exists()
            })
            .collect();
        let there = |id: &&str| self.records.path.join(id).exists();
        let records: Vec<&str> = records.iter().copied().filter(there).collect();
        // A path watched again replaces what the watcher held for it.
        // Records go first: where the watcher runs out partway, what
        // it holds is the records.
        let mut new: Vec<(PathBuf, RecursiveMode)> = records
            .iter()
            .map(|id| (self.records.path.join(id), RecursiveMode::Recursive))
            .collect();
        for folder in &folders {
            new.push((self.folder_path(folder), RecursiveMode::Recursive));
        }
        let Some(watcher) = self.watcher.as_mut() else {
            return Stream::Unsaid;
        };
        let (answers, unstarted) = crate::watching::answer_why(watcher.as_mut(), &[], &new);
        let runs = answers.contains(&Answer::Watched);
        let mut answers = answers.into_iter();
        for (id, answer) in records.into_iter().zip(answers.by_ref()) {
            keep(
                answer,
                id.to_owned(),
                &mut self.records_watched,
                &mut self.records_stale,
            );
            // What changed in it before this watch was never heard.
            self.record_heard(id);
        }
        for (folder, answer) in folders.into_iter().zip(answers) {
            keep(answer, folder.clone(), &mut self.watched, &mut self.stale);
        }
        match unstarted {
            Some(why) => {
                self.deafen(&why);
                Stream::Stopped
            }
            None if runs => Stream::Runs,
            None => Stream::Unsaid,
        }
    }

    /// Takes what the watcher heard into the folders changed. A folder
    /// gone, or made again, is no longer watched, and is watched again at
    /// its next walk.
    fn take_heard(&mut self) {
        let early = std::mem::take(&mut self.early);
        for heard in early
            .into_iter()
            .chain(std::iter::from_fn(|| self.heard.try_recv().ok()))
        {
            match heard {
                Heard::Anything => {
                    // Every folder is walked, one not there too.
                    self.absent.clear();
                    self.changed.extend(self.watched.iter().cloned());
                    self.records_changed
                        .extend(self.records_watched.iter().cloned());
                    self.beats += 1;
                    let heard = self.records_watched.iter().cloned();
                    self.records_heard.extend(heard.map(|id| (id, self.beats)));
                }
                Heard::At(path) => {
                    if let Some((folder, whole)) = self
                        .scratch
                        .names_of(&path)
                        .and_then(|names| folder_of(&names))
                    {
                        if whole && self.watched.remove(&folder) {
                            self.stale.insert(folder.clone());
                        }
                        self.changed.insert(folder);
                    } else if let Some((id, whole)) = self
                        .records
                        .names_of(&path)
                        .and_then(|names| record_of(&names))
                    {
                        if whole && self.records_watched.remove(&id) {
                            self.records_stale.insert(id.clone());
                        }
                        self.beats += 1;
                        self.records_heard.insert(id.clone(), self.beats);
                        self.records_changed.insert(id);
                    }
                }
            }
        }
    }
}

/// Keeps `path`, a folder or record a batch asked to watch, as watched or
/// stale by the watcher's `answer`. One refused that the watcher holds
/// nothing of is neither, so a forget gives back only what it holds; one
/// it holds still is answered held and goes stale, as one does whose
/// stream didn't start. Either way it is walked while it is there, and
/// watched again at its next look.
fn keep<T: Ord>(answer: Answer, path: T, watched: &mut BTreeSet<T>, stale: &mut BTreeSet<T>) {
    match answer {
        Answer::Watched => {
            stale.remove(&path);
            watched.insert(path);
        }
        Answer::Held | Answer::Unstarted => {
            stale.insert(path);
        }
        Answer::Refused => {
            stale.remove(&path);
        }
    }
}

/// What a watcher tells a [`Watch`].
struct Hears(mpsc::Sender<Heard>);

impl notify::EventHandler for Hears {
    fn handle_event(&mut self, event: notify::Result<notify::Event>) {
        let heard = match event {
            Err(_) => vec![Heard::Anything],
            Ok(event) if event.need_rescan() => vec![Heard::Anything],
            // A file opened or read holds nothing new; a look's own reads
            // would otherwise bring another look.
            Ok(event) if !alters(event.kind) => Vec::new(),
            Ok(event) => event.paths.into_iter().map(Heard::At).collect(),
        };
        for heard in heard {
            // Nobody hears once the link has gone; the watcher goes with
            // it.
            let _ = self.0.send(heard);
        }
    }
}

/// How long a test waits for the watcher to hear a change.
#[cfg(test)]
pub const HEARD_WITHIN: Duration = Duration::from_secs(5);

/// The scratch folder a change at the path `names` gives below the scratch
/// is in, if it is one whose files cross, and whether it was the folder
/// itself that changed.
fn folder_of(names: &[&str]) -> Option<(Folder, bool)> {
    let [id, folder, rest @ ..] = names else {
        return None;
    };
    let whole = rest.is_empty();
    // A change in what never crosses, such as a build in a shared folder,
    // needs no walk.
    if !whole
        && !crosses(&Shared {
            place: Place::Scratch,
            path: names[1..].join("/"),
        })
    {
        return None;
    }
    Some((((*id).to_owned(), (*folder).to_owned()), whole))
}

/// The quest whose record a change at the path `names` gives below the
/// records is in, and whether it was the record itself that changed. Any
/// change counts, as a record changes seldom and a folder made in it may
/// hold files written before the watch reaches it.
fn record_of(names: &[&str]) -> Option<(String, bool)> {
    let [id, rest @ ..] = names else {
        return None;
    };
    Some(((*id).to_owned(), rest.is_empty()))
}

/// Whether a watch's event may have changed what a file holds: made,
/// written, renamed or removed, rather than opened, read or given new
/// times.
pub(super) const fn alters(kind: EventKind) -> bool {
    !matches!(
        kind,
        EventKind::Access(_) | EventKind::Modify(ModifyKind::Metadata(_))
    )
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::watching::counting::Counting;

    mod under_one_root;

    const QUEST: &str = "QEST-20261013-4UHC5Q";

    fn shared(folders: &[&str]) -> BTreeSet<String> {
        folders.iter().map(|folder| (*folder).to_owned()).collect()
    }

    fn named(folder: &str) -> String {
        folder.to_owned()
    }

    /// A watch of `scratch` and `records` by the counting watcher
    /// `counting`.
    fn counted(scratch: &Path, records: &Path, counting: Counting) -> Watch {
        Watch::counted(scratch.to_owned(), records.to_owned(), counting)
    }

    /// The paths `watch`'s watcher holds.
    fn held_by(watch: &Watch) -> BTreeSet<PathBuf> {
        watch
            .watcher
            .as_ref()
            .expect("a watcher")
            .watched_paths()
            .expect("its paths listed")
            .into_iter()
            .map(|(path, _)| path)
            .collect()
    }

    /// Takes what the watcher has yet to tell of before the test, such as
    /// macOS telling late of the folders made just before it watched:
    /// it makes the folder `mark`, one change of one event, waits to hear
    /// of it, and so of all before it, and takes every folder changed.
    fn settle(watch: &mut Watch, mark: &Path, folders: &BTreeSet<String>) {
        fs::create_dir(mark).expect("the mark is made");
        assert!(
            watch.wait_for(mark, HEARD_WITHIN),
            "the watcher hears the mark"
        );
        watch.to_walk(QUEST, folders);
    }

    // A folder under a scratch this account may not search can't be
    // told to be there or not, and is no folder gone: it is walked at
    // every look, where the walk passes it over and says so.
    #[test]
    fn a_folder_that_cant_be_told_there_is_walked_at_every_look() {
        use super::super::tree::shut::Shut;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        let quest = scratch.join(QUEST);
        fs::create_dir_all(quest.join("notes")).expect("made");
        let (counting, _) = Counting::made();
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        let Some(shut) = Shut::at(&quest) else {
            return;
        };
        for look in 0..3 {
            assert_eq!(
                watch.to_walk(QUEST, &notes),
                BTreeSet::from([named("notes")]),
                "walked at look {look}, since nothing tells it gone"
            );
        }
        shut.open();
    }

    // What a look keeps of a record, read once, stands only while
    // nothing is heard of the record: when it was last heard is a
    // count that only rises, whatever a look took meanwhile, and no
    // count at all while the record isn't watched.
    #[test]
    fn a_record_reads_as_heard_only_when_something_was_heard_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = each_with_notes(dir.path(), &[QUEST, OTHER]);
        let (counting, _) = Counting::made();
        let mut watch = counted(&scratch, &records, counting);
        let none = BTreeSet::new();
        assert_eq!(watch.record_heard_at(QUEST), None, "not watched yet");
        watch.to_look_at(QUEST, &none);
        watch.to_look_at(OTHER, &none);
        let first = watch.record_heard_at(QUEST).expect("watched now");
        assert_eq!(
            watch.record_heard_at(QUEST),
            Some(first),
            "with nothing heard it reads as it did"
        );
        let readme = |id: &str| Heard::At(records.join(id).join("README.md"));
        watch.early.push(readme(OTHER));
        assert_eq!(
            watch.record_heard_at(QUEST),
            Some(first),
            "another quest's record changing is nothing heard of this one"
        );
        watch.early.push(readme(QUEST));
        let second = watch.record_heard_at(QUEST).expect("watched still");
        assert!(second > first, "heard to change, it reads later");
        assert!(watch.to_look_at(QUEST, &none).1, "and its record is walked");
        assert_eq!(
            watch.record_heard_at(QUEST),
            Some(second),
            "a look that takes what was heard moves nothing of when it was"
        );
        watch.hear_anything();
        let third = watch.record_heard_at(QUEST).expect("watched still");
        assert!(third > second, "anything may have changed, this record too");
    }

    #[test]
    fn a_record_not_watched_reads_as_heard_at_no_time() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = each_with_notes(dir.path(), &[QUEST]);
        let (counting, _) = Counting::made();
        let mut watch = counted(&scratch, &records, counting);
        let none = BTreeSet::new();
        watch.to_look_at(QUEST, &none);
        let first = watch.record_heard_at(QUEST).expect("watched");
        // Heard of whole, as one gone or made anew, it is watched no
        // longer until a look names it again.
        watch.early.push(Heard::At(records.join(QUEST)));
        assert_eq!(
            watch.record_heard_at(QUEST),
            None,
            "heard gone or made anew"
        );
        let gone = watch.records_heard[QUEST];
        assert!(gone > first, "heard as it went");
        watch.to_look_at(QUEST, &none);
        let again = watch.record_heard_at(QUEST).expect("watched again");
        assert!(
            again > gone,
            "taken to watch again it reads later still, whatever changed meanwhile"
        );
        watch.forget(QUEST);
        assert_eq!(watch.record_heard_at(QUEST), None, "forgotten");
        // A watch with no watcher watches nothing.
        let mut unwatched = Watch::watched_by(scratch, records, |_| {
            Err(notify::Error::generic("no watcher to be had"))
        });
        unwatched.to_look_at(QUEST, &none);
        assert_eq!(unwatched.record_heard_at(QUEST), None, "never watched");
    }

    // A watch gone deaf hears nothing, so it says nothing of when.
    #[test]
    fn a_record_of_a_deaf_watch_reads_as_heard_at_no_time() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = each_with_notes(dir.path(), &[QUEST, OTHER]);
        // A quest is two paths, and this stream starts for no more.
        let (counting, _) = Counting::holding_at_most(2);
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        watch.to_look_at(QUEST, &notes);
        assert!(watch.record_heard_at(QUEST).is_some(), "watched");
        watch.to_look_at(OTHER, &notes);
        assert!(watch.deaf.is_some(), "the stream stopped");
        assert_eq!(
            watch.record_heard_at(QUEST),
            None,
            "what was watched before the stream stopped is heard no more"
        );
    }

    #[test]
    fn a_watch_that_overflows_has_a_folder_not_there_walked_too() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        let (counting, _) = Counting::made();
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        watch.to_walk(QUEST, &notes);
        watch.to_walk(QUEST, &notes);
        watch.hear_anything();
        assert_eq!(
            watch.to_walk(QUEST, &notes),
            BTreeSet::from([named("notes")]),
            "a watch that may have missed anything has every folder walked"
        );
    }

    // A folder made and taken away while the stream was stopped was
    // walked while it was there, and nothing is heard of its going.
    #[test]
    fn a_folder_gone_once_a_stopped_stream_runs_again_is_walked() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = each_with_notes(dir.path(), &[QUEST, OTHER]);
        // A quest is two paths, and this stream starts for no more.
        let (counting, _) = Counting::holding_at_most(2);
        let mut watch = counted(&scratch, &records, counting);
        let (notes, both) = (shared(&["notes"]), shared(&["notes", "crash"]));
        watch.to_look_at(QUEST, &both);
        watch.to_look_at(OTHER, &notes);
        // Made while the stream is stopped, as a clone, which is never
        // watched, and walked with all the quest shares.
        let crash = scratch.join(QUEST).join("crash");
        fs::create_dir_all(crash.join(".git")).expect("made");
        assert_eq!(watch.to_look_at(QUEST, &both), (both.clone(), true));
        // With the other quest's paths given back the stream can start.
        watch.forget(OTHER);
        assert_eq!(walked_at(&mut watch, QUEST, &both, 1..16), [15]);
        assert!(watch.deaf.is_none(), "the stream runs again");

        fs::remove_dir_all(&crash).expect("removed");
        assert_eq!(
            watch.to_look_at(QUEST, &both),
            (BTreeSet::from([named("crash")]), false),
            "walked as it is found gone, of which nothing was heard"
        );
    }

    #[test]
    fn a_watch_with_no_watcher_walks_each_folder_there_at_every_look() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        fs::create_dir_all(scratch.join(QUEST).join("notes")).expect("made");
        let mut watch = Watch::watched_by(scratch, records, |_| {
            Err(notify::Error::generic("no watcher to be had"))
        });
        let both = shared(&["notes", "not-yet"]);
        assert_eq!(watch.to_walk(QUEST, &both), both, "each is walked at first");
        for look in 0..3 {
            assert_eq!(
                watch.to_walk(QUEST, &both),
                BTreeSet::from([named("notes")]),
                "look {look}: the one there is walked, unwatched, and the other not again"
            );
        }
    }

    // A watch with no watcher walks a folder not there once, so its
    // line says no longer that every folder is walked at every look.
    #[test]
    fn a_watch_with_no_watcher_says_the_folders_there_are_walked() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        let before = crate::lines::said().len();
        let _watch = Watch::watched_by(scratch, records, |_| {
            Err(notify::Error::generic("no watcher to be had"))
        });
        let said = crate::lines::said();
        let line = "shared scratch folders that are there are walked at every look";
        assert!(
            said[before..].iter().any(|said| said.contains(line)),
            "said: {:?}",
            &said[before..]
        );
    }

    #[test]
    fn a_folder_is_walked_when_named_and_then_only_once_it_changes() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        for folder in ["notes", "bench"] {
            fs::create_dir_all(dir.path().join(QUEST).join(folder)).expect("made");
        }
        let mut watch = Watch::new(dir.path().to_owned(), dir.path().join("records"));
        let both = shared(&["notes", "bench"]);
        assert_eq!(
            watch.to_walk(QUEST, &both),
            BTreeSet::from([named("bench"), named("notes")]),
            "each folder is walked once when first named"
        );
        settle(
            &mut watch,
            &dir.path().join(QUEST).join("notes/settled"),
            &both,
        );
        assert!(
            watch.to_walk(QUEST, &both).is_empty(),
            "and not again while nothing changes"
        );

        fs::write(dir.path().join(QUEST).join("notes/plan.md"), "plan\n").expect("written");
        assert!(watch.wait(HEARD_WITHIN), "the watcher hears the write");
        assert_eq!(
            watch.to_walk(QUEST, &both),
            BTreeSet::from([named("notes")]),
            "only the folder that changed is walked"
        );
    }

    #[test]
    fn a_record_is_walked_when_first_looked_at_and_then_only_once_it_changes() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let records = dir.path().join("records");
        fs::create_dir_all(records.join(QUEST)).expect("made");
        let mut watch = Watch::new(dir.path().join("scratch"), records.clone());
        assert!(
            watch.record_to_walk(QUEST),
            "a record is walked when first looked at"
        );
        // One change of one event, so nothing is heard after it.
        let mark = records.join(QUEST).join("settled");
        fs::create_dir(&mark).expect("the mark is made");
        assert!(
            watch.wait_for(&mark, HEARD_WITHIN),
            "the watcher hears the mark"
        );
        assert!(
            watch.record_to_walk(QUEST),
            "a record that changed is walked"
        );
        assert!(
            !watch.record_to_walk(QUEST),
            "and not again while nothing changes"
        );

        fs::write(records.join(QUEST).join("README.md"), "# Shared\n").expect("written");
        assert!(watch.wait(HEARD_WITHIN), "the watcher hears the write");
        assert!(
            watch.record_to_walk(QUEST),
            "a change anywhere in the record has it walked"
        );
    }

    #[test]
    fn a_change_is_matched_to_its_folder_through_a_linked_scratch() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let real = dir.path().join("real");
        fs::create_dir_all(real.join(QUEST).join("notes")).expect("made");
        let linked = dir.path().join("linked");
        std::os::unix::fs::symlink(&real, &linked).expect("linked");
        let mut watch = Watch::new(linked.clone(), dir.path().join("records"));
        let notes = shared(&["notes"]);
        watch.to_walk(QUEST, &notes);

        fs::write(linked.join(QUEST).join("notes/plan.md"), "plan\n").expect("written");
        assert!(watch.wait(HEARD_WITHIN), "the watcher hears the write");
        assert_eq!(
            watch.to_walk(QUEST, &notes),
            BTreeSet::from([named("notes")]),
            "a change named by the resolved path is still its folder's"
        );
    }

    #[test]
    fn a_change_to_what_never_crosses_needs_no_walk() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        fs::create_dir_all(dir.path().join(QUEST).join("notes/target")).expect("made");
        let mut watch = Watch::new(dir.path().to_owned(), dir.path().join("records"));
        let notes = shared(&["notes"]);
        watch.to_walk(QUEST, &notes);
        settle(
            &mut watch,
            &dir.path().join(QUEST).join("notes/target/settled"),
            &notes,
        );

        fs::write(dir.path().join(QUEST).join("notes/target/big"), "built").expect("written");
        assert!(watch.wait(HEARD_WITHIN), "the watcher hears the build");
        assert!(
            watch.to_walk(QUEST, &notes).is_empty(),
            "but a build's output never crosses, so it needs no walk"
        );
    }

    #[test]
    fn a_quest_newly_looked_at_starts_the_stream_once_and_a_look_after_none() {
        use std::sync::atomic::Ordering;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        for folder in ["notes", "bench", "logs"] {
            fs::create_dir_all(scratch.join(QUEST).join(folder)).expect("made");
        }
        fs::create_dir_all(records.join(QUEST)).expect("made");
        let (counting, starts) = Counting::made();
        let mut watch = counted(&scratch, &records, counting);
        let all = shared(&["notes", "bench", "logs", "not-yet"]);
        let (walk, record) = watch.to_look_at(QUEST, &all);
        assert_eq!((walk.len(), record), (4, true), "{walk:?}");
        assert_eq!(
            starts.load(Ordering::SeqCst),
            1,
            "three folders and a record start it once"
        );
        for look in 0..3 {
            assert_eq!(
                watch.to_look_at(QUEST, &all),
                (BTreeSet::new(), false),
                "look {look}"
            );
        }
        assert_eq!(
            starts.load(Ordering::SeqCst),
            1,
            "a folder not there yet is walked once, and never started again and again"
        );

        // A folder made anew, as another file while the old one lingers,
        // is watched again.
        let notes = scratch.join(QUEST).join("notes");
        let old = dir.path().join("old-notes");
        fs::rename(&notes, &old).expect("moved");
        fs::create_dir(&notes).expect("made anew");
        fs::remove_dir(&old).expect("removed");
        watch.early.push(Heard::At(notes));
        let (walk, _) = watch.to_look_at(QUEST, &all);
        assert_eq!(walk, BTreeSet::from([named("notes")]));
        assert_eq!(starts.load(Ordering::SeqCst), 2, "once, for the new notes");
        assert!(watch.stale.is_empty(), "{:?}", watch.stale);

        watch.forget(QUEST);
        assert_eq!(starts.load(Ordering::SeqCst), 3, "and given back at once");
        let held = held_by(&watch);
        assert!(held.is_empty(), "forget kept some paths watched: {held:?}");
        let (walk, record) = watch.to_look_at(QUEST, &all);
        assert_eq!((walk.len(), record), (4, true), "{walk:?}");
        assert_eq!(
            starts.load(Ordering::SeqCst),
            4,
            "a look after watches them anew"
        );
    }

    // 7 December 2026: a machine given a quest only to read is told
    // its scratch folders and sent none of their files, so a folder
    // named is never made there. Each look walked it all the same,
    // which has the look hold the quest's ledger, copy it and walk
    // its record, once a second for as long as the link stood. One
    // walk as it is found gone is all a folder not there is owed.
    #[test]
    fn a_folder_not_there_is_walked_once_and_again_only_once_it_is() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        let (counting, _) = Counting::made();
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        assert_eq!(
            watch.to_walk(QUEST, &notes),
            BTreeSet::from([named("notes")]),
            "walked once as it is found not there"
        );
        for look in 0..3 {
            assert!(
                watch.to_walk(QUEST, &notes).is_empty(),
                "nothing is there to walk at look {look}"
            );
        }
        fs::create_dir_all(scratch.join(QUEST).join("notes")).expect("made");
        assert_eq!(
            watch.to_walk(QUEST, &notes),
            BTreeSet::from([named("notes")]),
            "walked at the look that finds it there"
        );
        assert!(
            watch.to_walk(QUEST, &notes).is_empty(),
            "and then watched instead"
        );
    }

    #[test]
    fn a_watched_folder_heard_gone_is_walked_once_and_again_once_it_is_back() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        let folder = scratch.join(QUEST).join("notes");
        fs::create_dir_all(&folder).expect("made");
        let (counting, _) = Counting::made();
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        watch.to_walk(QUEST, &notes);
        assert!(watch.to_walk(QUEST, &notes).is_empty(), "watched");

        fs::remove_dir(&folder).expect("removed");
        watch.early.push(Heard::At(folder.clone()));
        assert_eq!(
            watch.to_walk(QUEST, &notes),
            BTreeSet::from([named("notes")]),
            "walked once as it is heard gone"
        );
        for look in 0..3 {
            assert!(
                watch.to_walk(QUEST, &notes).is_empty(),
                "nothing is there to walk at look {look}"
            );
        }
        fs::create_dir(&folder).expect("made again");
        assert_eq!(
            watch.to_walk(QUEST, &notes),
            BTreeSet::from([named("notes")]),
            "walked at the look that finds it back, of which nothing was heard"
        );
        assert!(
            watch.to_walk(QUEST, &notes).is_empty() && watch.stale.is_empty(),
            "and watched again: {:?}",
            watch.stale
        );
    }

    /// Another quest's id.
    const OTHER: &str = "QEST-20261013-7KD2PA";

    /// A scratch folder `notes` and a record for each of `quests`, in the
    /// scratch and records folders made under `dir`, which it answers.
    fn each_with_notes(dir: &Path, quests: &[&str]) -> (PathBuf, PathBuf) {
        let (scratch, records) = (dir.join("scratch"), dir.join("records"));
        for quest in quests {
            fs::create_dir_all(scratch.join(quest).join("notes")).expect("made");
            fs::create_dir_all(records.join(quest)).expect("made");
        }
        (scratch, records)
    }

    /// Whether a look of `watch` at quest `id`, sharing `folders`, has it
    /// walked, which is whole or not at all.
    fn walked(watch: &mut Watch, id: &str, folders: &BTreeSet<String>) -> bool {
        let (walk, record) = watch.to_look_at(id, folders);
        let whole = if record { folders.len() } else { 0 };
        assert_eq!(walk.len(), whole, "{id} was walked in part: {walk:?}");
        record
    }

    /// Which of `looks` looks of `watch` at quest `id`, sharing
    /// `folders`, have it walked.
    fn walked_at(
        watch: &mut Watch,
        id: &str,
        folders: &BTreeSet<String>,
        looks: std::ops::Range<usize>,
    ) -> Vec<usize> {
        looks.filter(|_| walked(watch, id, folders)).collect()
    }

    #[test]
    fn a_quest_watched_before_the_stream_stopped_is_walked_once_it_has() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = each_with_notes(dir.path(), &[QUEST, OTHER]);
        // A quest is two paths, and this stream starts for no more.
        let (counting, _) = Counting::holding_at_most(2);
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        assert_eq!(watch.to_look_at(QUEST, &notes), (notes.clone(), true));
        assert_eq!(
            watch.to_look_at(QUEST, &notes),
            (BTreeSet::new(), false),
            "watched, so walked no more"
        );
        assert_eq!(watch.to_look_at(OTHER, &notes), (notes.clone(), true));
        assert_eq!(
            watch.to_look_at(QUEST, &notes),
            (notes, true),
            "the stream stopped for the other quest's paths, so nothing is heard of \
             this one, and it was left unwalked as though it were"
        );
    }

    #[test]
    fn a_stream_that_starts_again_is_heard_again_and_both_are_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = each_with_notes(dir.path(), &[QUEST, OTHER]);
        let (counting, starts) = Counting::holding_at_most(2);
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        let said_before = crate::lines::said().len();
        watch.to_look_at(QUEST, &notes);
        watch.to_look_at(OTHER, &notes);
        // Walked once, asking again, and then on its pace.
        assert_eq!(walked_at(&mut watch, QUEST, &notes, 0..15), [0]);
        // With the other quest's paths given back the stream can start.
        watch.forget(OTHER);
        let before = starts.load(std::sync::atomic::Ordering::SeqCst);
        assert_eq!(
            walked_at(&mut watch, QUEST, &notes, 15..20),
            [15],
            "walked as it asked again and the stream started, and no more after"
        );
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            before,
            "the stream ran already, so asking again started none"
        );
        watch
            .early
            .push(Heard::At(scratch.join(QUEST).join("notes").join("a.md")));
        assert_eq!(
            watch.to_look_at(QUEST, &notes),
            (notes, false),
            "a change heard once the stream runs again has its folder walked"
        );
        let said: Vec<String> = crate::lines::said()
            .into_iter()
            .skip(said_before)
            .filter(|line| line.contains("shared hyphae's watch"))
            .collect();
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(
            said[0].contains("didn't start") && said[0].contains("the stream didn't start"),
            "that it stopped wasn't said with its reason: {said:?}"
        );
        assert!(said[1].contains("started again"), "{said:?}");
    }

    #[test]
    fn a_stream_that_can_t_start_has_each_quest_walked_once_in_fifteen_looks() {
        use std::sync::atomic::Ordering;

        let quests: Vec<String> = (0..20)
            .map(|quest| format!("QEST-20261013-0000{quest:02}"))
            .collect();
        let named: Vec<&str> = quests.iter().map(String::as_str).collect();
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = each_with_notes(dir.path(), &named);
        let (mut counting, starts) = Counting::made();
        counting.stall();
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        let mut looks = vec![Vec::new(); quests.len()];
        for look in 0..31 {
            for (quest, looks) in quests.iter().zip(&mut looks) {
                if walked(&mut watch, quest, &notes) {
                    looks.push(look);
                }
            }
        }
        assert_eq!(
            looks[0],
            [0, 1, 16],
            "the quest whose watch found the stream stopped is walked at its next \
             look, and then once in fifteen"
        );
        for (quest, looks) in quests.iter().zip(&looks).skip(1) {
            assert_eq!(looks, &[0, 15, 30], "{quest}");
        }
        assert_eq!(
            starts.load(Ordering::SeqCst),
            4,
            "one start as the stream stopped, then one each time the one quest that \
             asks again is walked, not one a quest a look"
        );

        // A folder newly shared is walked at once, with the rest of its
        // quest, and the quest then keeps its pace from there.
        let both = shared(&["notes", "bench"]);
        assert_eq!(walked_at(&mut watch, &quests[5], &both, 31..47), [31, 46]);
        assert_eq!(starts.load(Ordering::SeqCst), 4, "and it asks for nothing");
    }

    #[test]
    fn a_quest_forgotten_while_it_asks_again_leaves_the_asking_to_the_next_walked() {
        use std::sync::atomic::Ordering;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = each_with_notes(dir.path(), &[QUEST, OTHER]);
        let (mut counting, starts) = Counting::made();
        counting.stall();
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        // The first finds the stream stopped; the other is the next
        // walked, so it asks again.
        watch.to_look_at(QUEST, &notes);
        watch.to_look_at(OTHER, &notes);
        assert_eq!(starts.load(Ordering::SeqCst), 2);
        assert_eq!(walked_at(&mut watch, QUEST, &notes, 0..1), [0]);
        assert_eq!(starts.load(Ordering::SeqCst), 2, "one that doesn't ask");

        watch.forget(OTHER);
        assert_eq!(starts.load(Ordering::SeqCst), 3, "its paths are given back");
        assert_eq!(walked_at(&mut watch, QUEST, &notes, 1..16), [15]);
        assert_eq!(
            starts.load(Ordering::SeqCst),
            4,
            "with the quest that asked again forgotten, nothing asked in its place"
        );
        assert_eq!(
            walked_at(&mut watch, OTHER, &notes, 0..2),
            [0],
            "a quest forgotten and shared again is walked at once, not on the pace \
             it had"
        );
        assert_eq!(starts.load(Ordering::SeqCst), 4, "and asks for nothing");
    }

    #[test]
    fn a_quest_with_nothing_to_watch_leaves_the_asking_to_the_next_walked() {
        use std::sync::atomic::Ordering;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = each_with_notes(dir.path(), &[QUEST]);
        let (mut counting, starts) = Counting::made();
        counting.stall();
        let mut watch = counted(&scratch, &records, counting);
        let notes = shared(&["notes"]);
        watch.to_look_at(QUEST, &notes);
        // Nothing of the other is there, so it has nothing to ask by.
        let mut looks = (Vec::new(), Vec::new());
        for look in 0..17 {
            if walked(&mut watch, OTHER, &notes) {
                looks.0.push(look);
            }
            if walked(&mut watch, QUEST, &notes) {
                looks.1.push(look);
            }
        }
        assert_eq!(looks, (vec![0, 15], vec![0, 15]));
        assert_eq!(
            starts.load(Ordering::SeqCst),
            3,
            "the quest with a folder to watch asked again each time it was walked"
        );
    }

    #[test]
    fn a_quest_forgotten_while_a_folder_and_its_record_are_stale_gives_all_back_at_once() {
        use std::sync::atomic::Ordering;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        for folder in ["notes", "bench"] {
            fs::create_dir_all(scratch.join(QUEST).join(folder)).expect("made");
        }
        fs::create_dir_all(records.join(QUEST)).expect("made");
        let (counting, starts) = Counting::made();
        let mut watch = counted(&scratch, &records, counting);
        watch.to_look_at(QUEST, &shared(&["notes", "bench"]));

        // Heard of whole, the folder and the record go stale, held by the
        // watcher still; a look naming neither watches neither again.
        watch
            .early
            .push(Heard::At(scratch.join(QUEST).join("notes")));
        watch.early.push(Heard::At(records.join(QUEST)));
        watch.to_walk(QUEST, &BTreeSet::new());
        assert_eq!(
            (watch.stale.len(), watch.records_stale.len()),
            (1, 1),
            "the folder and the record went stale: {:?} {:?}",
            watch.stale,
            watch.records_stale
        );
        assert_eq!(
            held_by(&watch),
            BTreeSet::from([
                scratch.join(QUEST).join("bench"),
                scratch.join(QUEST).join("notes"),
                records.join(QUEST),
            ]),
            "stale or not, the watcher holds both folders and the record"
        );

        let before = starts.load(Ordering::SeqCst);
        watch.forget(QUEST);
        let held = held_by(&watch);
        assert!(
            held.is_empty(),
            "forget kept a stale path watched: {held:?}"
        );
        assert_eq!(
            starts.load(Ordering::SeqCst) - before,
            1,
            "forget gave its three paths back in more than one batch"
        );
        assert!(
            watch.stale.is_empty() && watch.records_stale.is_empty(),
            "forget kept the quest stale: {:?} {:?}",
            watch.stale,
            watch.records_stale
        );
    }

    #[test]
    fn a_quest_forgotten_after_a_folder_s_watch_was_refused_gives_all_back_at_once() {
        use std::sync::atomic::Ordering;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        for folder in ["notes", "bench"] {
            fs::create_dir_all(scratch.join(QUEST).join(folder)).expect("made");
        }
        fs::create_dir_all(records.join(QUEST)).expect("made");
        let (counting, starts) = Counting::refusing(scratch.join(QUEST).join("bench"));
        let mut watch = counted(&scratch, &records, counting);
        let both = shared(&["notes", "bench"]);
        assert_eq!(watch.to_look_at(QUEST, &both), (both.clone(), true));
        assert_eq!(
            watch.to_look_at(QUEST, &both),
            (BTreeSet::from([named("bench")]), false),
            "the refused folder is walked again at a later look, and only it"
        );
        assert!(
            watch.stale.is_empty(),
            "a folder the watcher holds nothing of went stale: {:?}",
            watch.stale
        );
        assert_eq!(
            held_by(&watch),
            BTreeSet::from([scratch.join(QUEST).join("notes"), records.join(QUEST)]),
            "the watcher holds all but the folder it refused"
        );

        let before = starts.load(Ordering::SeqCst);
        watch.forget(QUEST);
        let held = held_by(&watch);
        assert!(held.is_empty(), "forget kept a path watched: {held:?}");
        assert_eq!(
            starts.load(Ordering::SeqCst) - before,
            1,
            "forget gave its paths back in more than one batch"
        );
        assert!(
            watch.stale.is_empty() && watch.records_stale.is_empty(),
            "forget kept the quest stale: {:?} {:?}",
            watch.stale,
            watch.records_stale
        );
    }

    #[test]
    fn a_quest_forgotten_after_a_folder_was_refused_partway_gives_it_back_too() {
        use std::sync::atomic::Ordering;

        let dir = tempfile::tempdir().expect("a temporary folder");
        let (scratch, records) = (dir.path().join("scratch"), dir.path().join("records"));
        for folder in ["notes", "bench"] {
            fs::create_dir_all(scratch.join(QUEST).join(folder)).expect("made");
        }
        fs::create_dir_all(records.join(QUEST)).expect("made");
        // Linux's watcher, out of watches partway down a folder, keeps what
        // it took of it, so the folder is held though refused.
        let (counting, starts) = Counting::refusing_partway(scratch.join(QUEST).join("bench"));
        let mut watch = counted(&scratch, &records, counting);
        let both = shared(&["notes", "bench"]);
        assert_eq!(watch.to_look_at(QUEST, &both), (both.clone(), true));
        assert_eq!(
            watch.stale,
            BTreeSet::from([(QUEST.to_owned(), named("bench"))]),
            "a folder refused but held didn't go stale"
        );
        // `bench` comes first, so taking it partway alters what's watched
        // before the refusal stops the batch, and the rest starts again.
        assert_eq!(
            starts.load(Ordering::SeqCst),
            2,
            "a folder taken partway, then the rest, didn't each start the stream"
        );
        assert_eq!(
            watch.to_look_at(QUEST, &both),
            (BTreeSet::from([named("bench")]), false),
            "the folder refused partway is walked again at a later look, and only it"
        );
        assert_eq!(
            watch.stale,
            BTreeSet::from([(QUEST.to_owned(), named("bench"))]),
            "refused partway again, the folder held didn't stay stale"
        );

        let before = starts.load(Ordering::SeqCst);
        watch.forget(QUEST);
        let held = held_by(&watch);
        assert!(
            held.is_empty(),
            "forget kept a folder refused partway watched: {held:?}"
        );
        assert_eq!(
            starts.load(Ordering::SeqCst) - before,
            1,
            "forget gave its paths back in more than one batch"
        );
        assert!(
            watch.stale.is_empty() && watch.records_stale.is_empty(),
            "forget kept the quest stale: {:?} {:?}",
            watch.stale,
            watch.records_stale
        );
    }
}
