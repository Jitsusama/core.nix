//! What a link sends, counted by the kind of frame: how many of each and
//! how many bytes their lines took. A realm's links once ran a third of a
//! home uplink, and nothing said which frames it went on, so each end
//! counts every line it writes, keeps the count in its store each minute
//! and as it ends, and `mycelium health` says it for each link up and
//! summed over them.
//!
//! The kind alone left two things unsaid. A machine that sits between
//! others sends on what they wrote, so a measured hour read 264 MB of
//! shares from one machine and didn't say how much of it that machine
//! had written; and nothing said which quest's files they were. So each
//! end also counts, of what it wrote, what it only passed on, and what
//! it shared by the quest each line names, with what of each quest's
//! was passed on.
//!
//! What is told as passed on is the least that was. A file counts as
//! this machine's own once its version holds a change of this
//! machine's, and a version keeps that change whoever writes the file
//! after. A machine puts one in the version of every file it takes
//! from a worker, so no other machine takes a worker's word for what
//! it changed, and enters under its own name what a worker leaves it
//! for a gate. So what a worker sent home, and every later writing of
//! those files by any machine, goes on as this machine's own, over
//! each link it goes on and each time it does. Nothing a link sends
//! says otherwise. On a machine between workers, then, it is the
//! quests that tell whose files crossed, and what was passed on tells
//! only of files no worker sent and this machine never changed.
//!
//! Nor did that say what a machine linked with two workers sends one
//! for the other, which a link between the two would take off it. So
//! a link to a worker also counts what it sends that another worker
//! wrote: a session living on one and what moves of it, a message
//! said on one, and a file whose version holds a change of one.
//!
//! That figure is a rough one, and errs both ways. Sessions and
//! messages are counted as the records say they went. A file counts
//! whoever wrote it last, so one a worker changed once counts each
//! time it goes to another worker, this machine's own rewrites of it
//! too; and one a worker left for a gate, entered under this
//! machine's name, never counts. And which machines are workers is
//! what this node has heard since it started, kept in memory alone:
//! what goes to one worker before another has linked, as after every
//! restart, isn't counted, and a worker let go stays one until the
//! node next starts. So two figures compare only within one run of
//! the node. Whose a session, a message or a file's change is, is
//! as its record says it: a machine that names another in one is
//! believed. Machines made for the person link as peers, so
//! nothing sent one of them for another is counted here at all.
//!
//! What a link receives is counted too, so a machine can say what
//! came to its node's links as it says what they sent. Each end
//! counts every byte it takes off its link as one number: what a
//! line said is the far end's to count by kind.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll};

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, ReadBuf};

use crate::link::{Frame, copies, stubs};
use crate::share::exchange::Say;

/// How many quests a tally keeps by name. A link shares hundreds, and
/// its tally is written each minute, so only those most was shared of
/// are named.
const QUESTS_NAMED: usize = 64;

/// How many frames of one kind went, and the bytes their lines took,
/// each line's newline counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// How many frames.
    pub frames: u64,
    /// How many bytes.
    pub bytes: u64,
}

impl Count {
    /// This count with `other` added.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self {
            frames: self.frames.saturating_add(other.frames),
            bytes: self.bytes.saturating_add(other.bytes),
        }
    }

    /// One line of `bytes`.
    fn line(bytes: usize) -> Self {
        Self {
            frames: 1,
            bytes: u64::try_from(bytes).unwrap_or(u64::MAX),
        }
    }

    /// This count with `other` taken off, never below nothing.
    const fn less(self, other: Self) -> Self {
        Self {
            frames: self.frames.saturating_sub(other.frames),
            bytes: self.bytes.saturating_sub(other.bytes),
        }
    }

    /// Whether nothing was counted.
    const fn is_none(&self) -> bool {
        self.frames == 0 && self.bytes == 0
    }
}

