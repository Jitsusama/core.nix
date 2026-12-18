//! The node's index of the quests its machine's store holds, as the
//! kind [`KIND`]: one record a quest, saying what its README's front
//! matter and first heading say of it and naming each of its documents
//! with its size. No body is held or said, so the index tells a reader
//! what there is to ask for and nothing of what any of it says.
//!
//! A forage is a cell's and goes with it; a hypha is the quest itself,
//! there while its folder is, whether or not any cell works on it. A
//! quest is a folder of the store whose name is a plain one and whose
//! `README.md` is a regular file. Its documents are that README, its
//! `JOURNEY.md`, and each `.md` file plainly named in `plans/`,
//! `research/`, `briefs/` and `reports/`. Attachments, scratch,
//! sessions and memory are no documents and are never named. Nothing is
//! read through a link: a quest's folder is opened as a folder, and
//! its README, its documents' folders and their files are each looked
//! at and opened from the folder that holds them, never by a path, so
//! one swapped for a link while the store is looked at leads nowhere.
//!
//! Every word a record says is the README's own writing, so each is
//! bounded: a title is drawn on one line and cut, and a status, a
//! priority or a parent that isn't one plain word says nothing. Nor
//! does any of the four that is shaped like a token, nor is a folder
//! or a file so named a quest or a document
//! ([`document::shape_of`]): a README holding one is kept when it is
//! asked for, and its record is listed to every reader, so the record
//! says no more of it than the document would. A
//! README is read only as far as [`readme::README_READ`], and only when its
//! length or time changed since it was last read; a document is never
//! opened, only measured. What a look costs is bounded too, since
//! whoever writes the store decides how much there is to walk: the
//! entries of the store and of a quest's folders it walks, the names
//! it holds, and the bytes of READMEs it reads, each have a most.
//!
//! One word of a record is the node's own and none of the README's:
//! whether the node still shares the quest, which it does while its
//! own folder keeps a ledger of it ([`shared`]).
//!
//! The node runs on one thread, so the store is looked at off it: before
//! a get or a list takes its turn, where it wasn't within a
//! [`LOOKED_EVERY`], and each [`ROUND`] while anything watches the
//! kind. A node nobody asks reads nothing. A look is made on a thread
//! of its own, one at a time, so nothing that asks is held to how long
//! the store takes: the reader whose ask begins one waits on it no
//! longer than a [`LOOK_WAIT`], as one does that finds the first look
//! under way, and any other that finds one under way is answered with
//! what the look before it found. A look under way past that wait
//! goes on, and the log says so once while looks stay so slow; one
//! under way [`STALLED_WAITS`] such waits reads as a store that can't
//! be read until it ends. A store that can't be read leaves the
//! index as it stood. A fault of the disk under one quest leaves
//! that quest's folder out and the look goes on, as far as a most of
//! them; any other fault met at a quest stops the look, the two
//! lists named where a fault is sorted (`walk::of_one_quest`). The kind is the node's own socket's: the worker socket lists
//! no kind of it, and answers a session that reads the realm by an ask
//! of its own ([`super::worker`]), a page of records at a time
//! ([`Hyphae::after`]) or one, by its id or by the tag its id ends
//! in ([`Hyphae::named`]).

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::ops::Bound;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::{Notify, OwnedSemaphorePermit, Semaphore, watch};

use self::readme::Quieted;
#[cfg(test)]
use self::readme::{README_READ, read_readme};
use self::walk::{Indexed, MOST, Most, OnDisk, Read, Walk};
#[cfg(test)]
use self::walk::{MOST_DOCUMENTS, folder_in, index, stamp_in};
use super::Shared;
use crate::daemon;
use crate::share::exchange::Places;
use crate::store::Store;

mod by_tag;
pub(super) mod counted;
mod elsewhere;
pub(super) mod kept;
mod readme;
mod shared;
#[cfg(test)]
pub(super) mod tests;
mod walk;
pub(super) use elsewhere::NoCopy;

/// The kind of record that is one quest this machine's store holds.
pub(super) const KIND: &str = "hypha";

