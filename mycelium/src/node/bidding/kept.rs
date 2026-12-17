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
//! One a link brought is kept only where it was bid later than the one
//! held, so two nodes that tell each other what they hold never tell
//! it twice; and never where it says it was bid more than 300 seconds
//! past this node's clock, since it would outlast every bid made after
//! it on a machine whose clock is right.
//!
//! One a link brought is kept with the machine that told it, in the
//! file as in memory, and is handed to no link: a node tells the
//! machines it reaches only what was bid at it. So no machine's word
//! is passed on as another's, and nothing a link brings wakes a link.
//!
//! A bid the file can't take is refused and what stood stands, so what
//! the node answers as kept is what its next start reads: a decline
//! held in memory alone would be lost with the node, and the post it
//! took back would stand again.
//!
//! Each time what was bid here changes, every bidding bid here that
//! stands is handed to what tells the node's links
//! ([`Biddings::telling`]), for each to tell the machine at its other
//! end.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use jiff::{SignedDuration, Timestamp};
use serde::Serialize;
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

/// How far past this node's clock a bidding a link brought may say it
/// was bid: what two machines' clocks may differ by and no more.
pub const AHEAD: SignedDuration = SignedDuration::from_secs(300);

/// Why a bidding a link brought isn't kept, in the words its refusal
/// ends with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unkept {
    /// It was bid [`STANDS`] ago or longer, so it is none by now.
    Lapsed,
    /// It says it was bid more than [`AHEAD`] past this node's clock.
    Ahead,
    /// [`MOST`] stand, each bid later than it.
    Crowded,
    /// The file can't take it, for the reason said.
    Unwritten(String),
}

impl std::fmt::Display for Unkept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Lapsed => write!(f, "it was bid 30 days ago or longer, so it is none by now"),
            Self::Ahead => write!(
                f,
                "it says it was bid more than {} seconds past this node's clock; set the clock \
                 of the machine it was bid at, or this one's, and it is kept when told again",
                AHEAD.as_secs()
            ),
            Self::Crowded => write!(f, "{MOST} stand, each bid later than this one"),
            Self::Unwritten(why) => f.write_str(why),
        }
    }
}

/// How a refusal names the file a node keeps its biddings in.
const OWN_FILE: &str = "this node's file of biddings";

/// How the log names what that file holds.
const WORDS: own_file::Words = own_file::Words {
    one: "bidding",
    ask: "bid",
};

/// The change and the person a bidding is kept by.
type Key = (String, String);

/// A bidding as it is kept: with the machine whose link brought it,
/// none where it was bid at this node.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Kept {
    bid: Bidding,
    from: Option<String>,
}

/// A kept bidding as the file lays it out: a bidding's own fields,
/// and `from` only where a link brought it.
#[derive(Serialize)]
struct Laid<'a> {
    #[serde(flatten)]
    bid: &'a Bidding,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<&'a str>,
}

/// What is handed every bidding bid here that stands, as a file lays
/// each out.
type Tell = Box<dyn Fn(Arc<Vec<Value>>) + Send + Sync>;

/// The biddings standing, by change and person, as kept in their file.
pub struct Biddings {
    file: PathBuf,
    /// Whether `file` may be written: not where what stood there
    /// couldn't be read or moved aside, so it is left as it is and
    /// every bid is refused.
    keeps: bool,
    held: Mutex<BTreeMap<Key, Kept>>,
    /// Told each time what stands changes.
    said: watch::Sender<u64>,
    /// What tells the node's links, handed every bidding bid here
    /// that stands each time those change: none where the node keeps
    /// no link.
    tell: Option<Tell>,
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
    /// out by itself, the log saying how many were; one with no `from`
    /// was bid here.
    pub fn at(file: PathBuf) -> Self {
        let (said, keeps) = own_file::read(&file, &WORDS);
        let held = read(&file, said);
        Self {
            file,
            keeps,
            held: Mutex::new(held),
            said: watch::Sender::new(0),
            tell: None,
        }
    }