/// What was shared of one quest, and how much of that was only passed
/// on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shared {
    /// Every share's line that named the quest.
    #[serde(flatten)]
    pub all: Count,
    /// Those of them this machine only passed on: left out where none
    /// was.
    #[serde(default, skip_serializing_if = "Count::is_none")]
    pub passed: Count,
}

impl Shared {
    /// This with `other` added.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self {
            all: self.all.and(other.all),
            passed: self.passed.and(other.passed),
        }
    }
}

/// `counts` with `count` more under `name`.
fn add(counts: &mut BTreeMap<String, Count>, name: &str, count: Count) {
    let counted = counts.entry(name.to_owned()).or_default();
    *counted = counted.and(count);
}

/// Every count of `counts` together.
#[must_use]
pub fn whole(counts: &BTreeMap<String, Count>) -> Count {
    counts
        .values()
        .fold(Count::default(), |all, one| all.and(*one))
}

/// What one link has sent since it began, by the kind of frame.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    /// When the link began, in milliseconds since the epoch.
    pub since: i64,
    /// What went of each kind, by the kind's name as the line says it.
    pub kinds: BTreeMap<String, Count>,
    /// How much of `kinds` this machine only passed on, by kind: what
    /// another machine wrote and this one sent on, at the least, since
    /// a file a worker sent home counts as this machine's own. A tally
    /// kept before this was told apart says none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub passed: BTreeMap<String, Count>,
    /// How much of `kinds` went to a worker and was written on another
    /// worker, by kind: what a link between the two would take off
    /// this machine. Counted apart from `passed`, since a file taken
    /// from a worker is never passed on. Only a link to a worker says
    /// any, and a tally kept before this was counted says none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub between: BTreeMap<String, Count>,
    /// Whether the far end is a worker of this machine's, so `between`
    /// was counted, against the workers this node knew of as each
    /// frame went: none there means none it knew for a worker's went.
    /// A link to a peer leaves it out, as does a tally kept before
    /// this was counted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub worker: bool,
    /// How much of the shares went on each quest, for the
    /// [`QUESTS_NAMED`] most was shared of: every share's line that
    /// names one quest, a file's bytes and what is said of them alike.
    /// A share that names every quest this end shares is counted under
    /// none, so these and `others` fall short of the shares in `kinds`
    /// by those lines.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quests: BTreeMap<String, Shared>,
    /// What went on the quests `quests` doesn't name, all of it.
    #[serde(default, skip_serializing_if = "Count::is_none")]
    pub others: Count,
    /// The bytes this end took off the link since it began, whatever
    /// they said: each line's ending with it, and a line the link's
    /// end cut short as far as it came. Counted as they are read, so
    /// a moment ahead of the frames they say. A tally kept before
    /// this was counted says none, which is no nought.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received: Option<u64>,
}

impl Tally {
    /// Nothing sent yet, by a link that began `since`.
    #[must_use]
    pub const fn since(since: i64) -> Self {
        Self {
            since,
            kinds: BTreeMap::new(),
            passed: BTreeMap::new(),
            between: BTreeMap::new(),
            worker: false,
            quests: BTreeMap::new(),
            others: Count {
                frames: 0,
                bytes: 0,
            },
            received: None,
        }
    }

    /// Counts a line of `bytes` that said a frame of `kind`.
    pub fn count(&mut self, kind: &str, bytes: usize) {
        add(&mut self.kinds, kind, Count::line(bytes));
    }

    /// Adds what `other` counted to this, as health sums a realm's
    /// links: every quest either names keeps its name, since a sum is
    /// read once and never kept. A quest one of them counts among its
    /// `others` stays there, so a sum's figure for a quest is short by
    /// what the links that don't name it shared of it. What a link
    /// received is its own, and a sum says none of it.
    pub fn add(&mut self, other: &Self) {
        for (kind, count) in &other.kinds {
            add(&mut self.kinds, kind, *count);
        }
        for (kind, count) in &other.passed {
            add(&mut self.passed, kind, *count);
        }
        for (kind, count) in &other.between {
            add(&mut self.between, kind, *count);
        }
        self.worker |= other.worker;
        for (quest, shared) in &other.quests {
            let summed = self.quests.entry(quest.clone()).or_default();
            *summed = summed.and(*shared);
        }
        self.others = self.others.and(other.others);
        // A sum says none received: nothing reads one, and a node
        // sums its own links', leaving it out where one counts none.
        self.received = None;
    }

