//! A look at the presence folder that reads only what moved: the
//! files named since the last look, by a write of the store's own or
//! by its watch, whoever wrote them.
//!
//! Every presence kept moves the store's generation, and the reading
//! made anew for it listed the folder and looked at every file's
//! stamp, though a file was opened only where its stamp had moved. A
//! laptop's node of some 300 presences made its reading anew about
//! 33 times a second so, a sixteenth of all it spent.
//!
//! So each write of the store's and each event of its watch names its
//! file ([`Shared::saw`](super::super::reading::Shared::saw)), and a
//! look takes the names and looks at those files alone, with each
//! file the look before left unread. A staged name is no record and
//! names nothing; its rename names the file. A file gone lets go
//! what was kept of it. A file the watch hears given new times, and
//! finds standing as it was read, names nothing and is opened by no
//! look for it ([`vouched`](super::vouched)). A write of the
//! store's that its watch tells of after costs one look more, never
//! one fewer. The names say what moved, not who wrote it: the end
//! of a link another machine dialled is a process apart with a
//! store of its own, and a session's holder writes there every few
//! seconds.
//!
//! A folder other accounts may write in is closed, and read from the
//! copies this account keeps of what it writes there. Only a store
//! of this account moves a copy, and where another account's file
//! has taken the name, nothing moves in the folder as it does. So a
//! watch made where the folder opens closed hears the copies' folder
//! too, and a copy that moves names its file as a file of the folder
//! does. A file is told at the stamp a look reads it by, its copy's
//! where one stands and its own where none does: a file laid over a
//! name whose copy stands moves nothing, and a copy written with its
//! file moves the generation once, whichever folder tells of it.
//!
//! The folder is listed whole only at the first look; while no watch
//! stands, or the folder is closed and no watch hears its copies, as
//! where it was found open when the watch was made; once a watch
//! began, ended, failed, overflowed, told of the folder or of its
//! copies' folder itself, or named nothing; once the folder turns
//! closed or open; while a whole listing is under way beside
//! it; after a listing that failed; and [`WHOLE_EVERY`] after the
//! last whole listing, whatever was named. A file that last listing
//! finds moved though nothing named it is counted, once the next
//! whole listing begins and no watch has named it at the stamp found,
//! since a watch may tell of a change a moment after a listing read
//! it: the log says the first, the tenth and each ten times as many,
//! with how many, which is the measure of whether the watch can be
//! trusted.
//!
//! Looks may run beside each other, the node's one thread never
//! waiting on another's. Each is numbered as it takes its names, and
//! what a look read of a file is kept only where no look numbered
//! after it has kept that file: what moves after a look took its
//! names is named for the next, so the later look's word is never
//! the older. What a look left unread of a file is its word of that
//! file as much as what it read, so a file waits to be tried again,
//! or stops waiting, only by the look whose word of it is kept. Every
//! look answers what stands kept, whichever look kept it: its answer
//! is whole only where no file waits unread that isn't given up. The
//! names a look took are told to no look after it and
//! stand unkept until it ends, so a look by name that begins beside
//! it looks at those files too, and never answers the folder as it
//! stood before a write of the store's own.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use notify::{EventHandler, EventKind, EventKindMask, RecommendedWatcher};
use serde::Deserialize;
use serde_json::Value;

use super::super::folder::{Folder, Stamp, stamp_at};
use super::super::reading::Shared;
use super::{
    Facts, Folders, Kept, Records, TRIED_EACH, Tried, Unread, alters, is_record, read_of,
    record_names,
};

/// How long a watched folder goes between two whole listings at the
/// most, so a change nothing named is read within it.
pub(super) const WHOLE_EVERY: Duration = Duration::from_secs(60);

/// What a store keeps of its looks at the presence folder, shared by
/// its clones.
#[derive(Debug, Default)]
pub(super) struct Looks(Mutex<Held>);