    /// These biddings with `tell` handed every one bid here that
    /// stands, at once as of `now` and again each time those change,
    /// in the order kept: how the node's links learn what to tell the
    /// machines they reach. One a link brought is handed to nobody,
    /// and keeping one hands on nothing unless it takes the place of
    /// one bid here. One that lapses is handed to nobody, and is left
    /// out of what is handed next.
    #[must_use]
    pub fn telling(
        mut self,
        now: Timestamp,
        tell: impl Fn(Arc<Vec<Value>>) + Send + Sync + 'static,
    ) -> Self {
        tell(standing(&self.lock(), now));
        self.tell = Some(Box::new(tell));
        self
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
        self.writes()?;
        let key = (bid.change.clone(), bid.person.clone());
        let held = self.lock();
        let past = held
            .get(&key)
            .and_then(|held| held.bid.at.checked_add(SignedDuration::from_millis(1)).ok());
        bid.at = past.map_or(now, |past| past.max(now));
        let kept = self.keep(held, Kept { bid, from: None }, now);
        kept.map_err(|why| why.to_string())
    }

    /// Takes `bid`, which a link brought from the machine `from`, at
    /// `now`, and answers the one then held for its change and person:
    /// `bid` where it was bid later than the one held, written to the
    /// file with `from` before this answers, and else the one held,
    /// which stays, no watch told.
    ///
    /// Refused, saying why, where it lapsed, where it says it was bid
    /// more than [`AHEAD`] past `now`, where [`MOST`] stand, each bid
    /// later, and where the file can't take it. What stood then
    /// stands, and no watch is told.
    pub fn bid(&self, bid: Bidding, from: &str, now: Timestamp) -> Result<Bidding, Unkept> {
        if !stands(&bid, now) {
            return Err(Unkept::Lapsed);
        }
        if bid.at.duration_since(now) > AHEAD {
            return Err(Unkept::Ahead);
        }
        self.writes().map_err(Unkept::Unwritten)?;
        let held = self.lock();
        let later = held.get(&(bid.change.clone(), bid.person.clone()));
        if let Some(later) = later.filter(|held| !bid.replaces(&held.bid)) {
            return Ok(later.bid.clone());
        }
        let from = Some(from.to_owned());
        self.keep(held, Kept { bid, from }, now)
    }

    /// Refuses where the file may not be written.
    fn writes(&self) -> Result<(), String> {
        if self.keeps {
            return Ok(());
        }
        Err(
            "this node couldn't read its file of biddings when it started and has left it as \
             it is; its log says why, and it keeps a bid once the file is put right and it \
             starts again"
                .to_owned(),
        )
    }