    /// Every kind's count together.
    #[must_use]
    pub fn whole(&self) -> Count {
        whole(&self.kinds)
    }
}

/// A link's way out, and the tally of what was written to it.
pub struct Counted<W> {
    /// Where the lines go.
    pub writing: W,
    /// What has gone.
    pub tally: Tally,
    /// The bytes read of the link this writes to, counted where they
    /// are read ([`Self::hears`]).
    heard: Arc<AtomicU64>,
    /// This machine's name, once the link has said its hello: the name
    /// a file's version counts this machine's changes under.
    here: Option<String>,
    /// The sessions this link last said as living on another machine,
    /// by id.
    relayed: BTreeSet<String>,
    /// The far end, where it is a worker of this machine's: on every
    /// other link nothing goes between workers.
    worker: Option<Worker>,
    /// The sessions this link last said as living on another worker,
    /// by id.
    between: BTreeSet<String>,
    /// What was shared of every quest this link named, of which the
    /// tally names the [`QUESTS_NAMED`] most was shared of. A link
    /// names only the quests its end shares, so this holds as many.
    shared: BTreeMap<String, Shared>,
    /// Which end of a link with the machine that keeps copies this
    /// writes for, where the far end is that machine: it is said no
    /// frame but of the kinds this end says over that link
    /// ([`copies::crosses`]).
    copies: Option<copies::Side>,
}

impl<W> Counted<W> {
    /// `writing`, with nothing written to it yet by a link begun `since`.
    pub fn new(writing: W, since: i64) -> Self {
        Self {
            writing,
            tally: Tally::since(since),
            heard: Arc::default(),
            here: None,
            relayed: BTreeSet::new(),
            worker: None,
            between: BTreeSet::new(),
            shared: BTreeMap::new(),
            copies: None,
        }
    }

    /// `reading`, what the far end sends over the link this writes
    /// to, with every byte taken off it counted for the tally
    /// ([`Self::tallied`]).
    #[must_use]
    pub fn hears(
        &self,
        reading: Box<dyn AsyncRead + Unpin + Send>,
    ) -> Box<dyn AsyncRead + Unpin + Send> {
        Box::new(Heard {
            reading,
            bytes: Arc::clone(&self.heard),
        })
    }

    /// The tally as it stands, with what this end has taken off the
    /// link so far: what a keep of it writes.
    #[must_use]
    pub fn tallied(&self) -> Tally {
        Tally {
            received: Some(self.heard.load(Ordering::Relaxed)),
            ..self.tally.clone()
        }
    }

    /// Tells the writer its far end is the machine that keeps
    /// copies, and which end of that link this is: from here on
    /// every frame this end doesn't say over it is held back
    /// ([`Self::holds_back`]).
    pub const fn reaches_copies(&mut self, side: copies::Side) {
        self.copies = Some(side);
    }

    /// Whether `frame` is held back from the far end, never written
    /// and so never counted: one of a kind that doesn't cross a link
    /// with the machine that keeps copies ([`copies::crosses`]),
    /// where the far end is that machine. Held here, at the one
    /// place a link's frames are written, so nothing that comes to
    /// say a frame need know which machine it says it to.
    #[must_use]
    pub const fn holds_back(&self, frame: &Frame) -> bool {
        match self.copies {
            Some(side) => !copies::crosses(frame, side, copies::Way::Said),
            None => false,
        }
    }

