//! The arrangements the node keeps: what the person arranged with each
//! author for each repository of a host, across the node's restarts.
//!
//! One arrangement is kept for a person, a host, an author and a
//! repository. One made here takes the place of the one held and is
//! stamped later than it, and an ended one is kept as any other, so it
//! stands where the arrangement it ended stood. One that stands never
//! lapses. At most 1024 are kept, standing and ended together, or the
//! more its file listed as the node started: a new one past that takes
//! the place of the one ended longest ago, and where none is ended it
//! is refused.
//!
//! An arrangement the file can't take is refused and what stood
//! stands, so what the node answers as kept is what its next start
//! reads: an ending held in memory alone would be lost with the node,
//! and the posts it ended would go again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use serde_json::value::RawValue;
use tokio::sync::watch;

use super::super::own_file;
use crate::daemon;
use crate::record::arrangement::{Arrangement, Key, State};

/// The kind its records are listed and watched by.
pub const KIND: &str = "arrangement";

/// The fields of an arrangement that change while it is kept: all it
/// says but its person, since its names are kept as last said.
pub const LIVE: [&str; 9] = [
    "host",
    "author",
    "repository",
    "paths",
    "mode",
    "state",
    "by",
    "surface",
    "at",
];

/// The most arrangements kept, standing and ended together, where the
/// file listed no more as the node started.
pub const MOST: usize = 1024;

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
    held: Mutex<BTreeMap<Key, Arrangement>>,
    /// Told each time what is kept changes.
    said: watch::Sender<u64>,
}

/// Why an arrangement a link brought isn't kept. A stand-in until
/// the change that follows says each in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unkept {
    /// It says it was made too far past this node's clock.
    Ahead,
    /// As many as the node keeps are kept, and none is ended.
    Crowded(usize),
    /// The file can't take it, for the reason said.
    Unwritten(String),
}

impl std::fmt::Display for Unkept {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("the change that follows says why one a link brought isn't kept")
    }
}

impl Arrangements {
    /// A stand-in until the change that follows hands `tell` what
    /// was made here.
    #[must_use]
    pub fn telling(self, _tell: impl Fn(Arc<Vec<Value>>) + Send + Sync + 'static) -> Self {
        todo!("the change that follows hands a node's links what was made at it")
    }

    /// A stand-in until the change that follows keeps one a link
    /// brought.
    pub fn arranged(
        &self,
        _one: Arrangement,
        _from: &str,
        _now: Timestamp,
    ) -> Result<Arrangement, Unkept> {
        todo!("the change that follows keeps an arrangement a link brought")
    }

    /// What `realm`'s own file beside `file` says was arranged, as
    /// [`Arrangements::at`] reads it: one realm's node never reads
    /// another's.
    pub fn beside(file: &Path, realm: &str) -> Self {
        Self::at(file.with_file_name(format!("arrangements-{realm}.json")))
    }

    /// What `file` says was arranged, nothing where it doesn't exist
    /// yet. One that is no list is moved aside first; one that can't be
    /// opened, or moved aside, is left where it is and never written,
    /// and every arrangement is then refused. An entry that reads as no
    /// arrangement is left out by itself, the log saying how many were.
    pub fn at(file: PathBuf) -> Self {
        let (said, keeps) = own_file::read::<Box<RawValue>>(&file, &WORDS);
        let held = read(&file, &said);
        Self {
            file,
            keeps,
            held: Mutex::new(held),
            said: watch::Sender::new(0),
        }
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
        if !self.keeps {
            return Err(
                "this node couldn't read its file of arrangements when it started and has left \
                 it as it is; its log says why, and it keeps an arrangement once the file is \
                 put right and it starts again"
                    .to_owned(),
            );
        }
        let key = made.key();
        let mut held = self.lock();
        let past = held
            .get(&key)
            .and_then(|held| held.at.checked_add(SignedDuration::from_millis(1)).ok());
        made.at = past.map_or(now, |past| past.max(now));
        let mut next = held.clone();
        next.insert(key.clone(), made.clone());
        let most = MOST.max(held.len());
        while next.len() > most {
            let Some(ended) = ended_longest_ago(&next, &key) else {
                return Err(format!(
                    "{most} are kept and none of them is ended; end one this node keeps, then \
                     ask again"
                ));
            };
            next.remove(&ended);
        }
        let list: Vec<&Arrangement> = next.values().collect();
        if let Err(error) = own_file::written(&self.file, &list, &WORDS) {
            said!(
                "{} can't be written ({error}); an arrangement is refused, and what stood \
                 there stands",
                self.file.display()
            );
            return Err(format!(
                "{OWN_FILE} couldn't be written ({error}), so what it held stands; ask again \
                 once it can be"
            ));
        }
        *held = next;
        drop(held);
        self.said.send_modify(|said| *said += 1);
        Ok(made)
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

/// The key of the arrangement in `kept` that ended longest ago, the
/// one by `new` apart: the one just made never gives up its own place.
fn ended_longest_ago(kept: &BTreeMap<Key, Arrangement>, new: &Key) -> Option<Key> {
    kept.iter()
        .filter(|(key, one)| *key != new && one.state == State::Ended)
        .min_by_key(|(_, one)| one.at)
        .map(|(key, _)| key.clone())
}

/// What `said`, the entries `file` lists, say was arranged. Each is
/// read from its own text, so one that says a field twice is none, as
/// the type reads any. Of two by one key the one that replaces the
/// other stands, and the other, which read, isn't counted with those
/// that didn't.
fn read(file: &Path, said: &[Box<RawValue>]) -> BTreeMap<Key, Arrangement> {
    let mut held = BTreeMap::new();
    let mut unread = 0_usize;
    for entry in said {
        let Ok(one) = serde_json::from_str::<Arrangement>(entry.get()) else {
            unread += 1;
            continue;
        };
        let key = one.key();
        if held.get(&key).is_none_or(|held| one.replaces(held)) {
            held.insert(key, one);
        }
    }
    if unread > 0 {
        said!(
            "{} holds {unread} entries that read as no arrangement with an author for a \
             repository of their own; each is left out, and it covers nothing",
            file.display()
        );
    }
    held
}

#[cfg(test)]
mod tests;