    /// Holds `bid` in place of the one `held` has for its change and
    /// person, written to the file first, and tells the watch.
    fn keep(
        &self,
        mut held: MutexGuard<'_, BTreeMap<Key, Kept>>,
        kept: Kept,
        now: Timestamp,
    ) -> Result<Bidding, Unkept> {
        let key = (kept.bid.change.clone(), kept.bid.person.clone());
        let mut next = held.clone();
        next.insert(key.clone(), kept.clone());
        bound(&mut next, now);
        if !next.contains_key(&key) {
            return Err(Unkept::Crowded);
        }
        let list: Vec<Laid<'_>> = next.values().map(Kept::laid).collect();
        let list: Vec<&Laid<'_>> = list.iter().collect();
        if let Err(error) = own_file::written(&self.file, &list, &WORDS) {
            said!(
                "{} can't be written ({error}); a bid is refused, and what stood there stands",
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
            // Handed before the next is kept, so the latest handed is
            // the latest kept.
            tell(standing(&held, now));
        }
        drop(held);
        self.said.send_modify(|said| *said += 1);
        Ok(kept.bid)
    }

    /// Each bidding standing at `now` as the daemon interface holds it,
    /// heard when it was bid and laid out as the file lays it. Its id is
    /// its change and its person as one list's text, which no two share.
    pub fn records(&self, now: Timestamp) -> BTreeMap<String, daemon::Record> {
        self.lock()
            .values()
            .filter(|kept| stands(&kept.bid, now))
            .filter_map(|kept| {
                let bid = &kept.bid;
                let id = Value::from(vec![bid.change.as_str(), bid.person.as_str()]).to_string();
                let fields = serde_json::to_value(kept.laid()).ok()?;
                let heard = bid.at.as_millisecond();
                Some((
                    daemon::key(KIND, &id),
                    daemon::Record::from(daemon::record(KIND, &id, heard, fields)),
                ))
            })
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<Key, Kept>> {
        // A panic while holding it leaves what stood as it was before
        // the bidding that panicked, so carrying on with it is sound.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Kept {
    /// This bidding as the file lays it out.
    fn laid(&self) -> Laid<'_> {
        Laid {
            bid: &self.bid,
            from: self.from.as_deref(),
        }
    }

    /// What `one`, an entry of the file, says was kept: none where it
    /// reads as no bidding, or says a `from` that is no text.
    fn of(mut one: Value) -> Option<Self> {
        let from = match one.as_object_mut()?.remove("from") {
            None => None,
            Some(Value::String(from)) => Some(from),
            Some(_) => return None,
        };
        let bid = serde_json::from_value(one).ok()?;
        Some(Self { bid, from })
    }
}

/// Each bidding of `held` bid at this node, in the order of its change
/// and person: none a link brought.
fn here(held: &BTreeMap<Key, Kept>) -> impl Iterator<Item = &Bidding> {
    let here = held.values().filter(|kept| kept.from.is_none());
    here.map(|kept| &kept.bid)
}

/// Each bidding of `held` bid at this node that stands at `now`, as
/// the file lays one out, in the order of its change and person.
fn standing(held: &BTreeMap<Key, Kept>, now: Timestamp) -> Arc<Vec<Value>> {
    let standing = here(held).filter(|bid| stands(bid, now));
    Arc::new(
        standing
            .filter_map(|bid| serde_json::to_value(bid).ok())
            .collect(),
    )
}

/// Whether `bid` stands at `now`: bid less than [`STANDS`] before.
fn stands(bid: &Bidding, now: Timestamp) -> bool {
    now.duration_since(bid.at) < STANDS
}

/// Holds `held` to its bounds at `now`: none that lapsed, and no more
/// than [`MOST`], the one bid longest ago going first.
fn bound(held: &mut BTreeMap<Key, Kept>, now: Timestamp) {
    held.retain(|_, kept| stands(&kept.bid, now));
    while held.len() > MOST {
        let oldest = held
            .iter()
            .min_by_key(|(_, kept)| kept.bid.at)
            .map(|(key, _)| key.clone());
        let Some(oldest) = oldest else { return };
        held.remove(&oldest);
    }
}

/// What `said`, the entries `file` lists, say was bid. Of two by one
/// change and person the one bid later stands, and the other, which
/// read, isn't counted with those that didn't.
fn read(file: &Path, said: Vec<Value>) -> BTreeMap<Key, Kept> {
    let mut unread = 0_usize;
    let mut held: BTreeMap<Key, Kept> = BTreeMap::new();
    for one in said {
        let Some(kept) = Kept::of(one) else {
            unread += 1;
            continue;
        };
        let key = (kept.bid.change.clone(), kept.bid.person.clone());
        if held
            .get(&key)
            .is_none_or(|held| kept.bid.replaces(&held.bid))
        {
            held.insert(key, kept);
        }
    }
    if unread > 0 {
        said!(
            "{} holds {unread} entries that read as no bidding of a change and a person of \
             their own; each is left out, and the review it was for is held for the person",
            file.display()
        );
    }
    held
}

#[cfg(test)]
mod tests;
