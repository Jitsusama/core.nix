//! The arrangements the node keeps: what the person arranged with each
//! author for each repository of a host, across the node's restarts.
//!
//! One arrangement is kept for a person, a host, an author and a
//! repository. One made here takes the place of the one held and is
//! stamped later than it, and an ended one is kept as any other, so it
//! stands where the arrangement it ended stood. One that stands never
//! lapses. At most 1024 are kept, standing and ended together: a new
//! one past that takes the place of the one ended longest ago, and
//! where none is ended it is refused. A node whose file listed more
//! as it started keeps them, and each one made then lets ended ones
//! go until 1024 are kept or none is ended.
//!
//! A start that left entries of the file out, since they read as no
//! arrangement or share another's key, says which in the log
//! ([`started`]), and the first write after it keeps a copy of the
//! file as it stood beside it first, since the write drops them.
//!
//! An arrangement the file can't take is refused and what stood
//! stands, so what the node answers as kept is what its next start
//! reads: an ending held in memory alone would be lost with the node,
//! and the posts it ended would go again.
//!
//! One a link brought is kept only where it takes the place of the
//! one held, so two nodes that tell each other what they hold never
//! tell it twice; and never where it says it was made more than 300
//! seconds past this node's clock, since it would outlast every one
//! made after it on a machine whose clock is right. It is kept with
//! the machine that told it, in the file as in memory, and is handed
//! to no link: a node tells the machines it reaches only what was
//! made at it, an ended one as any ([`Arrangements::telling`]).
//!
//! What root's list declares is kept as made here as the node starts
//! ([`Arrangements::declaring`]), over nothing a press made.
//!
//! The realm's bearing is kept beside them ([`bearing::Kept`]) and
//! told with them, whoever laid it, since the links that tell a
//! machine what was arranged are the ones that tell it the bearing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use serde_json::value::RawValue;
use tokio::sync::watch;

mod declares;
mod started;

use super::super::own_file;
use super::bearing;
use crate::daemon;
use crate::record::arrangement::{Arrangement, Key, State};

/// The kind its records are listed and watched by.
pub const KIND: &str = "arrangement";

/// The fields of an arrangement that change while it is kept: all it
/// says but its person, since its names are kept as last said, and
/// the machine a link brought it from.
pub const LIVE: [&str; 10] = [
    "host",
    "author",
    "repository",
    "paths",
    "mode",
    "state",
    "by",
    "surface",
    "at",
    "from",
];

/// The most arrangements kept, standing and ended together, where the
/// file listed no more as the node started.
pub const MOST: usize = 1024;

/// How far past this node's clock an arrangement a link brought may
/// say it was made: what two machines' clocks may differ by and no
/// more.
pub const AHEAD: SignedDuration = SignedDuration::from_secs(300);

/// Why an arrangement isn't kept, in the words the refusal of one a
/// link brought ends with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unkept {
    /// It says it was made more than [`AHEAD`] past this node's clock.
    Ahead,
    /// As many as the node keeps are kept, the number said, and none
    /// of the others is ended.
    Crowded(usize),
    /// The file can't take it, for the reason said.
    Unwritten(String),
}

impl std::fmt::Display for Unkept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ahead => write!(
                f,
                "it says it was made more than {} seconds past this node's clock; set the \
                 clock of the machine it was made at, or this one's, and it is kept when told \
                 again",
                AHEAD.as_secs()
            ),
            Self::Crowded(most) => write!(
                f,
                "{most} are kept and none of them is ended; end one this node keeps, and it \
                 is kept when told again"
            ),
            Self::Unwritten(why) => f.write_str(why),
        }
    }
}

/// What is handed every arrangement made here that the node keeps,
/// as a file lays each out, and after them the bearing it keeps.
type Tell = Box<dyn Fn(Arc<Vec<Value>>) + Send + Sync>;

/// How a refusal names the file a node keeps its arrangements in.
const OWN_FILE: &str = "this node's file of arrangements";

/// How the log names what that file holds.
const WORDS: own_file::Words = own_file::Words {
    one: "arrangement",
    ask: "arrangement",
};

/// The arrangements kept, by person, host, author and repository, as
/// they are in their file.
pub struct Arrangements {
    file: PathBuf,
    /// Whether `file` may be written: not where what stood there
    /// couldn't be read or moved aside, so it is left as it is and
    /// every arrangement is refused.
    keeps: bool,
    /// Whether `file` lists an entry this start left out, and no
    /// copy of it has been kept aside since: read and set by what
    /// holds the lock on what is held.
    left: AtomicBool,
    held: Mutex<BTreeMap<Key, Arrangement>>,
    /// Told each time what is kept changes.
    said: watch::Sender<u64>,
    /// What tells the node's links, handed every arrangement made
    /// here that is kept each time those change: none where the node
    /// keeps no link.
    tell: Option<Tell>,
    /// The realm's bearing, kept in a file of its own beside this
    /// one's. Locked only by what holds no lock on `held`, or after
    /// it.
    bearing: bearing::Kept,
}