#[derive(Debug, Default)]
struct Held {
    /// How many looks have begun: the number of the last.
    begun: u64,
    /// How many looks are under way.
    under_way: usize,
    /// How many of those list the folder whole.
    whole_under_way: usize,
    /// When the last whole listing kept began, and whether a watch
    /// heard the folder then: none before the first.
    listed: Option<(Instant, bool)>,
    /// The number of the last whole listing kept.
    whole_at: u64,
    /// The number of the last look that kept each file, for as long
    /// as another look is under way beside it.
    newer: BTreeMap<String, u64>,
    /// The files each look by name under way took as named, by its
    /// number, until it keeps what it read of them.
    taken: BTreeMap<u64, BTreeSet<String>>,
    /// How many files a minute's listing found moved that nothing
    /// named.
    unnamed: u64,
}

/// One look at the folder.
struct Look {
    /// Its number.
    at: u64,
    /// When it began.
    began: Instant,
    /// Whether a watch hears the folder it reads.
    heard: bool,
    /// Whether it lists the folder whole, and then whether only for
    /// the minute since the last listing.
    whole: Option<bool>,
    /// The files named as moved since the look before took them, and
    /// for a look by name those the looks under way beside it took.
    named: BTreeSet<String>,
}

/// What a look made of the files it looked at.
#[derive(Default)]
struct Looked {
    /// Each presence read, or kept as it was where its stamp stands.
    read: BTreeMap<String, Kept>,
    /// Each file gone, or named and no plain file.
    gone: Vec<String>,
    /// Each file not read, as the next look finds it.
    unread: BTreeMap<String, Unread>,
    /// Each file that couldn't be looked at.
    unseen: Vec<String>,
    /// Why the look is short, where it is: the first cause met.
    short: Option<String>,
}

impl Looks {
    fn held(&self) -> MutexGuard<'_, Held> {
        // Each change to it is whole whether or not its thread went on.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What `mend` answers, run while no look is under way and none
    /// begins or keeps what it read; none, with `mend` not run, while
    /// one is, since a look under way may keep what it read before
    /// `mend` over what `mend` kept.
    pub(super) fn at_rest<T>(&self, mend: impl FnOnce() -> T) -> Option<T> {
        let held = self.held();
        (held.under_way == 0).then(mend)
    }
}

/// Whether a count that rose from `before` to `after` passed one, ten
/// or ten times as many again.
fn passed_tenfold(before: u64, after: u64) -> bool {
    let mut at = 1_u64;
    while at <= after {
        if at > before {
            return true;
        }
        let Some(next) = at.checked_mul(10) else {
            break;
        };
        at = next;
    }
    false
}

/// The files of `read`, a listing made only for the minute, that
/// stand otherwise than `kept` holds them though nothing named them,
/// each with the stamp the listing found: those `named`, those left
/// unread before or now (`known`) and those `unseen` are no such file.
fn unnamed_of(
    kept: &BTreeMap<String, Kept>,
    read: &BTreeMap<String, Kept>,
    named: &BTreeSet<String>,
    known: [&BTreeMap<String, Unread>; 2],
    unseen: &[String],
) -> BTreeMap<String, Option<Stamp>> {
    let stamp = |of: &BTreeMap<String, Kept>, name: &str| of.get(name).map(|one| one.stamp);
    let told = |name: &str| {
        named.contains(name)
            || known.iter().any(|unread| unread.contains_key(name))
            || unseen.iter().any(|one| one == name)
    };
    let mut found = BTreeMap::new();
    for name in kept.keys().chain(read.keys()) {
        let stands = stamp(read, name.as_str());
        if !told(name.as_str()) && stamp(kept, name.as_str()) != stands {
            found.insert(name.clone(), stands);
        }
    }
    found
}

/// The stamp a look reads the presence file `name` by, for a watch or
/// a write to tell one change of it from the next: its copy's among
/// `copies`, where a watch hears them and one stands, and else its
/// own in `presence`.
fn stamp_told(presence: &Path, copies: Option<&Path>, name: &str) -> Option<Stamp> {
    let at = |folder: &Path| stamp_at(&folder.join(name)).ok().flatten();
    copies.and_then(at).or_else(|| at(presence))
}