    /// Tells the tally its far end is `machine`, a worker of this
    /// machine's, and what says whether a machine named is one too:
    /// from here on what goes that another worker wrote is counted as
    /// sent between workers.
    pub fn reaches_worker(
        &mut self,
        machine: &str,
        is_worker: impl Fn(&str) -> bool + Send + Sync + 'static,
    ) {
        self.tally.worker = true;
        self.worker = Some(Worker {
            name: machine.to_owned(),
            is_worker: Box::new(is_worker),
        });
    }

    /// Counts the line of `bytes` that said `frame`: by its kind, as
    /// passed on where the frame tells another machine wrote it, and by
    /// its quest where it shares something of one.
    pub fn count(&mut self, frame: &Frame, bytes: usize) {
        let kind = kind(frame);
        let line = Count::line(bytes);
        self.tally.count(kind, bytes);
        let passed = self.passes_on(frame);
        if passed {
            add(&mut self.tally.passed, kind, line);
        }
        if self.goes_between_workers(frame) {
            add(&mut self.tally.between, kind, line);
        }
        if let Frame::Share(say) = frame
            && let Some(quest) = say.quest()
        {
            self.share(quest, line, passed);
        }
    }

    /// Counts `line`, which shared something of `quest`'s and was only
    /// passed on where `passed`, past what [`Self::count`] counts of
    /// it. The tally names the [`QUESTS_NAMED`] quests most was shared
    /// of, however late one grew: a quest it doesn't name takes a name
    /// once more bytes were shared of it than of the least it names,
    /// the first by name of those that tie, which gives its name up.
    /// Either goes with all it was sent, so `others` is always what
    /// went on the quests not named, no more and no less.
    fn share(&mut self, quest: &str, line: Count, passed: bool) {
        let shared = self.shared.entry(quest.to_owned()).or_default();
        shared.all = shared.all.and(line);
        if passed {
            shared.passed = shared.passed.and(line);
        }
        let shared = *shared;
        let named = &mut self.tally.quests;
        if named.len() < QUESTS_NAMED || named.contains_key(quest) {
            named.insert(quest.to_owned(), shared);
            return;
        }
        let least = named
            .iter()
            .min_by_key(|(_, least)| least.all.bytes)
            .map(|(least, count)| (least.clone(), count.all))
            .filter(|(_, least)| least.bytes < shared.all.bytes);
        let Some((least, count)) = least else {
            self.tally.others = self.tally.others.and(line);
            return;
        };
        named.remove(&least);
        named.insert(quest.to_owned(), shared);
        // What the quest was sent before this line leaves the others,
        // and what the one that gave its name up was sent joins them.
        self.tally.others = self.tally.others.less(shared.all.less(line)).and(count);
    }

    /// Whether this machine only passes `frame` on, told from the frame
    /// and what the link said before it:
    ///
    /// - a file's bytes, whole or a piece, whose version holds a change
    ///   and none of this machine's. One this machine changed at all is
    ///   counted as its own, though others changed it too, so what is
    ///   passed on is never said as more than the versions say it was.
    ///   That takes in every file once taken from a worker, whose
    ///   version this machine puts a change of its own in as it takes
    ///   it, however often another machine writes it after;
    /// - a session living on another machine, which a link says as a
    ///   stub, a worker's to a peer and a peer's or another worker's
    ///   to a worker, and what moves of it and its ending, by the id
    ///   the stub went under, until the link says that id as a session
    ///   of this machine's;
    /// - a message said on a worker, which this machine keeps labelled
    ///   `worker`.
    ///
    /// A message written on another machine that is no worker of this
    /// one's says nothing of where it was written, so it counts as this
    /// machine's own. Everything else a link says is its own end's.
    ///
    /// Each is taken at the record's own word, a version's or a
    /// label's, which any machine of the realm can write as it likes:
    /// the split says where bytes went, and proves nothing of who
    /// wrote them.
    fn passes_on(&mut self, frame: &Frame) -> bool {
        match frame {
            Frame::Hello(hello) => {
                self.here = Some(hello.machine.clone());
                false
            }
            Frame::Share(Say::Piece { state, .. } | Say::File { state, .. }) => {
                self.here.as_deref().is_some_and(|here| {
                    !state.version.is_unchanged() && state.version.of(here).is_unchanged()
                })
            }
            Frame::Presence { session, body, .. } => {
                let relayed = body.get(stubs::RELAYED_FROM).is_some();
                if relayed {
                    self.relayed.insert(session.clone());
                } else {
                    self.relayed.remove(session);
                }
                relayed
            }
            Frame::Patch {
                session,
                set,
                unset,
                ..
            } => {
                if set.contains_key(stubs::RELAYED_FROM) {
                    self.relayed.insert(session.clone());
                } else if unset.iter().any(|gone| gone == stubs::RELAYED_FROM) {
                    self.relayed.remove(session);
                }
                self.relayed.contains(session)
            }
            Frame::Ended { session } => self.relayed.remove(session),
            Frame::Message { body, .. } => body.get("worker").is_some(),
            _ => false,
        }
    }