/// The fields of a hypha that move while it stands.
pub(super) const LIVE: [&str; 7] = [
    "title",
    "status",
    "priority",
    "parent",
    "documents",
    "more",
    "shared",
];

/// How often the store is looked at while anything watches the kind.
const ROUND: Duration = Duration::from_secs(5);

/// The least time between two looks at the store, so readers asking one
/// after another share a look.
const LOOKED_EVERY: Duration = Duration::from_secs(1);

/// How long a reader waits on a look from when it began: the reader
/// whose ask began it, and one that finds the first look at a store
/// under way, which holds nothing to answer it with meanwhile. Past
/// it a reader is answered with what is held, nothing where that is
/// nothing, sooner than hold a thread on a store that doesn't answer.
/// A test's readers wait a minute, so a machine too busy to end a
/// look in five seconds fails none of them as a wrong answer.
const LOOK_WAIT: Duration = Duration::from_secs(if cfg!(test) { 60 } else { 5 });

/// How many of its readers' waits a look is under way before what is
/// held reads as a store that can't be read ([`Reading::Cant`]): a
/// minute, past which a reader is told to ask again sooner than
/// answered with what a store that stopped answering held before.
const STALLED_WAITS: u32 = 12;

/// How many of the worker socket's readers wait on a look at once
/// ([`Hyphae::turn`]); a reader past them is answered with what is
/// held.
const LOOKING_AT_ONCE: usize = 2;

/// How many quests this node asks of the machine it hangs from at
/// once ([`Hyphae::asking`]): as many as that machine's link answers
/// at once, so an agents' machine's sessions never hold more of it than it
/// gives.
const ASKING_AT_ONCE: usize = 2;

/// How long an ask past [`ASKING_AT_ONCE`] waits for a turn, in the
/// order it came, before it is told to ask again: as long as an ask
/// for a document waits for its own. A test gives its node a wait of
/// its own.
const ASKING_WAIT: Duration = Duration::from_secs(10);

/// The most lines a minute the log says of one reader of the index,
/// each once ([`Hyphae::told_of`]).
const TOLD_MOST: usize = 64;

/// How long a line said of a reader is left unsaid after.
const TOLD_AGAIN: Duration = Duration::from_secs(60);

/// The most quests one look names in the log as saying a word shaped
/// like a token.
const QUIETED_NAMED: usize = 8;

/// What the log is told of a store a look held to `most` found past
/// one or couldn't read; none where it is neither.
fn stands(found: &io::Result<Indexed>, most: &Most) -> Option<String> {
    let found = match found {
        Ok(found) => found,
        Err(error) => {
            return Some(format!(
                "mycelium: the store of hyphae can't be read, so its index stands as it \
                 was: {error}"
            ));
        }
    };
    let cut = found.cut.then(|| {
        format!(
            "holds more entries than the {} the node walks, so it indexes those it reached",
            most.seen
        )
    });
    let past = (found.past > 0).then(|| {
        format!(
            "holds {} more hyphae than the {} the node indexes, so those last by id are in no \
             list",
            found.past, most.held
        )
    });
    let unread = (found.unread > 0).then(|| {
        format!(
            "holds {} hyphae a look had no bytes left to read the README of, past the {} it \
             reads, so they are in no list until a later look",
            found.unread, most.reads
        )
    });
    let unwalked = (found.unwalked > 0).then(|| {
        format!(
            "holds {} hyphae whose folders a look had no entries left to walk, past the {} it \
             walks, so they name their README and journey alone",
            found.unwalked, most.walked_in_all
        )
    });
    // Last, since it ends in the folders' names.
    let left_out = (!found.left_out.is_empty()).then(|| {
        let named: Vec<String> = found
            .left_out
            .iter()
            .map(|(id, fault)| format!("{id} ({})", io::Error::from(*fault)))
            .collect();
        format!(
            "holds {} folders a look left out for a fault of the disk under each, so none is \
             in a list until a look reads it: {}",
            named.len(),
            named.join(", ")
        )
    });
    let said: Vec<String> = cut
        .into_iter()
        .chain(past)
        .chain(unread)
        .chain(unwalked)
        .chain(left_out)
        .collect();
    (!said.is_empty()).then(|| format!("mycelium: the store of hyphae {}", said.join(", and ")))
}