/// Moves `reading`'s generation where `event` may have changed a
/// record in one of `folders`, each record told at the stamp `told`
/// gives its name and path: once however many watches see it, as each
/// record's stamp is new to only the first. A store's readers share
/// one watch, so two see a change only while one is let go as the next
/// is made. A failed or overflowing watch, or one that tells of a
/// folder itself or names nothing, may have missed one, so moves it
/// outright and has the folder read whole ([`Shared::missed`]). A
/// stamp given new permissions moves it too, as a record the store
/// can't read reads as none.
///
/// A record given new times, which the system says by a word of its
/// own and of no write, moves nothing where `stands` says what is
/// kept of it at the stamp found holds for it still
/// ([`Folders::vouches`]); a word that may be of what a record
/// holds ([`alters`]) ends that, whatever stamp it finds
/// ([`Shared::altered`]).
fn moved_in(
    reading: &Shared,
    folders: &[&Path],
    event: &notify::Result<notify::Event>,
    told: impl Fn(&str, &Path) -> Option<Stamp>,
    stands: impl Fn(&str, Stamp) -> bool,
) {
    match event {
        Err(_) => reading.missed(),
        Ok(event) if event.need_rescan() => reading.missed(),
        Ok(event) if matches!(event.kind, EventKind::Access(_)) => {}
        // One that names nothing may be of any file.
        Ok(event) if event.paths.is_empty() => reading.missed(),
        Ok(event) => {
            for path in &event.paths {
                // Of a folder itself, it may be of any file in it.
                if folders.contains(&path.as_path()) {
                    reading.missed();
                }
                let within = |parent: &Path| folders.contains(&parent);
                if !path.parent().is_some_and(within) || !is_record(path) {
                    continue;
                }
                if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                    let stamp = told(name, path);
                    if alters(event.kind) {
                        reading.altered(name, stamp);
                    } else if !stamp.is_some_and(|now| stands(name, now)) {
                        reading.saw(name, stamp);
                    }
                }
            }
        }
    }
}

/// Moves `reading`'s generation where `event` may have changed a
/// record in `presence`, the folder it reads, presence or the leases,
/// each told at its own stamp ([`moved_in`]). A lease is kept by no
/// time given its file, so none stands on a word of its times.
pub(super) fn moves(reading: &Shared, presence: &Path, event: &notify::Result<notify::Event>) {
    moved_in(reading, &[presence], event, own_stamp, |_, _| false);
}

/// A watcher of a store's folders, telling `handler` what changes
/// them and, on a Linux, of a file given new times or permissions:
/// it says that by a word of its own and of no write (`IN_ATTRIB`),
/// which tells a time given from a write
/// ([`vouched`](super::vouched)). A watch that asks for changes
/// alone is told nothing of a file given both its times.
pub(super) fn watcher<F: EventHandler>(handler: F) -> notify::Result<RecommendedWatcher> {
    let times = if cfg!(target_os = "linux") {
        EventKindMask::MODIFY_META
    } else {
        EventKindMask::empty()
    };
    crate::watching::hearing(crate::watching::CHANGES.union(times), handler)
}

/// The stamp of the record `path` itself, as a watch that hears no
/// copies tells it.
fn own_stamp(_: &str, path: &Path) -> Option<Stamp> {
    stamp_at(path).ok().flatten()
}

/// Moves the generation of `store`'s reading where `event` may have
/// changed a presence: a record in `presence` or, where a watch
/// hears them, among its `copies`, each told at the stamp a look
/// reads it by ([`stamp_told`]). One given new times that stands as
/// the store keeps it moves nothing ([`Folders::vouches`]).
pub(super) fn hears(
    store: &Folders,
    presence: &Path,
    copies: &Path,
    event: &notify::Result<notify::Event>,
) {
    let reading = &store.reading;
    let stands = |name: &str, now: Stamp| store.vouches(name, now);
    if reading.copies_watched() {
        let read_by = |name: &str, _: &Path| stamp_told(presence, Some(copies), name);
        moved_in(reading, &[presence, copies], event, read_by, stands);
    } else {
        moved_in(reading, &[presence], event, own_stamp, stands);
    }
}