    /// Whether `frame` goes to a worker and was written on another,
    /// told from the frame and what the link said before it, as
    /// [`Self::passes_on`] tells what is passed on:
    ///
    /// - a file's bytes, whole or a piece, whose version holds a change
    ///   of another worker's, whoever changed it since;
    /// - a session living on another worker, by the machine its stub
    ///   names, and what moves of it and its ending, by the id the
    ///   stub went under;
    /// - a message said on another worker, by the name this machine
    ///   keeps it labelled with.
    ///
    /// What a worker is sent of its own, a file it changed or a word
    /// it said, counts as none of these, and a link to a peer counts
    /// nothing.
    ///
    /// Each is taken at the record's own word, as what is passed on
    /// is, and by which machines this node has heard are workers: it
    /// says where bytes went, and proves nothing of who wrote them.
    fn goes_between_workers(&mut self, frame: &Frame) -> bool {
        let Some(far) = &self.worker else {
            return false;
        };
        let lives_on = |machine: Option<&serde_json::Value>| {
            machine
                .and_then(serde_json::Value::as_str)
                .is_some_and(|machine| far.is_another(machine))
        };
        match frame {
            Frame::Share(Say::Piece { state, .. } | Say::File { state, .. }) => state
                .version
                .machines()
                .any(|machine| far.is_another(machine)),
            Frame::Presence { session, body, .. } => {
                let between = lives_on(body.get(stubs::RELAYED_FROM));
                if between {
                    self.between.insert(session.clone());
                } else {
                    self.between.remove(session);
                }
                between
            }
            Frame::Patch {
                session,
                set,
                unset,
                ..
            } => {
                if let Some(machine) = set.get(stubs::RELAYED_FROM) {
                    if lives_on(Some(machine)) {
                        self.between.insert(session.clone());
                    } else {
                        self.between.remove(session);
                    }
                } else if unset.iter().any(|gone| gone == stubs::RELAYED_FROM) {
                    self.between.remove(session);
                }
                self.between.contains(session)
            }
            Frame::Ended { session } => self.between.remove(session),
            Frame::Message { body, .. } => lives_on(body.get("worker")),
            _ => false,
        }
    }
}

/// What a link reads of, counting each byte it gives.
struct Heard {
    /// What the far end sends.
    reading: Box<dyn AsyncRead + Unpin + Send>,
    /// The bytes read of it so far.
    bytes: Arc<AtomicU64>,
}

impl AsyncRead for Heard {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let before = buffer.filled().len();
        let read = Pin::new(&mut self.reading).poll_read(context, buffer);
        // Only a read that came back with bytes counts any: one still
        // waited on or failed brought none, and none is counted twice.
        if let Poll::Ready(Ok(())) = read {
            let came = buffer.filled().len().saturating_sub(before);
            let came = u64::try_from(came).unwrap_or(u64::MAX);
            self.bytes.fetch_add(came, Ordering::Relaxed);
        }
        read
    }
}

