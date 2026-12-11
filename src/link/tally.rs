//! What a link sends, counted by the kind of frame: how many of each and
//! how many bytes their lines took. A realm's links once ran a third of a
//! home uplink, and nothing said which frames it went on, so each end
//! counts every line it writes, keeps the count in its store each minute
//! and as it ends, and `mycelium health` says it for each link up and
//! summed over them.
//!
//! Long because its tests, half of it, each say a link's frames and
//! read the tally they leave.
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

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{Frame, copies, stubs};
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
    /// what the links that don't name it shared of it.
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
    pub const fn new(writing: W, since: i64) -> Self {
        Self {
            writing,
            tally: Tally::since(since),
            here: None,
            relayed: BTreeSet::new(),
            worker: None,
            between: BTreeSet::new(),
            shared: BTreeMap::new(),
            copies: None,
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
        Frame::Weigh { .. } => "Weigh",
        Frame::Stands { .. } => "Stands",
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
        Frame::Entries { .. } => "Entries",
        Frame::Entered { .. } => "Entered",
        Frame::Unentries { .. } => "Unentries",
        Frame::Lend { .. } => "Lend",
        Frame::Lent { .. } => "Lent",
        Frame::Unlend { .. } => "Unlend",
        Frame::Hypha { .. } => "Hypha",
        Frame::Senses(_) => "Senses",
        Frame::Started { .. } => "Started",
        Frame::HandedOver => "HandedOver",
        Frame::Carries { .. } => "Carries",
        Frame::Hands(_) => "Hands",
        Frame::Ways { .. } => "Ways",
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::link::membership::{Membership, Realm};
    use crate::link::{send, stubs};
    use crate::share::exchange::Say;
    use crate::share::settle::State;
    use crate::share::version::Version;

    const QUEST: &str = "QEST-20261115-3QK7XW";
    const OTHER: &str = "QEST-20261116-8HV2MD";

    /// What skiff's end of a link has counted once it has said its hello
    /// and then `frames`, as its store keeps it, and how long each of
    /// those frames' lines was.
    async fn counted(frames: &[Frame]) -> (serde_json::Value, Vec<u64>) {
        let mut writing = Counted::new(tokio::io::sink(), 5);
        let skiff = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        send(&mut writing, &Frame::Hello(skiff.hello()))
            .await
            .expect("a hello goes");
        let mut lines = Vec::new();
        for frame in frames {
            send(&mut writing, frame).await.expect("a frame goes");
            let line = serde_json::to_vec(frame).expect("a frame writes");
            lines.push(line.len() as u64 + 1);
        }
        let kept = serde_json::to_value(&writing.tally).expect("a tally writes");
        (kept, lines)
    }

    /// One frame of `bytes`, as a tally writes a count.
    fn one(bytes: u64) -> serde_json::Value {
        json!({"frames": 1, "bytes": bytes})
    }

    /// The state of a file changed once on each of `machines`.
    fn changed_on(machines: &[&str]) -> State {
        State {
            hash: Some("0".repeat(64)),
            version: machines
                .iter()
                .fold(Version::default(), |version, machine| {
                    version.changed_on(machine)
                }),
        }
    }

    /// A whole file of `quest`'s, changed on `machines`, as it crosses.
    fn file(quest: &str, machines: &[&str]) -> Frame {
        Frame::Share(Say::File {
            quest: quest.to_owned(),
            file: "notes.md".to_owned(),
            state: changed_on(machines),
            body: Some("aGVyb24=".to_owned()),
            mode: None,
        })
    }

    /// A piece of a file of `quest`'s, changed on `machines`.
    fn piece(quest: &str, machines: &[&str]) -> Frame {
        Frame::Share(Say::Piece {
            quest: quest.to_owned(),
            file: "scratch/chart.bin".to_owned(),
            state: changed_on(machines),
            at: 0,
            len: 200_000,
            body: "aGVyb24=".to_owned(),
            mode: None,
        })
    }

    /// What this end holds of `quest`, naming no file.
    fn holds(quest: &str) -> Frame {
        Frame::Share(Say::Holds {
            quest: quest.to_owned(),
            files: BTreeMap::new(),
        })
    }

    /// An ask for `file` of `quest`'s.
    fn want(quest: &str, file: &str) -> Frame {
        Frame::Share(Say::Want {
            quest: quest.to_owned(),
            file: file.to_owned(),
            at: None,
        })
    }

    /// `session`'s presence: a stub for one on the worker `relayed`
    /// names, or a session of this machine's own.
    fn presence(session: &str, relayed: Option<&str>) -> Frame {
        let mut body = json!({"session": session, "state": "idle"});
        if let Some(worker) = relayed {
            body[stubs::RELAYED_FROM] = json!(worker);
        }
        Frame::Presence {
            session: session.to_owned(),
            body,
            leases: None,
            held: None,
            started_by: None,
            held_before: Vec::new(),
            returning: None,
        }
    }

    /// What moved of `session`'s presence.
    fn patch(session: &str) -> Frame {
        Frame::Patch {
            session: session.to_owned(),
            set: [("state".to_owned(), json!("busy"))].into_iter().collect(),
            unset: Vec::new(),
            leases: None,
            held: None,
            started_by: None,
            held_before: Vec::new(),
            returning: None,
        }
    }

    /// A message, as this machine's link keeps one said on `worker`,
    /// or one said here.
    fn message(id: &str, worker: Option<&str>) -> Frame {
        let said = json!({"from": "@20KSI7", "text": "the tide turns"});
        let body = match worker {
            Some(worker) => crate::link::said_on_worker(said, worker),
            None => said,
        };
        Frame::Message {
            id: id.to_owned(),
            body,
            path: Vec::new(),
        }
    }

    #[tokio::test]
    async fn a_file_this_machine_never_changed_is_counted_as_passed_on() {
        // Proves a link counts apart the files it only passes on: one
        // whose version holds no change of this machine's was written
        // elsewhere and crosses this machine on its way, while one this
        // machine changed at all, or that no machine has, and what this
        // end says of a quest, are its own.
        let (tally, lines) = counted(&[
            file(QUEST, &["wren"]),
            file(QUEST, &["wren", "skiff"]),
            file(QUEST, &["skiff"]),
            piece(QUEST, &["wren", "tern"]),
            file(QUEST, &[]),
            holds(QUEST),
            want(QUEST, "notes.md"),
        ])
        .await;
        assert_eq!(tally["kinds"]["Share"]["frames"], 7, "{tally}");
        assert_eq!(
            tally["passed"],
            json!({"Share": {"frames": 2, "bytes": lines[0] + lines[3]}}),
            "only the file and the piece no change of skiff's is in: {tally}"
        );
    }

    #[tokio::test]
    async fn a_workers_session_and_its_words_are_counted_as_passed_on() {
        // Proves a link counts apart what it says for a worker: the
        // stub of a session there, what moves of it and its ending, and
        // a message said there, while this machine's own sessions and
        // messages are its own. An id that ended as a worker's and is
        // said again as a session here is this machine's from then.
        let (tally, lines) = counted(&[
            presence("lane", Some("wren")),
            patch("lane"),
            presence("mine", None),
            patch("mine"),
            Frame::Ended {
                session: "lane".to_owned(),
            },
            Frame::Ended {
                session: "mine".to_owned(),
            },
            presence("lane", None),
            patch("lane"),
            message("m1", Some("wren")),
            message("m2", None),
        ])
        .await;
        assert_eq!(tally["kinds"]["Presence"]["frames"], 3, "{tally}");
        assert_eq!(tally["kinds"]["Patch"]["frames"], 3, "{tally}");
        assert_eq!(
            tally["passed"],
            json!({
                "Presence": one(lines[0]),
                "Patch": one(lines[1]),
                "Ended": one(lines[4]),
                "Message": one(lines[8]),
            }),
            "only the worker's session and message are passed on: {tally}"
        );
    }

    #[tokio::test]
    async fn a_patch_saying_whose_a_session_is_moves_how_it_is_counted() {
        // Proves a link follows a session that changes hands with no
        // presence said whole: a patch that takes the worker's name off
        // a stub makes the session this machine's from that line on,
        // and one that puts a worker's name on makes it the worker's.
        let moved = |session: &str, worker: Option<&str>| Frame::Patch {
            session: session.to_owned(),
            set: worker
                .map(|worker| (stubs::RELAYED_FROM.to_owned(), json!(worker)))
                .into_iter()
                .collect(),
            unset: match worker {
                Some(_) => Vec::new(),
                None => vec![stubs::RELAYED_FROM.to_owned()],
            },
            leases: None,
            held: None,
            started_by: None,
            held_before: Vec::new(),
            returning: None,
        };
        let (tally, lines) = counted(&[
            presence("lane", Some("wren")),
            moved("lane", None),
            patch("lane"),
            presence("mine", None),
            moved("mine", Some("wren")),
            patch("mine"),
        ])
        .await;
        assert_eq!(tally["kinds"]["Patch"]["frames"], 4, "{tally}");
        assert_eq!(
            tally["passed"],
            json!({
                "Presence": one(lines[0]),
                "Patch": {"frames": 2, "bytes": lines[4] + lines[5]},
            }),
            "a session is counted as whose its last line said it was: {tally}"
        );
    }

    #[tokio::test]
    async fn what_is_shared_is_counted_by_its_quest() {
        // Proves a link counts what it shares by the quest each line
        // names, a file's bytes and what is said of them alike, so a
        // read says which quest's files a link went on; a line naming
        // every quest, and one of no share, are counted under none.
        // A tally kept before this reads as it was, and says nothing
        // more.
        let every = serde_json::from_value::<Frame>(json!({
            "Share": {"Shares": {"quests": [QUEST, OTHER]}},
        }))
        .expect("a frame");
        let (tally, lines) = counted(&[
            file(QUEST, &["skiff"]),
            piece(QUEST, &["wren"]),
            holds(QUEST),
            want(OTHER, "notes.md"),
            every,
            presence("mine", None),
        ])
        .await;
        assert_eq!(tally["kinds"]["Share"]["frames"], 5, "{tally}");
        assert_eq!(
            tally["quests"],
            json!({
                QUEST: {
                    "frames": 3,
                    "bytes": lines[0] + lines[1] + lines[2],
                    "passed": one(lines[1]),
                },
                OTHER: one(lines[3]),
            }),
            "each share is counted under the quest it names, and what of it was \
             passed on beside it: {tally}"
        );

        let before = json!({"since": 5, "kinds": {"Share": {"frames": 1, "bytes": 9}}});
        let read: Tally = serde_json::from_value(before.clone()).expect("an older tally reads");
        assert_eq!(
            serde_json::to_value(&read).expect("a tally writes"),
            before,
            "a tally with nothing passed on or shared says neither"
        );
    }

    #[tokio::test]
    async fn only_the_quests_most_was_shared_of_are_kept_by_name() {
        // Proves a link's tally names at most 64 quests, so a link that
        // shares hundreds keeps a small file each minute: past that the
        // quest least was shared of gives up its name, and its count is
        // kept with the others', so nothing shared goes uncounted.
        let quest = |nth: usize| format!("QEST-20261117-{nth:06}");
        let frames: Vec<Frame> = (0..70)
            .map(|nth| want(&quest(nth), &"x".repeat(nth + 1)))
            .collect();
        let (tally, lines) = counted(&frames).await;
        let named = tally["quests"].as_object().expect("quests are named");
        assert_eq!(named.len(), 64, "{tally}");
        for nth in 0..70 {
            assert_eq!(
                named.contains_key(&quest(nth)),
                nth >= 6,
                "the six least was shared of give up their names: {nth}"
            );
        }
        assert_eq!(
            tally["others"],
            json!({"frames": 6, "bytes": lines[..6].iter().sum::<u64>()}),
            "what they were sent is still counted: {tally}"
        );
    }

    #[tokio::test]
    async fn a_quest_that_turns_heavy_later_takes_a_name_from_the_least() {
        // Proves the quests named are the 64 most was shared of however
        // late one grew: a quest first shared once 64 are named, each
        // with more than one line, takes a name as soon as more was
        // shared of it than of the least of them, with all it was sent
        // and what of that was passed on, before the line that names it
        // as with it. One that only ties the least leaves the names as
        // they are, and of those that tie as least the first by name
        // gives its up. What the others were sent is then less what
        // the late quest was sent before, and more what the one that
        // gave its name up was; and that one takes a name back, with
        // all it was sent before as after, once more is shared of it.
        // Every line is a file's and as long, a heron's passed on.
        let quest = |nth: usize| format!("QEST-20261118-{nth:06}");
        let (tied, late) = ("QEST-20261118-TIED00", "QEST-20261118-LATE00");
        let (own, passed) = (
            |quest: &str| file(quest, &["skiff"]),
            |quest: &str| file(quest, &["heron"]),
        );
        let mut frames: Vec<Frame> = (0..128).map(|nth| own(&quest(nth % 64))).collect();
        frames.extend([own(tied), own(tied), passed(late), own(late)]);
        let (before, lines) = counted(&frames).await;
        let line = lines[0];
        assert!(lines.iter().all(|other| *other == line), "{lines:?}");
        assert_eq!(before["quests"][tied], json!(null), "{before}");
        assert_eq!(before["quests"][late], json!(null), "{before}");
        assert_eq!(
            before["others"],
            json!({"frames": 4, "bytes": 4 * line}),
            "a quest that only ties the least takes no name: {before}"
        );

        frames.push(passed(late));
        let (tally, _) = counted(&frames).await;
        let named = tally["quests"].as_object().expect("quests are named");
        assert_eq!(named.len(), 64, "{tally}");
        assert_eq!(
            named.get(late),
            Some(&json!({
                "frames": 3, "bytes": 3 * line,
                "passed": {"frames": 2, "bytes": 2 * line},
            })),
            "the late quest is named, with all it was sent and what of that was passed \
             on, before the line that named it as with it: {tally}"
        );
        assert_eq!(
            (0..64).find(|nth| !named.contains_key(&quest(*nth))),
            Some(0),
            "the first by name of the least gave its name up: {tally}"
        );
        assert_eq!(
            tally["others"],
            json!({"frames": 4, "bytes": 4 * line}),
            "the others hold the one that tied and the one that gave its name up, \
             and the late quest no more: {tally}"
        );

        frames.push(passed(&quest(0)));
        let (tally, _) = counted(&frames).await;
        let named = tally["quests"].as_object().expect("quests are named");
        assert_eq!(
            named.get(&quest(0)),
            Some(&json!({"frames": 3, "bytes": 3 * line, "passed": one(line)})),
            "the one that gave its name up takes one back, with all it was sent: {tally}"
        );
        assert_eq!(
            (0..64).find(|nth| !named.contains_key(&quest(*nth))),
            Some(1),
            "from the next by name of the least: {tally}"
        );
        assert_eq!(
            tally["others"],
            json!({"frames": 4, "bytes": 4 * line}),
            "the others hold the one that tied and the one that now gave its name up, \
             and nothing of the one named again: {tally}"
        );
    }

    #[tokio::test]
    async fn a_session_said_as_this_machines_own_or_ended_is_a_workers_no_more() {
        // Proves each way a link stops counting a session as a
        // worker's, apart from the other: one said again whole as this
        // machine's own, as every change goes to an end that takes no
        // patches, has its ending counted as this machine's; and one
        // that ended is forgotten, so what a link says of that id after
        // is this machine's.
        let (tally, lines) = counted(&[
            presence("lane", Some("wren")),
            presence("lane", None),
            Frame::Ended {
                session: "lane".to_owned(),
            },
            presence("dock", Some("wren")),
            Frame::Ended {
                session: "dock".to_owned(),
            },
            patch("dock"),
        ])
        .await;
        assert_eq!(
            tally["passed"],
            json!({
                "Presence": {"frames": 2, "bytes": lines[0] + lines[3]},
                "Ended": one(lines[4]),
            }),
            "only the stubs and the ending of the one still a worker's: {tally}"
        );
    }

    #[test]
    fn each_kind_is_named_as_its_line_says_it() {
        // Proves the tally names each kind as the line's own tag, so what
        // health says reads against a captured line.
        let frames = [
            Frame::HandedOver,
            Frame::Ended {
                session: "a".to_owned(),
            },
            Frame::Taken { ask: 1 },
        ];
        for frame in frames {
            let line = serde_json::to_value(&frame).expect("a frame writes");
            let tag = match &line {
                serde_json::Value::String(tag) => tag.clone(),
                serde_json::Value::Object(fields) => fields.keys().next().expect("a tag").clone(),
                other => panic!("a frame is a tag or an object: {other}"),
            };
            assert_eq!(kind(&frame), tag, "{line}");
        }
    }

    #[test]
    fn a_tally_counts_each_kinds_frames_and_bytes_and_their_whole() {
        // Proves each kind's frames and bytes are counted apart and summed
        // whole.
        let mut tally = Tally::since(5);
        tally.count("Presence", 300);
        tally.count("Presence", 200);
        tally.count("Message", 60_000);
        assert_eq!(
            tally.kinds["Presence"],
            Count {
                frames: 2,
                bytes: 500
            }
        );
        assert_eq!(
            tally.kinds["Message"],
            Count {
                frames: 1,
                bytes: 60_000
            }
        );
        assert_eq!(
            tally.whole(),
            Count {
                frames: 3,
                bytes: 60_500
            }
        );
        assert_eq!(tally.since, 5);
    }
}