#[cfg(test)]
impl Folders {
    /// How often this store, or any clone of it, looked at the presence
    /// folder, listing it whole or not.
    pub(crate) fn presence_looks(&self) -> u64 {
        self.counted.looked.load(Ordering::Relaxed)
    }
}

impl Folders {
    /// The folder of this account's alone that keeps a copy of each
    /// presence it writes where the presence folder is closed.
    pub(super) fn copies(&self) -> PathBuf {
        self.claims.join("presence-own")
    }

    /// That folder, where the presence folder opens closed now, for
    /// a watch made now to hear beside it; none where it opens as
    /// this account's own, or not at all.
    pub(super) fn copies_to_hear(&self) -> Option<PathBuf> {
        let closed = self.folder("presence").is_ok_and(|folder| folder.closed());
        closed.then(|| self.copies())
    }

    /// Says the node itself wrote the presence `file`, once the write
    /// has landed, whether or not it took: no clone reads presence as
    /// it stood before from here, and a watch that sees the write
    /// after finds it seen, told as it is at the stamp a look reads
    /// the file by ([`stamp_told`]).
    pub(super) fn wrote(&self, file: &str) {
        let copies = self.reading.copies_watched().then(|| self.copies());
        let stamp = stamp_told(&self.presence(), copies.as_deref(), file);
        self.reading.saw(file, stamp);
        self.reading.moved();
    }

    /// [`Self::presence_records`] as of `now`, which times how long a
    /// file has gone unread, when a scan last said it came up short
    /// and when the folder was last listed whole.
    pub(super) fn presence_records_at(&self, now: Instant) -> Records {
        // A folder that can't be opened, such as a link put in its place,
        // holds no presence, though one that can't for a while may.
        // As a test asks, the next open refused for a while.
        #[cfg(test)]
        let folder_refused = self.counted.refusing_folder.swap(false, Ordering::AcqRel);
        #[cfg(not(test))]
        let folder_refused = false;
        let folder = if folder_refused {
            Err(io::Error::from(io::ErrorKind::Interrupted))
        } else {
            self.folder("presence")
        };
        let folder = match folder {
            Ok(folder) => folder,
            Err(error) => {
                *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = Arc::default();
                // Nothing is kept, so the next look lists the folder.
                self.reading.missed();
                let why = format_args!("its folder couldn't be opened: {error}");
                return self.short_of(Vec::new(), now, why);
            }
        };
        // What was kept is shared, not taken, and the lock let go before
        // the look, which lasts as long as a contended disk takes: held
        // across it, every other reader of presence waited, the node's
        // one thread among them, and taken, a reader beside it found
        // none kept and opened every file on that thread.
        let kept = Arc::clone(&self.kept.lock().unwrap_or_else(PoisonError::into_inner));
        // The files the last look left unread, each carried on while it
        // is still there and unread.
        let waited = self.patience().unread.clone();
        // What is read of a closed folder is this account's copies,
        // heard only where a watch of their folder stands.
        let heard = !folder.closed() || self.reading.copies_watched();
        let look = self.look_begins(now, self.reading.watched() && heard);
        let names: Vec<String> = if look.whole.is_some() {
            // A listing that fails says nothing of what the folder holds,
            // so it is never read as empty: the presences last read
            // stand, and the reading only until the next call, as one
            // that missed a file does.
            #[cfg(test)]
            self.counted.listed.fetch_add(1, Ordering::Relaxed);
            // As a test asks, the next listing refused for a while.
            #[cfg(test)]
            let refused = self.counted.refusing_listing.swap(false, Ordering::AcqRel);
            #[cfg(not(test))]
            let refused = false;
            let listed = if refused {
                Err(io::Error::from(io::ErrorKind::Interrupted))
            } else {
                folder.names()
            };
            match listed {
                Ok(names) => record_names(names).collect(),
                Err(error) => {
                    self.look_fails(&look);
                    let why = format_args!("its folder couldn't be listed: {error}");
                    return self.short_of(read_of(&kept), now, why);
                }
            }
        } else {
            let unread = waited.keys().filter(|name| !look.named.contains(*name));
            look.named.iter().chain(unread).cloned().collect()
        };
        let looked = self.looks_at(&folder, &look, names, (&kept, &waited), now);
        // Held here by a test, a look has read its files and kept none.
        #[cfg(test)]
        self.at_scan();
        // Let go before what was read is kept, so the map is mended
        // where it lies, not copied.
        drop(kept);
        let short = looked.short.clone();
        let (kept, again, waits) = self.keeps_looked(&look, looked, &waited);
        if let Some(why) = &short {
            self.says_short(now, format_args!("{why}"));
        }
        Records {
            read: read_of(&kept),
            // What stands kept is answered, so a file a look beside this
            // one left unread is as much missing from it as one this
            // look couldn't read.
            whole: short.is_none() && !waits,
            again,
            bodiless: kept.values().any(|one| one.body.is_none()),
        }
    }