impl Arrangements {
    /// What `realm`'s own file beside `file` says was arranged, as
    /// [`Arrangements::at`] reads it: one realm's node never reads
    /// another's.
    pub fn beside(file: &Path, realm: &str) -> Self {
        Self {
            bearing: bearing::Kept::beside(file, realm),
            ..Self::at(file.with_file_name(format!("arrangements-{realm}.json")))
        }
    }

    /// What `file` says was arranged, nothing where it doesn't exist
    /// yet. One that is no list is moved aside first; one that can't be
    /// opened, or moved aside, is left where it is and never written,
    /// and every arrangement is then refused. An entry that reads as no
    /// arrangement is left out by itself, the log saying how many were.
    /// No bearing is kept beside a file named whole
    /// ([`bearing::Kept::nowhere`]).
    pub fn at(file: PathBuf) -> Self {
        let (said, keeps) = own_file::read::<Box<RawValue>>(&file, &WORDS);
        let (held, left) = started::read(&file, &said);
        Self {
            file,
            keeps,
            left: AtomicBool::new(left),
            held: Mutex::new(held),
            said: watch::Sender::new(0),
            tell: None,
            bearing: bearing::Kept::nowhere(),
        }
    }

    /// The realm's bearing as this node keeps it.
    pub fn bearing(&self) -> &bearing::Kept {
        &self.bearing
    }

    /// Hands what tells the node's links what they tell again, once
    /// the bearing kept is another: under the lock on what is held,
    /// so the latest handed is the latest kept.
    pub fn bearing_moved(&self) {
        let held = self.lock();
        if let Some(tell) = &self.tell {
            tell(self.handed(&held));
        }
    }

    /// What the node's links tell the machines they reach: each
    /// arrangement of `held` made at this node, ended ones among them,
    /// as the file lays one out, in the order of its key, and after
    /// them the bearing kept, whoever laid it.
    fn handed(&self, held: &BTreeMap<Key, Arrangement>) -> Arc<Vec<Value>> {
        let made = here(held).filter_map(|one| serde_json::to_value(one).ok());
        Arc::new(made.chain(self.bearing.told()).collect())
    }

    /// These arrangements with `tell` handed every one made here that
    /// is kept, ended ones among them, and the bearing kept, at once
    /// and again each time those change, in the order kept: how the
    /// node's links learn
    /// what to tell the machines they reach. One a link brought is
    /// handed to nobody, and keeping one hands on nothing unless it
    /// takes the place of one made here.
    #[must_use]
    pub fn telling(mut self, tell: impl Fn(Arc<Vec<Value>>) + Send + Sync + 'static) -> Self {
        tell(self.handed(&self.lock()));
        self.tell = Some(Box::new(tell));
        self
    }

    /// A watch told each time an arrangement is kept or one goes.
    pub fn told(&self) -> watch::Receiver<u64> {
        self.said.subscribe()
    }

    /// Keeps `made` as made at this node at `now`, whatever instant it
    /// names, and answers it as kept, written to the file before this
    /// answers. Where the one held by its key says it was made later,
    /// as one written by a clock ahead of this one may, it is stamped
    /// the instant past that one: the person made this one after this
    /// node held that, so theirs is the later wherever both are read.
    ///
    /// Refused, saying why in the words a refusal ends with, where
    /// [`MOST`] are kept, or the more its file listed as it started,
    /// and none of the others is ended, and where the file can't take
    /// it: one that takes the place of one kept is never refused for
    /// the count. What stood then stands, in memory as in
    /// the file, and no watch is told.
    pub fn arranged_here(
        &self,
        mut made: Arrangement,
        now: Timestamp,
    ) -> Result<Arrangement, String> {
        self.writes()?;
        let held = self.lock();
        let past = held
            .get(&made.key())
            .and_then(|held| held.at.checked_add(SignedDuration::from_millis(1)).ok());
        made.at = past.map_or(now, |past| past.max(now));
        made.from = None;
        self.keep(held, made).map_err(|why| match why {
            Unkept::Crowded(most) => format!(
                "{most} are kept and none of them is ended; end one this node keeps, then ask \
                 again"
            ),
            why => why.to_string(),
        })
    }

    /// Takes `one`, which a link brought from the machine `from`, at
    /// `now`, and answers the one then held by its key: `one` where
    /// it takes the place of the one held, written to the file with
    /// `from` before this answers, whatever machine it says itself;
    /// and else the one held, which stays, no watch told.
    ///
    /// Refused, saying why, where it says it was made more than
    /// [`AHEAD`] past `now`, where as many as the node keeps are kept
    /// and none of the others is ended, and where the file can't take
    /// it. What stood then stands, and no watch is told.
    pub fn arranged(
        &self,
        mut one: Arrangement,
        from: &str,
        now: Timestamp,
    ) -> Result<Arrangement, Unkept> {
        if one.at.duration_since(now) > AHEAD {
            return Err(Unkept::Ahead);
        }
        self.writes().map_err(Unkept::Unwritten)?;
        let held = self.lock();
        if let Some(stays) = held.get(&one.key()).filter(|held| !one.replaces(held)) {
            return Ok(stays.clone());
        }
        one.from = Some(from.to_owned());
        self.keep(held, one)
    }