/// What the log is told of the READMEs a look read that say a word
/// shaped like a token: which quests' which words, and each shape,
/// since a record that says no title reads as a README with none.
fn unsaid(quieted: &[(String, Quieted)]) -> Option<String> {
    let named: Vec<String> = quieted
        .iter()
        .take(QUIETED_NAMED)
        .map(|(id, (word, shape))| format!("{id}'s {word} ({shape})"))
        .collect();
    let more = match quieted.len().saturating_sub(QUIETED_NAMED) {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    (!named.is_empty()).then(|| {
        format!(
            "mycelium: a hypha's README says a word shaped like a token, which its record \
             leaves unsaid: {}{more}",
            named.join(", ")
        )
    })
}

/// How what is held stands to the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reading {
    /// No look has ended, so nothing held says nothing of the store.
    NotYet = 0,
    /// The last look read the store: what is held is what it held.
    Read = 1,
    /// The last look couldn't read the store, or the one under way
    /// has been so for [`STALLED_WAITS`] waits, so what is held is
    /// what an earlier one found, or nothing.
    Cant = 2,
}

/// How a quest stands in the index, as last looked at.
pub(super) enum Holding {
    /// Its record.
    Held(daemon::Record),
    /// The index holds none of it.
    Unheld,
    /// The last look left its folder out for a fault of the disk
    /// under it, so nothing says whether the store holds it.
    LeftOut,
    /// It was asked for by a tag more than one quest's id ends in
    /// ([`Hyphae::named`]): how many, and what its asker is told,
    /// which names them.
    Many(usize, String),
}

/// What a look reads and leaves, which the node shares with the
/// thread that makes one.
struct Kept {
    /// The quest store, if the node has one.
    store: Option<PathBuf>,
    /// What a look is held to.
    most: Most,
    /// How long a reader waits on a look from when it began.
    patience: Duration,
    /// What walks the store for a look.
    walk: Box<dyn Walk>,
    /// What a look keeps for the next, and how the one under way
    /// stands.
    looking: Mutex<Looking>,
    /// Woken as a look ends.
    ended: Condvar,
    /// The record of each quest, by its key.
    held: Mutex<BTreeMap<String, daemon::Record>>,
    /// The id of each folder the last look that read the store left
    /// out, let go by the first that reads its folder again. Written
    /// and read only while `held` is held shut, so both are of the
    /// one look.
    left_out: Mutex<BTreeSet<String>>,
    /// Told as what is held changes.
    told: watch::Sender<u64>,
    /// How the last look stood to the store, as a [`Reading`].
    read: AtomicU8,
}

/// The quests this machine's store holds, as last looked at.
pub(super) struct Hyphae {
    /// The machine whose quests these are, as a refusal that names
    /// it says it ([`Self::on`]).
    here: String,
    /// What a look reads and leaves.
    kept: Arc<Kept>,
    /// Woken as a watch of the kind begins, which looks at once.
    asked: Notify,
    /// The turns [`LOOKING_AT_ONCE`] gives out.
    turns: Arc<Semaphore>,
    /// The turns [`ASKING_AT_ONCE`] gives out.
    asking: Arc<Semaphore>,
    /// How long an ask past them waits for a turn ([`ASKING_WAIT`]).
    asking_wait: Duration,
    /// What the log was told of each reader of the index within the
    /// last minute, and since when.
    told_of: Mutex<BTreeMap<String, (Instant, BTreeSet<String>)>>,
    /// The quests read from another machine, and which.
    pub(super) elsewhere: elsewhere::Elsewhere,
    /// The quests no machine beside this one held, a while.
    pub(super) unheld: elsewhere::Unheld,
    /// The views read from a copy, and those refused for want of one.
    pub(super) copies: elsewhere::Copies,
}