    /// Begins a look at `now` at the presence folder, which a watch
    /// hears or doesn't (`heard`): numbered, taking the files named
    /// since the last, and listing the folder whole only where the
    /// module's note says. A look by name takes up the names each
    /// look under way took and has yet to keep, and leaves its own to
    /// be taken up so until it keeps what it read. A whole listing
    /// counts the files the last minute's listing found unnamed that
    /// nothing has named since.
    fn look_begins(&self, now: Instant, heard: bool) -> Look {
        let mut held = self.looks.held();
        held.begun += 1;
        held.under_way += 1;
        let told = self.reading.took();
        let first = told.is_none();
        let (mut named, anything) = told.unwrap_or_default();
        let since = |(at, _): (Instant, bool)| now.saturating_duration_since(at);
        let due = held
            .listed
            .is_none_or(|listed| since(listed) >= WHOLE_EVERY);
        let unheard = !heard || held.listed.is_none_or(|(_, heard)| !heard);
        let forced = first || anything || unheard || held.whole_under_way > 0;
        let whole = (due || forced).then_some(!forced);
        let mut found = None;
        if whole.is_some() {
            held.whole_under_way += 1;
            let left = self.reading.left_unnamed();
            let before = held.unnamed;
            let more = u64::try_from(left.len()).unwrap_or(u64::MAX);
            held.unnamed = before.saturating_add(more);
            if passed_tenfold(before, held.unnamed) {
                found = left.into_iter().next().map(|first| (more, first));
            }
        }
        let (at, count) = (held.begun, held.unnamed);
        // A listing looks at every file, and has every look beside it
        // list, so only a look by name leaves its names or takes up
        // another's.
        if whole.is_none() {
            let own = named.clone();
            for taken in held.taken.values() {
                named.extend(taken.iter().cloned());
            }
            if !own.is_empty() {
                held.taken.insert(at, own);
            }
        }
        drop(held);
        if let Some((more, first)) = found {
            said!(
                "{more} of the presence files moved that nothing named, the first {}: \
                 neither this store's watch nor a write of its own told of it, so it was \
                 read only by the listing made each {}s; {count} so far, said at the \
                 first, the tenth and each ten times as many",
                first.escape_debug(),
                WHOLE_EVERY.as_secs()
            );
        }
        Look {
            at,
            began: now,
            heard,
            whole,
            named,
        }
    }

    /// Ends `look`, a whole listing whose listing failed: nothing it
    /// took is kept, so the next look lists the folder.
    fn look_fails(&self, look: &Look) {
        let mut held = self.looks.held();
        held.under_way -= 1;
        held.whole_under_way -= usize::from(look.whole.is_some());
        if held.under_way == 0 {
            held.newer.clear();
        }
        drop(held);
        self.reading.missed();
    }