    /// Refuses where the file may not be written.
    fn writes(&self) -> Result<(), String> {
        if self.keeps {
            return Ok(());
        }
        Err(
            "this node couldn't read its file of arrangements when it started and has left \
             it as it is; its log says why, and it keeps an arrangement once the file is \
             put right and it starts again"
                .to_owned(),
        )
    }

    /// Holds `one` in place of the one `held` has by its key, written
    /// to the file first, and tells the watch; and where what was
    /// made here changed by it, hands that to what tells the links.
    fn keep(
        &self,
        mut held: MutexGuard<'_, BTreeMap<Key, Arrangement>>,
        one: Arrangement,
    ) -> Result<Arrangement, Unkept> {
        let key = one.key();
        let mut next = held.clone();
        next.insert(key.clone(), one.clone());
        let most = MOST.max(held.len());
        while next.len() > MOST {
            match ended_longest_ago(&next, &key) {
                Some(ended) => next.remove(&ended),
                None if next.len() > most => return Err(Unkept::Crowded(most)),
                None => break,
            };
        }
        self.copied_first()?;
        let list: Vec<&Arrangement> = next.values().collect();
        if let Err(error) = own_file::written(&self.file, &list, &WORDS) {
            said!(
                "{} can't be written ({error}); an arrangement is refused, and what stood \
                 there stands",
                self.file.display()
            );
            return Err(Unkept::Unwritten(format!(
                "{OWN_FILE} couldn't be written ({error}), so what it held stands; ask again \
                 once it can be"
            )));
        }
        let moved = !here(&held).eq(here(&next));
        *held = next;
        if moved && let Some(tell) = &self.tell {
            // Handed under the lock, as a bidding is: the latest handed is the latest kept.
            tell(self.handed(&held));
        }
        drop(held);
        self.said.send_modify(|said| *said += 1);
        Ok(one)
    }

    /// Keeps a copy of the file as it stands beside it, once, where
    /// this start left entries of it out: the write that follows
    /// drops them. Refuses where the copy can't be made, so what the
    /// file held stands.
    fn copied_first(&self) -> Result<(), Unkept> {
        if !self.left.load(Ordering::Relaxed) {
            return Ok(());
        }
        match own_file::copied_aside(&self.file) {
            Ok(Some(aside)) => said!(
                "{} is kept as {} before it is written: it lists entries this node left \
                 out as it started, and the write drops them",
                self.file.display(),
                aside.display()
            ),
            Ok(None) => {}
            Err(error) => {
                said!(
                    "{} lists entries this node left out as it started and can't be copied \
                     aside before a write drops them ({error}); an arrangement is refused, \
                     and what stood there stands",
                    self.file.display()
                );
                return Err(Unkept::Unwritten(format!(
                    "{OWN_FILE} couldn't be copied aside first ({error}), so what it held \
                     stands; ask again once it can be"
                )));
            }
        }
        self.left.store(false, Ordering::Relaxed);
        Ok(())
    }

    /// Each arrangement kept, ended ones among them, as the daemon
    /// interface holds it, heard when it was made. Its id is its key as
    /// one list's text, which no two share.
    pub fn records(&self) -> BTreeMap<String, daemon::Record> {
        self.lock()
            .iter()
            .filter_map(|((person, host, author, repository), one)| {
                let key = vec![
                    person.as_str(),
                    host.as_str(),
                    author.as_str(),
                    repository.as_str(),
                ];
                let id = Value::from(key).to_string();
                let fields = serde_json::to_value(one).ok()?;
                let heard = one.at.as_millisecond();
                Some((
                    daemon::key(KIND, &id),
                    daemon::Record::from(daemon::record(KIND, &id, heard, fields)),
                ))
            })
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<Key, Arrangement>> {
        // A panic while holding it leaves what was kept as it was before
        // the arrangement that panicked, so carrying on with it is sound.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Each arrangement of `held` made at this node, in the order of its
/// key: none a link brought.
fn here(held: &BTreeMap<Key, Arrangement>) -> impl Iterator<Item = &Arrangement> {
    held.values().filter(|one| one.from.is_none())
}

/// The key of the arrangement in `kept` that ended longest ago, the
/// one by `new` apart: the one just made never gives up its own place.
fn ended_longest_ago(kept: &BTreeMap<Key, Arrangement>, new: &Key) -> Option<Key> {
    kept.iter()
        .filter(|(key, one)| *key != new && one.state == State::Ended)
        .min_by_key(|(_, one)| one.at)
        .map(|(key, _)| key.clone())
}

#[cfg(test)]
mod tests;