/// What a look keeps for the next, and how the one under way stands.
#[derive(Default)]
struct Looking {
    /// Each README as last read.
    read: Read,
    /// When the last look at the store ended.
    at: Option<Instant>,
    /// Since when a look is under way, while one is.
    under_way: Option<Instant>,
    /// How many looks have ended, by which a reader waiting on one
    /// knows it from the next.
    ended: u64,
    /// Whether the reader whose ask began the look under way waits on
    /// it still, and so says what it leaves to say.
    waited: bool,
    /// Whether the log was told a look outlasted a reader's wait, so
    /// it is said once while looks stay so slow.
    slow: bool,
    /// What looks that ended left the readers that began them to tell
    /// the log.
    lines: Vec<String>,
    /// What the log was last told of how the store stands, where it is
    /// past a most or can't be read, so it is said once while it stays
    /// so.
    said: Option<String>,
}

impl Hyphae {
    /// Nothing looked at yet, the quests to be read from `store`; with
    /// none, no quest is ever held.
    pub(super) fn at(store: Option<PathBuf>) -> Self {
        Self::held_to(store, MOST, LOOK_WAIT)
    }

    /// Nothing looked at yet, the quests to be read from the store
    /// `sharing` names, each record saying whether the node keeps a
    /// ledger of its quest in its own folder there; with none, no
    /// quest is ever held.
    pub(super) fn of(sharing: Option<&Places>) -> Self {
        let Some(places) = sharing else {
            return Self::at(None);
        };
        let walk = shared::Sharing::among(places.ledgers());
        let store = Some(places.quests.clone());
        Self::walked_by(store, (MOST, LOOK_WAIT), Box::new(walk))
    }

    /// Nothing looked at yet, the quests to be read from `store` by
    /// looks held to `most`, a reader waiting on one no longer than
    /// `patience`.
    fn held_to(store: Option<PathBuf>, most: Most, patience: Duration) -> Self {
        Self::walked_by(store, (most, patience), Box::new(OnDisk))
    }

    /// Nothing looked at yet, the quests to be read from `store` by
    /// looks that `walk` makes, held to `most`, a reader waiting on
    /// one no longer than `patience`.
    fn walked_by(
        store: Option<PathBuf>,
        (most, patience): (Most, Duration),
        walk: Box<dyn Walk>,
    ) -> Self {
        Self {
            here: "this node".to_owned(),
            kept: Arc::new(Kept {
                store,
                most,
                patience,
                walk,
                looking: Mutex::default(),
                ended: Condvar::new(),
                held: Mutex::default(),
                left_out: Mutex::default(),
                told: watch::Sender::new(0),
                read: AtomicU8::new(Reading::NotYet as u8),
            }),
            asked: Notify::new(),
            turns: Arc::new(Semaphore::new(LOOKING_AT_ONCE)),
            asking: Arc::new(Semaphore::new(ASKING_AT_ONCE)),
            asking_wait: ASKING_WAIT,
            told_of: Mutex::default(),
            elsewhere: elsewhere::Elsewhere::default(),
            unheld: elsewhere::Unheld::default(),
            copies: elsewhere::Copies::default(),
        }
    }

    /// This index, a refusal of its own naming `machine` as the one
    /// that holds its quests, where it would else say «this node».
    pub(super) fn on(mut self, machine: &str) -> Self {
        machine.clone_into(&mut self.here);
        self
    }

    /// Told as what is held changes. A watch begins by asking this, so
    /// the store is looked at then, and what its first answer lacked
    /// follows as a change.
    pub(super) fn told(&self) -> watch::Receiver<u64> {
        self.asked.notify_one();
        self.kept.told.subscribe()
    }

    /// The record of each quest held, as last looked at. It reads no
    /// file, so it holds no reader up.
    pub(super) fn records(&self) -> BTreeMap<String, daemon::Record> {
        self.held().clone()
    }

    /// How the quest `id` stands in the index, as last looked at: its
    /// record, and no other copied for it, or whether a look left it
    /// out where it holds none.
    pub(super) fn holding(&self, id: &str) -> Holding {
        let held = self.held();
        if let Some(record) = held.get(&daemon::key(KIND, id)) {
            return Holding::Held(record.clone());
        }
        let left_out = self.kept.left_out();
        if left_out.contains(id) {
            Holding::LeftOut
        } else {
            Holding::Unheld
        }
    }