    /// What `look` makes at `now` of each of `names` in `folder`, given
    /// what was `kept` of each and which the look before `waited` on
    /// unread. Each file is only looked at, never opened, unless its
    /// stamp moved.
    fn looks_at(
        &self,
        folder: &Folder,
        look: &Look,
        names: Vec<String>,
        (kept, waited): (&BTreeMap<String, Kept>, &BTreeMap<String, Unread>),
        now: Instant,
    ) -> Looked {
        #[cfg(test)]
        self.counted.looked.fetch_add(1, Ordering::Relaxed);
        // The one place what a presence says of its session is read from
        // it: once as its file changes, and kept beside it.
        let facts_of = |body: &Value| {
            #[cfg(test)]
            self.counted.parsed.fetch_add(1, Ordering::Relaxed);
            let facts = Facts::deserialize(body).ok().map(Arc::new);
            // Read anew, so whose process it names may be new too.
            facts.inspect(|facts| self.hands(facts))
        };
        let pending = waited.values().filter(|one| !one.given_up).count();
        let mut looked = Looked::default();
        for name in names {
            let stamp = match folder.stamp(&name) {
                Ok(Some(stamp)) => stamp,
                // Gone since it was listed or named.
                Ok(None) => {
                    looked.gone.push(name);
                    continue;
                }
                // Named, and no plain file: a listing leaves such a
                // name out.
                Err(error)
                    if look.whole.is_none() && error.kind() == io::ErrorKind::InvalidData =>
                {
                    looked.gone.push(name);
                    continue;
                }
                Err(error) => {
                    looked.short.get_or_insert_with(|| {
                        format!("couldn't look at {}: {error}", name.escape_debug())
                    });
                    if let Some(one) = waited.get(&name) {
                        looked.unread.insert(name.clone(), *one);
                    }
                    looked.unseen.push(name);
                    continue;
                }
            };
            if let Some(same) = self.kept_same(kept, &name, self.read_at(kept, &name, stamp)) {
                looked.read.insert(name, same);
                continue;
            }
            let last = waited.get(&name);
            // Whether another file is unread and not given up, so that
            // what fails this one may be no fault of its own.
            let beside = pending > usize::from(last.is_some_and(|one| !one.given_up));
            match self.presence_tried(folder, &name, stamp, (last, beside), now) {
                Tried::Kept(read) => {
                    let read = read.shared_with(kept.get(&name), facts_of);
                    looked.read.insert(name, read);
                }
                Tried::Gone => looked.gone.push(name),
                Tried::Unread(one, why) => {
                    if let Some(why) = why {
                        looked.short.get_or_insert(why);
                    }
                    looked.unread.insert(name, one);
                }
            }
        }
        looked
    }

    /// Mends the files the looks wait on unread by what `look` made of
    /// those it `looked` at, each only where `keeps` says its word of
    /// the file is kept: a whole listing's in the place of all that
    /// waited, and a look by name's where each lay. A file whose word
    /// yields to a later look's waits, or doesn't, as that look left
    /// it: mended whatever the later look kept, a file that one found
    /// unread, and this one read, was neither kept nor waited on nor
    /// named, and its session read as gone until the minute's listing.
    /// Answers when a file read as none is next tried, and whether one
    /// waits that isn't given up, by whichever look.
    fn keeps_unread(
        &self,
        look: &Look,
        looked: &Looked,
        keeps: impl Fn(&str) -> bool,
    ) -> (Option<Instant>, bool) {
        let mut patience = self.patience();
        if look.whole.is_some() {
            patience.unread.retain(|name, _| !keeps(name));
        } else {
            let (gone, unseen) = (looked.gone.iter(), looked.unseen.iter());
            for name in gone.chain(unseen).chain(looked.read.keys()) {
                if keeps(name) {
                    patience.unread.remove(name);
                }
            }
        }
        let unread = looked.unread.iter().filter(|(name, _)| keeps(name));
        patience
            .unread
            .extend(unread.map(|(name, one)| (name.clone(), *one)));
        let given_up = patience.unread.values().filter(|one| one.given_up);
        let again = given_up.map(|one| one.tried + TRIED_EACH).min();
        let waits = patience.unread.values().any(|one| !one.given_up);
        (again, waits)
    }

