//! The biddings the node keeps: what the person bid of a post in their
//! name on each change, across the node's restarts.
//!
//! One bidding stands for a change and a person. One bid here takes
//! the place of the one held and is stamped later than it, and a
//! decline is kept as any other, so it stands where the bidding it
//! took back stood. Each stands 30 days from when it was bid, and at
//! most 4096 stand, the one bid longest ago going first: a bidding
//! gone is a review held for the person, never one posted.
//!
//! A bid the file can't take is refused and what stood stands, so what
//! the node answers as kept is what its next start reads: a decline
//! held in memory alone would be lost with the node, and the post it
//! took back would stand again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use tokio::sync::watch;

use super::super::own_file;
use crate::daemon;
use crate::record::bidding::Bidding;

/// The kind its records are listed and watched by.
pub const KIND: &str = "bidding";

/// How long a bidding stands from when it was bid.
pub const STANDS: SignedDuration = SignedDuration::from_hours(30 * 24);

/// The most biddings kept. Past it the one bid longest ago goes.
pub const MOST: usize = 4096;

/// How a refusal names the file a node keeps its biddings in.
const OWN_FILE: &str = "this node's file of biddings";

/// How the log names what that file holds.
const WORDS: own_file::Words = own_file::Words {
    one: "bidding",
    ask: "bid",
};

/// The change and the person a bidding is kept by.
type Key = (String, String);

/// The biddings standing, by change and person, as kept in their file.
pub struct Biddings {
    file: PathBuf,
    /// Whether `file` may be written: not where what stood there
    /// couldn't be read or moved aside, so it is left as it is and
    /// every bid is refused.
    keeps: bool,
    held: Mutex<BTreeMap<Key, Bidding>>,
    /// Told each time what stands changes.
    said: watch::Sender<u64>,
}

impl Biddings {
    /// What `realm`'s own file beside `file` says was bid, as
    /// [`Biddings::at`] reads it: one realm's node never reads another's.
    pub fn beside(file: &Path, realm: &str) -> Self {
        Self::at(file.with_file_name(format!("biddings-{realm}.json")))
    }

    /// What `file` says was bid, nothing where it doesn't exist yet. One
    /// that is no list is moved aside first, so what it held can still
    /// be seen once it is written anew; one that can't be opened, or
    /// moved aside, is left where it is and never written, and every
    /// bid is then refused. An entry that reads as no bidding is left
    /// out by itself, the log saying how many were.
    pub fn at(file: PathBuf) -> Self {
        let (said, keeps) = own_file::read(&file, &WORDS);
        let held = read(&file, said);
        Self {
            file,
            keeps,
            held: Mutex::new(held),
            said: watch::Sender::new(0),
        }
    }

    /// A watch told each time a bidding is kept or one goes.
    pub fn told(&self) -> watch::Receiver<u64> {
        self.said.subscribe()
    }

    /// Keeps `bid` as bid at this node at `now`, whatever instant it
    /// names, and answers it as kept, written to the file before this
    /// answers. Where the one held for its change says it was bid
    /// later, as one written by a clock ahead of this one may, it is
    /// stamped the instant past that one: the person bid here after
    /// this node held it, so theirs is the later wherever both are
    /// read.
    ///
    /// Refused, saying why in the words a refusal ends with, where
    /// [`MOST`] stand, each bid later, and where the file can't take
    /// it. What stood then stands, in memory as in the file, and no
    /// watch is told.
    pub fn bid_here(&self, mut bid: Bidding, now: Timestamp) -> Result<Bidding, String> {
        if !self.keeps {
            return Err(
                "this node couldn't read its file of biddings when it started and has left it \
                 as it is; its log says why, and it keeps a bid once the file is put right and \
                 it starts again"
                    .to_owned(),
            );
        }
        let key = (bid.change.clone(), bid.person.clone());
        let mut held = self.lock();
        let past = held
            .get(&key)
            .and_then(|held| held.at.checked_add(SignedDuration::from_millis(1)).ok());
        bid.at = past.map_or(now, |past| past.max(now));
        let mut next = held.clone();
        next.insert(key.clone(), bid.clone());
        bound(&mut next, now);
        if !next.contains_key(&key) {
            return Err(format!("{MOST} stand, each bid later than this one"));
        }
        let list: Vec<&Bidding> = next.values().collect();
        if let Err(error) = own_file::written(&self.file, &list, &WORDS) {
            said!(
                "{} can't be written ({error}); a bid is refused, and what stood there stands",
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
        Ok(bid)
    }

    /// Each bidding standing at `now` as the daemon interface holds it,
    /// heard when it was bid. Its id is its change and its person as one
    /// list's text, which no two share.
    pub fn records(&self, now: Timestamp) -> BTreeMap<String, daemon::Record> {
        self.lock()
            .values()
            .filter(|bid| stands(bid, now))
            .filter_map(|bid| {
                let id = Value::from(vec![bid.change.as_str(), bid.person.as_str()]).to_string();
                let fields = serde_json::to_value(bid).ok()?;
                let heard = bid.at.as_millisecond();
                Some((
                    daemon::key(KIND, &id),
                    daemon::Record::from(daemon::record(KIND, &id, heard, fields)),
                ))
            })
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<Key, Bidding>> {
        // A panic while holding it leaves what stood as it was before
        // the bidding that panicked, so carrying on with it is sound.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether `bid` stands at `now`: bid less than [`STANDS`] before.
fn stands(bid: &Bidding, now: Timestamp) -> bool {
    now.duration_since(bid.at) < STANDS
}

/// Holds `held` to its bounds at `now`: none that lapsed, and no more
/// than [`MOST`], the one bid longest ago going first.
fn bound(held: &mut BTreeMap<Key, Bidding>, now: Timestamp) {
    held.retain(|_, bid| stands(bid, now));
    while held.len() > MOST {
        let oldest = held
            .iter()
            .min_by_key(|(_, bid)| bid.at)
            .map(|(key, _)| key.clone());
        let Some(oldest) = oldest else { return };
        held.remove(&oldest);
    }
}

/// What `said`, the entries `file` lists, say was bid.
fn read(file: &Path, said: Vec<Value>) -> BTreeMap<Key, Bidding> {
    let entries = said.len();
    let mut held = BTreeMap::new();
    for bid in said
        .into_iter()
        .filter_map(|one| serde_json::from_value::<Bidding>(one).ok())
    {
        let key = (bid.change.clone(), bid.person.clone());
        if held.get(&key).is_none_or(|held| bid.replaces(held)) {
            held.insert(key, bid);
        }
    }
    if held.len() < entries {
        said!(
            "{} holds {} entries that read as no bidding of a change and a person of their \
             own; each is left out, and the review it was for is held for the person",
            file.display(),
            entries - held.len()
        );
    }
    held
}

/// Why a bidding a link brought isn't kept. A stand-in: its cases
/// come first, and what each says with the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unkept {
    /// It was bid [`STANDS`] ago or longer.
    Lapsed,
    /// It says it was bid too far past this node's clock.
    Ahead,
    /// [`MOST`] stand, each bid later than it.
    Crowded,
    /// The file can't take it, for the reason said.
    Unwritten(String),
}

impl std::fmt::Display for Unkept {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("what each says, laid with the code")
    }
}

impl Biddings {
    /// Keeps a bidding a link brought. A stand-in: its cases come first.
    pub fn bid(&self, _bid: Bidding, _now: Timestamp) -> Result<Bidding, Unkept> {
        todo!("kept where it was bid later than the one held")
    }
}

#[cfg(test)]
mod tests;