    /// The records after the quest `after` by id, or from the first:
    /// at most `most` of them and `bytes` of them, whole records only
    /// and the first whatever its length, and how many more follow
    /// those. No record past the page is copied for it.
    pub(super) fn after(
        &self,
        after: Option<&str>,
        (most, bytes): (usize, usize),
    ) -> (Vec<daemon::Record>, usize) {
        let from = after.map_or(Bound::Unbounded, |after| {
            Bound::Excluded(daemon::key(KIND, after))
        });
        let held = self.held();
        let mut rest = held.range((from, Bound::Unbounded)).peekable();
        let (mut page, mut left) = (Vec::new(), bytes);
        while let Some((_, record)) = rest.peek() {
            let length = record.as_str().len();
            if page.len() == most || (!page.is_empty() && length > left) {
                break;
            }
            left = left.saturating_sub(length);
            page.push((*record).clone());
            rest.next();
        }
        (page, rest.count())
    }

    /// How what is held stands to the store. A node with no store
    /// holds none, which is read.
    pub(super) fn reading(&self) -> Reading {
        match self.kept.read.load(Ordering::Relaxed) {
            _ if self.kept.store.is_none() => Reading::Read,
            0 => Reading::NotYet,
            1 => Reading::Read,
            _ => Reading::Cant,
        }
    }

    /// A turn to wait on a look at the store for a reader on the
    /// worker socket, held until its wait ends; none while
    /// [`LOOKING_AT_ONCE`] are out, so readers asking at once hold
    /// that many threads and no more, and the rest are answered with
    /// what is held.
    pub(super) fn turn(&self) -> Option<OwnedSemaphorePermit> {
        Arc::clone(&self.turns).try_acquire_owned().ok()
    }

    /// A turn to ask the machine this node hangs from for a quest it
    /// doesn't hold, held until that machine answers or the wait on
    /// it ends. While [`ASKING_AT_ONCE`] are out it is waited for,
    /// each asker in the order it came, so one asking again and
    /// again takes no turn ahead of another's; none where none came
    /// within the node's wait for one ([`ASKING_WAIT`]).
    pub(super) async fn asking(&self) -> Option<OwnedSemaphorePermit> {
        let turn = Arc::clone(&self.asking).acquire_owned();
        tokio::time::timeout(self.asking_wait, turn)
            .await
            .ok()?
            .ok()
    }

    /// Says on the node's log that `who` `read` of the index: a line
    /// once a minute, and of one reader at most [`TOLD_MOST`] lines a
    /// minute, the next saying only that more was read. Whoever asks
    /// picks the quest a line names, so how long the log grows isn't
    /// theirs to choose.
    pub(super) fn told_of(&self, who: &str, read: &str) {
        let mut told = self.told_of.lock().unwrap_or_else(PoisonError::into_inner);
        told.retain(|_, (since, _)| since.elapsed() < TOLD_AGAIN);
        let (_, said) = told
            .entry(who.to_owned())
            .or_insert_with(|| (Instant::now(), BTreeSet::new()));
        if said.len() > TOLD_MOST || said.contains(read) {
            return;
        }
        if said.len() == TOLD_MOST {
            said!("{who} read more of the hyphae than the log names in a minute");
        } else {
            said!("{who} {read}");
        }
        said.insert(read.to_owned());
    }

    /// Has the store looked at for a reader that asked at `asked`,
    /// unless a look ended within a [`LOOKED_EVERY`] before, and waits
    /// on the look no longer than a [`LOOK_WAIT`] from when it began.
    /// One look is made at a time, on a thread of its own: a reader
    /// that finds one under way takes what the look before it found,
    /// and waits on it only where there was none before. Where no
    /// look was begun since one just ended, how long until one would
    /// be.
    pub(super) fn ready(&self, asked: Instant) -> Option<Duration> {
        let store = self.kept.store.as_ref()?;
        let mut looking = self.looking();
        let began = looking.under_way.is_none();
        if began {
            let fresh_until = looking.at.map(|at| at + LOOKED_EVERY);
            if let Some(wait) = fresh_until.and_then(|until| until.checked_duration_since(asked))
                && !wait.is_zero()
            {
                return Some(wait.min(LOOKED_EVERY));
            }
            if let Err(error) = self.kept.begin(&mut looking, store.clone(), asked) {
                self.kept.unbegun(looking, &error);
                return None;
            }
        } else {
            // A look that long under way is a store that stopped
            // answering, which what was held before says nothing of.
            let stalled = self.kept.patience * STALLED_WAITS;
            if (looking.under_way).is_some_and(|since| since.elapsed() >= stalled) {
                let cant = Reading::Cant as u8;
                self.kept.read.store(cant, Ordering::Relaxed);
            }
            if looking.at.is_some() {
                return None;
            }
        }
        self.kept.wait(looking, began);
        None
    }