    /// Keeps what `look` made of the files it `looked` at, and answers
    /// every presence kept after it, with when a file read as none is
    /// next tried and whether a file waits unread that isn't given up.
    /// A whole listing is kept in the place of all that
    /// was, and a look by name mends what was kept where it lies, each
    /// only where no look numbered after it has kept the same; a file
    /// that couldn't be looked at is named again for the next look. An
    /// `at` held of a file gone is let go, and the files left unread
    /// are kept for the next look, which `waited` on those before, by
    /// the same rule as what was read ([`Self::keeps_unread`]).
    fn keeps_looked(
        &self,
        look: &Look,
        looked: Looked,
        waited: &BTreeMap<String, Unread>,
    ) -> (Arc<BTreeMap<String, Kept>>, Option<Instant>, bool) {
        if look.whole.is_some() {
            let mut said = self.said();
            said.retain(|name, _| {
                looked.read.contains_key(name) || looked.unread.contains_key(name)
            });
        } else {
            let mut said = self.said();
            for name in &looked.gone {
                said.remove(name);
            }
        }
        let mut held = self.looks.held();
        let beside = held.under_way > 1;
        held.whole_under_way -= usize::from(look.whole.is_some());
        held.taken.remove(&look.at);
        // Where a whole listing numbered after this look was kept, it
        // read every file after this look took its names.
        let covered = held.whole_at > look.at;
        let later = |newer: &BTreeMap<String, u64>, name: &str| {
            newer.get(name).is_some_and(|at| *at > look.at)
        };
        // Mended once the looks are held, so by the word that is kept:
        // none of this look's where a later listing covers it, and none
        // of a file a later look kept.
        let keeps = |name: &str| !covered && !later(&held.newer, name);
        let (again, waits) = self.keeps_unread(look, &looked, keeps);
        let Looked {
            mut read,
            gone,
            unread,
            unseen,
            short: _,
        } = looked;
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        match look.whole {
            _ if covered => {}
            Some(minute) => {
                if minute && !beside && held.newer.is_empty() {
                    let known = [waited, &unread];
                    let found = unnamed_of(&kept, &read, &look.named, known, &unseen);
                    self.reading.found_unnamed(found);
                }
                for (name, at) in &held.newer {
                    if *at > look.at {
                        match kept.get(name) {
                            Some(one) => read.insert(name.clone(), one.clone()),
                            None => read.remove(name),
                        };
                    }
                }
                *kept = Arc::new(read);
                held.whole_at = look.at;
                held.listed = Some((look.began, look.heard));
                held.newer.retain(|_, at| *at > look.at);
            }
            None => {
                let map = Arc::make_mut(&mut *kept);
                let let_go = gone.into_iter().chain(unread.into_keys());
                for name in let_go.chain(unseen.iter().cloned()) {
                    if !later(&held.newer, name.as_str()) {
                        map.remove(&name);
                        if beside {
                            held.newer.insert(name, look.at);
                        }
                    }
                }
                for (name, one) in read {
                    if !later(&held.newer, name.as_str()) {
                        if beside {
                            held.newer.insert(name.clone(), look.at);
                        }
                        map.insert(name, one);
                    }
                }
            }
        }
        held.under_way -= 1;
        if held.under_way == 0 {
            held.newer.clear();
        }
        let stands = Arc::clone(&*kept);
        drop(kept);
        drop(held);
        for name in &unseen {
            self.reading.name(name);
        }
        (stands, again, waits)
    }
}