/// The worker at a link's far end, and what tells its fellows.
struct Worker {
    /// Its name.
    name: String,
    /// Whether a machine named is a worker of this machine's.
    is_worker: Box<dyn Fn(&str) -> bool + Send + Sync>,
}

impl Worker {
    /// Whether `machine` is a worker other than this one.
    fn is_another(&self, machine: &str) -> bool {
        machine != self.name && (self.is_worker)(machine)
    }
}

/// The name a line says `frame`'s kind by, as the tally counts it. Every
/// kind is named, so one added later is counted under its own name.
#[must_use]
pub const fn kind(frame: &Frame) -> &'static str {
    match frame {
        Frame::Hello(_) => "Hello",
        Frame::Have { .. } => "Have",
        Frame::Message { .. } => "Message",
        Frame::Presence { .. } => "Presence",
        Frame::Patch { .. } => "Patch",
        Frame::Ended { .. } => "Ended",
        Frame::Away { .. } => "Away",
        Frame::Back { .. } => "Back",
        Frame::Bidding { .. } => "Bidding",
        Frame::Arrangement { .. } => "Arrangement",
        Frame::EndedHere { .. } => "EndedHere",
        Frame::Share(_) => "Share",
        Frame::Machine(_) => "Machine",
        Frame::Start { .. } => "Start",
        Frame::Steer { .. } => "Steer",
        Frame::Update { .. } => "Update",
        Frame::Stood { .. } => "Stood",
        Frame::Stays { .. } => "Stays",
        Frame::Stops { .. } => "Stops",
        Frame::StartsOf { .. } => "StartsOf",
        Frame::Unbegun { .. } => "Unbegun",
        Frame::Regrow { .. } => "Regrow",
        Frame::Weigh { .. } => "Weigh",
        Frame::Stands { .. } => "Stands",
        Frame::Uses { .. } => "Uses",
        Frame::JoinBack(_) => "JoinBack",
        Frame::Sessions { .. } => "Sessions",
        Frame::Settle { .. } => "Settle",
        Frame::LayAhead(_) => "LayAhead",
        Frame::SettleLanded(_) => "SettleLanded",
        Frame::Moves { .. } => "Moves",
        Frame::Lands(_) => "Lands",
        Frame::Secret { .. } => "Secret",
        Frame::Take { .. } => "Take",
        Frame::Carry { .. } => "Carry",
        Frame::End { .. } => "End",
        Frame::Follow { .. } => "Follow",
        Frame::Replies(_) => "Replies",
        Frame::Run { .. } => "Run",
        Frame::Ran { .. } => "Ran",
        Frame::Taken { .. } => "Taken",
        Frame::Unrun { .. } => "Unrun",
        Frame::Feed { .. } => "Feed",
        Frame::FeedTaken { .. } => "FeedTaken",
        Frame::Entries { .. } => "Entries",
        Frame::Entered { .. } => "Entered",
        Frame::Unentries { .. } => "Unentries",
        Frame::Lend { .. } => "Lend",
        Frame::Lent { .. } => "Lent",
        Frame::Unlend { .. } => "Unlend",
        Frame::Hypha { .. } => "Hypha",
        Frame::Senses(_) => "Senses",
        Frame::Chemosense { .. } => "Chemosense",
        Frame::Started { .. } => "Started",
        Frame::HandedOver => "HandedOver",
        Frame::Carries { .. } => "Carries",
        Frame::Hands(_) => "Hands",
        Frame::Ways { .. } => "Ways",
        Frame::Watched { .. } => "Watched",
        Frame::Got { .. } => "Got",
        Frame::SwearBy { .. } => "SwearBy",
        Frame::Sworn { .. } => "Sworn",
    }
}

#[cfg(test)]
mod tests;