    /// What a look keeps for the next, held shut.
    fn looking(&self) -> MutexGuard<'_, Looking> {
        self.kept.looking()
    }

    fn held(&self) -> MutexGuard<'_, BTreeMap<String, daemon::Record>> {
        self.kept.held()
    }

    /// Keeps the index true to the store while anything watches it: a
    /// look as a watch begins, or once the look before it is a
    /// [`LOOKED_EVERY`] old, and one each `round` after while any
    /// stands, each on a thread of its own, for as long as it is
    /// polled. With no watch standing it waits on one beginning and on
    /// nothing else, so a node nobody asks neither reads nor wakes.
    pub(super) async fn keep(self: Arc<Self>, round: Duration) {
        loop {
            let begun = if self.kept.told.receiver_count() == 0 {
                self.asked.notified().await;
                true
            } else {
                tokio::select! {
                    () = self.asked.notified() => true,
                    () = tokio::time::sleep(round) => false,
                }
            };
            if !begun && self.kept.told.receiver_count() == 0 {
                continue;
            }
            let hyphae = Arc::clone(&self);
            let looked = tokio::task::spawn_blocking(move || hyphae.ready(Instant::now()));
            match looked.await {
                // A watch begun on a look made for another reader is
                // owed one of its own, since the store may have moved.
                Ok(Some(wait)) if begun => {
                    tokio::time::sleep(wait).await;
                    self.asked.notify_one();
                }
                Ok(_) => {}
                Err(error) => said!(
                    "mycelium: a look at the store of hyphae stopped, so its index stands: {error}"
                ),
            }
        }
    }
}

impl Kept {
    fn looking(&self) -> MutexGuard<'_, Looking> {
        self.looking.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn held(&self) -> MutexGuard<'_, BTreeMap<String, daemon::Record>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn left_out(&self) -> MutexGuard<'_, BTreeSet<String>> {
        self.left_out.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins a look at `store` for a reader that asked at `asked`, on
    /// a thread of its own.
    ///
    /// # Errors
    ///
    /// When the machine has no thread to give, so no look began and
    /// all that is kept stands as it was.
    fn begin(
        self: &Arc<Self>,
        looking: &mut Looking,
        store: PathBuf,
        asked: Instant,
    ) -> io::Result<()> {
        let kept = Arc::clone(self);
        std::thread::Builder::new()
            .name("hyphae-look".to_owned())
            .spawn(move || kept.look(&store, asked))?;
        looking.under_way = Some(Instant::now());
        looking.waited = true;
        Ok(())
    }

    /// Says, once while it stays so, that no look could begin for
    /// `error`, so the index reads as a store that can't be read. The
    /// next ask tries again.
    fn unbegun(&self, mut looking: MutexGuard<'_, Looking>, error: &io::Error) {
        self.read.store(Reading::Cant as u8, Ordering::Relaxed);
        let line = format!(
            "mycelium: a look at the store of hyphae couldn't begin, so its index stands as it \
             was: {error}"
        );
        let said = looking.said.replace(line.clone());
        drop(looking);
        if said.as_ref() != Some(&line) {
            said!("{line}");
        }
    }

    /// Looks at `store` for a reader that asked at `asked` and holds
    /// what it finds, telling the kind's watchers where that changed,
    /// then wakes whoever waits on it. It reads the store's folders
    /// and the READMEs that changed, so it runs on a thread of its
    /// own.
    fn look(&self, store: &Path, asked: Instant) {
        let began = Instant::now();
        // What was read of each README goes with the look, which
        // hands it back as it ends, and is taken here, not as the
        // look is begun, so one that never begins loses none of it.
        let mut read = std::mem::take(&mut self.looking().read);
        // A look that stops is one that couldn't read the store, so
        // the next is made and nobody waits on this one for good.
        let walked = || self.walk.index(store, &mut read, &self.most);
        let found = catch_unwind(AssertUnwindSafe(walked))
            .unwrap_or_else(|_| Err(io::Error::other("the look stopped")));
        let mut looking = self.looking();
        looking.read = read;
        // A look takes as long as its store does, and the next is owed
        // a second after it ended, not after it was asked for.
        looking.at = Some(asked + began.elapsed());
        looking.under_way = None;
        looking.ended += 1;
        looking.slow &= began.elapsed() > self.patience;
        let stands = stands(&found, &self.most);
        let mut lines: Vec<String> = stands
            .iter()
            .filter(|line| looking.said.as_ref() != Some(*line))
            .cloned()
            .collect();
        looking.said = stands;
        match found {
            Err(_) => self.read.store(Reading::Cant as u8, Ordering::Relaxed),
            Ok(found) => {
                lines.extend(unsaid(&found.quieted));
                let mut held = self.held();
                // Said while what is held is held shut, so a reader
                // told it has read finds what this look found.
                self.read.store(Reading::Read as u8, Ordering::Relaxed);
                *self.left_out() = found.left_out.into_iter().map(|(id, _)| id).collect();
                if *held != found.records {
                    *held = found.records;
                    drop(held);
                    self.told.send_modify(|said| *said += 1);
                }
            }
        }
        // The reader that began the look says what it leaves to say,
        // as it would had it looked itself; one that waits no longer
        // leaves that to the look.
        if std::mem::take(&mut looking.waited) {
            looking.lines.append(&mut lines);
        }
        drop(looking);
        self.ended.notify_all();
        for line in lines {
            said!("{line}");
        }
    }

    /// Waits on the look under way for a reader, no longer than
    /// `patience` from when the look began, then says what is the
    /// reader's to say: what the look left, where this reader `began`
    /// it, or that it is under way still, once while looks stay so
    /// slow.
    fn wait(&self, looking: MutexGuard<'_, Looking>, began: bool) {
        let awaited = looking.ended + 1;
        let left = looking.under_way.map_or(Duration::ZERO, |since| {
            (since + self.patience).saturating_duration_since(Instant::now())
        });
        let (mut looking, _) = self
            .ended
            .wait_timeout_while(looking, left, |looking| looking.ended < awaited)
            .unwrap_or_else(PoisonError::into_inner);
        let lines = if looking.ended >= awaited {
            if began {
                std::mem::take(&mut looking.lines)
            } else {
                Vec::new()
            }
        } else {
            // The look goes on, and says what it finds itself.
            looking.waited &= !began;
            if std::mem::replace(&mut looking.slow, true) {
                Vec::new()
            } else {
                vec![format!(
                    "mycelium: a look at the store of hyphae is still under way after {:?}, so \
                     readers are answered with what the look before it found until it ends",
                    self.patience
                )]
            }
        };
        drop(looking);
        for line in lines {
            said!("{line}");
        }
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Keeps the index of quests true to the store, a look each
    /// [`ROUND`] while anything watches it ([`Hyphae::keep`]), until the
    /// node ends.
    pub(super) async fn index_hyphae(self) {
        Arc::clone(&self.hyphae).keep(ROUND).await;
    }
}

#[cfg(test)]
impl Hyphae {
    /// Nothing looked at yet, the quests of `store` to be read by
    /// looks that `walk` makes in the store's place, so a test holds
    /// a look open, ends it or stops it as it likes; a reader waits
    /// on one no longer than `patience`.
    fn walking(store: PathBuf, patience: Duration, walk: impl Walk + 'static) -> Self {
        Self::walked_by(Some(store), (MOST, patience), Box::new(walk))
    }

    /// This index, an ask past [`ASKING_AT_ONCE`] waiting `wait` for
    /// a turn: short where a test waits a turn out, and long where a
    /// test's ask must be given one however slowly its machine runs.
    pub(super) fn asking_within(mut self, wait: Duration) -> Self {
        self.asking_wait = wait;
        self
    }
}
