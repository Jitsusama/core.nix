//! What each held session uses of its machine, as its own machine's
//! node says it: the `uses` a session bears in the reply to `Sessions`
//! (mycelium's the-socket.md), what the kernel counts of the scope its
//! hold runs in. Processor time, memory now and at its peak, bytes read
//! and written, and processes, each a count running from when the hold
//! began, with when the node read it.
//!
//! A rate is made of two readings and the `at` of each, by the node's
//! own clock: processor time as a share of one core, bytes as so many
//! a minute. One reading says memory and processes and no rate yet. A
//! count the kernel says none of is no count, never nought.
//!
//! Only a session's own machine's node says it, so this machine's node
//! is asked for this machine's sessions, each [`PACE`] while a place
//! that shows one is watched. Another machine's is asked through this
//! one's only while the launcher shows a cell there (`uses_far.rs`):
//! until then such a cell has a figure that can't be said, and says
//! why, as it says the words its node refused the ask in. A reading is
//! kept by the session's id and says nothing of where it came from, so
//! an answer brought from another machine's node is heard as this
//! one's is ([`Answer`]).
//!
//! A session a pi host runs has no figure of its own, for good: the
//! kernel counts the host's one process, which every session it runs
//! shares. Neither has one that no hold keeps, or whose hold runs in
//! no scope of its own. Those say so in words, since no figure exists.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::cell_traffic::Traffic;
use crate::clock;
use crate::holds::{PACE, WANTED_FOR, Wanted};
use crate::session::Session;
use crate::sprout;
use crate::survey::Hold;

/// How long the node may take to list its sessions: it says them from
/// memory, and a reading it keeps five seconds.
const PATIENCE: Duration = Duration::from_secs(5);

/// The longest two readings may be apart, by the node's clock, and
/// still make a rate, in milliseconds: over longer, what a cell takes
/// now would be said as its average since.
const SPAN_MOST_MS: i64 = 60_000;

/// One reading of what a session's hold uses, as a node said it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Used {
    /// When the node read it, by its own clock, in milliseconds.
    pub at: i64,
    /// When the hold began, as the node says it: every count runs from
    /// then, so two readings of different holds make no rate.
    pub since: String,
    /// Processor time used, in microseconds.
    pub cpu_usec: Option<u64>,
    /// Memory held now, and the most held at once, in bytes.
    pub memory: Option<u64>,
    pub peak: Option<u64>,
    /// Bytes read from its disks and written to them.
    pub read: Option<u64>,
    pub written: Option<u64>,
    /// Processes running in it.
    pub processes: Option<u64>,
    /// Bytes its own log holds now.
    pub log: Option<u64>,
    /// What its work trees hold, as its machine last measured them.
    pub trees: Option<Measured>,
    /// What its machine's firewall counted of its traffic, or why the
    /// node says no count.
    pub traffic: Traffic,
}

/// What a machine's measure of a session's work trees counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measured {
    /// The bytes it counted.
    pub bytes: u64,
    /// Whether it measured them whole: a measure cut short counted a
    /// floor of what they hold.
    pub whole: bool,
    /// When it ended, by the node's clock, in milliseconds, where that
    /// reads as a time.
    pub at: Option<i64>,
}

impl Measured {
    /// The measure `trees` is, as a node says one; none where it says
    /// none, or one in a shape this doesn't know, which costs the
    /// reading that one figure and not the rest.
    fn of(trees: &Value) -> Option<Self> {
        Some(Self {
            bytes: trees.get("bytes")?.as_u64()?,
            whole: trees.get("whole")?.as_bool()?,
            at: clock::ms_of(&trees["at"]),
        })
    }
}

impl Used {
    /// The reading a session's record bears as `uses`; none where it
    /// bears none, or one in a shape this doesn't know: no time it was
    /// read at, or a count that is neither whole nor null.
    #[must_use]
    pub fn said(record: &Value) -> Option<Self> {
        Self::of(record.get("uses")?)
    }

    /// The reading `uses` is, as a node says one of a session, under
    /// the same rule.
    #[must_use]
    pub fn of(uses: &Value) -> Option<Self> {
        let uses = Some(uses).filter(|uses| uses.is_object())?;
        let count = |key: &str| match uses.get(key) {
            None | Some(Value::Null) => Some(None),
            Some(count) => count.as_u64().map(Some),
        };
        let at = uses["at"]
            .as_str()
            .and_then(|_| clock::ms_of(&uses["at"]))?;
        Some(Self {
            at,
            since: uses["since"].as_str()?.to_owned(),
            cpu_usec: count("cpu_usec")?,
            memory: count("memory_bytes")?,
            peak: count("memory_peak_bytes")?,
            read: count("read_bytes")?,
            written: count("written_bytes")?,
            processes: count("processes")?,
            // A log's size in a shape this doesn't know costs that one
            // figure, as its trees' does, and not the reading.
            log: uses.get("log_bytes").and_then(Value::as_u64),
            trees: uses.get("trees").and_then(Measured::of),
            // Its traffic's too, with the reading's own time beside
            // it, which a day's rate of it is made over.
            traffic: Traffic::of(uses, at),
        })
    }
}

/// What a node's answer says of one session it lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listed {
    /// A reading of what its hold uses, boxed since a reading is far
    /// larger than no reading.
    Used(Box<Used>),
    /// It bears no `uses`: that node has no figure of it, as of every
    /// session on another machine.
    Bare,
    /// It bears one in a shape this doesn't know.
    Misread,
}

impl Listed {
    /// What a node said of a session it says something of: its reading,
    /// or one in a shape this doesn't know where `used` is none.
    #[must_use]
    pub fn read(used: Option<Used>) -> Self {
        used.map_or(Self::Misread, |used| Self::Used(Box::new(used)))
    }

    /// What a session's record says of what it uses.
    #[must_use]
    pub fn of(record: &Value) -> Self {
        match record.get("uses") {
            None | Some(Value::Null) => Self::Bare,
            Some(_) => Self::read(Used::said(record)),
        }
    }
}

/// One answer of a node's: what it said of each session, by pi's id.
#[derive(Debug, Clone)]
pub struct Answer {
    /// The machine whose node it is, "" for this machine's.
    pub machine: String,
    /// When it was heard, by this daemon's clock.
    pub heard: Instant,
    /// Each session it listed; none where it didn't answer.
    pub said: Option<HashMap<String, Listed>>,
    /// The words another machine's node refused the ask in, where it
    /// did (`uses_far.rs`).
    pub refused: Option<String>,
    /// Why it lists nothing, where it lists nothing and no node
    /// refused: what became of the ask at this machine's node, which
    /// every ask goes through.
    pub failed: Option<Failed>,
}

/// What became of an ask that brought no list. Its words for a drawer
/// are the vocabulary's, and what the node or the system said of it is
/// the journal's alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failed {
    /// This machine's node couldn't be reached.
    Unreached,
    /// This machine's node didn't answer in time.
    Silent,
    /// An answer came, in no shape read here.
    Misshapen,
}

impl Failed {
    /// What became of an ask the node left `unanswered`.
    #[must_use]
    pub(crate) fn of(unanswered: &sprout::Unanswered) -> Self {
        match unanswered {
            sprout::Unanswered::Unreached(_) => Self::Unreached,
            sprout::Unanswered::Silent => Self::Silent,
        }
    }
}

impl Answer {
    /// What this machine's node replied to `Sessions`, heard at `heard`:
    /// read from the reply's own JSON, since a reader of an older shape
    /// drops the key unseen. No reply is a node that didn't answer in
    /// time, until its reader says what became of the ask.
    #[must_use]
    pub fn of(reply: Option<&Value>, heard: Instant) -> Self {
        let sessions = reply.and_then(|reply| reply["Ok"]["Sessions"].as_array());
        let said = sessions.map(|sessions| {
            let listed = sessions.iter().filter_map(|record| {
                let id = Some(Session(record).id()).filter(|id| !id.is_empty())?;
                Some((id.to_owned(), Listed::of(record)))
            });
            listed.collect()
        });
        let failed = match (reply, &said) {
            (_, Some(_)) => None,
            (Some(_), None) => Some(Failed::Misshapen),
            (None, None) => Some(Failed::Silent),
        };
        Self {
            machine: String::new(),
            heard,
            said,
            refused: None,
            failed,
        }
    }
}

/// A rate, or a count: said, not to be said yet, or one the kernel
/// says none of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Figure<T> {
    Said(T),
    /// It exists and can't be said yet: a rate of one reading.
    Pending,
    /// The kernel counts none of it.
    Uncounted,
}

impl<T> Figure<T> {
    fn of(count: Option<T>) -> Self {
        count.map_or(Self::Uncounted, Self::Said)
    }

    /// The figure `made` of this one, where this one is said.
    fn made<U>(self, made: impl FnOnce(T) -> U) -> Figure<U> {
        match self {
            Self::Said(said) => Figure::Said(made(said)),
            Self::Pending => Figure::Pending,
            Self::Uncounted => Figure::Uncounted,
        }
    }

    /// The figure, where it is said.
    #[must_use]
    pub fn said(self) -> Option<T> {
        match self {
            Self::Said(said) => Some(said),
            Self::Pending | Self::Uncounted => None,
        }
    }
}

/// What a session uses now, from its last reading and the one before.
#[derive(Debug, Clone, PartialEq)]
pub struct Use {
    /// Memory now and at its peak, in bytes, and processes.
    pub memory: Figure<u64>,
    pub peak: Figure<u64>,
    pub processes: Figure<u64>,
    /// The processors it keeps busy, as a share of one core.
    pub cores: Figure<f64>,
    /// Bytes read and written a minute.
    pub read: Figure<u64>,
    pub written: Figure<u64>,
    /// Bytes its own log holds, and what its work trees hold as last
    /// measured: none where its node says none of it.
    pub log: Option<u64>,
    pub trees: Option<Measured>,
    /// What its machine's firewall counted of its traffic, or why its
    /// node says no count.
    pub traffic: Traffic,
    /// How long the two readings its rates are made of are apart.
    pub span: Option<Duration>,
    /// When its hold began, in milliseconds, where that reads as a time.
    pub since: Option<i64>,
}

impl Use {
    /// What the places sum of it: processors busy, as cores, and memory.
    #[must_use]
    pub fn hold(&self) -> Option<Hold> {
        Some(Hold {
            cores: self.cores.said()?,
            memory: self.memory.said()?,
        })
    }
}

/// A session's last reading, the one before it where the two make a
/// rate, when a node first said the last, and which machine's node.
#[derive(Debug, Clone)]
struct Pair {
    now: Used,
    before: Option<Used>,
    heard: Instant,
    from: String,
}

impl Pair {
    fn used(&self) -> Use {
        let now = &self.now;
        let span = self.before.as_ref().and_then(|before| {
            let apart = u64::try_from(now.at - before.at).ok()?;
            (apart > 0).then(|| Duration::from_millis(apart))
        });
        // A count that fell began again, and says no rate.
        let risen = |count: fn(&Used) -> Option<u64>| match count(now) {
            None => Figure::Uncounted,
            Some(after) => {
                let before = self.before.as_ref().and_then(count);
                let rose = before.and_then(|before| after.checked_sub(before));
                rose.zip(span).map_or(Figure::Pending, Figure::Said)
            }
        };
        // The kernel counts processor time in microseconds.
        let share = |(used, span): (u64, Duration)| {
            Duration::from_micros(used).as_secs_f64() / span.as_secs_f64()
        };
        // One past what a count holds is said as the most there is.
        let a_minute = |(bytes, span): (u64, Duration)| {
            let rate = u128::from(bytes) * 60_000 / span.as_millis().max(1);
            u64::try_from(rate).unwrap_or(u64::MAX)
        };
        Use {
            memory: Figure::of(now.memory),
            peak: Figure::of(now.peak),
            processes: Figure::of(now.processes),
            cores: risen(|used| used.cpu_usec).made(share),
            read: risen(|used| used.read).made(a_minute),
            written: risen(|used| used.written).made(a_minute),
            log: now.log,
            trees: now.trees,
            traffic: now.traffic,
            span,
            since: clock::ms_of(&json!(now.since)),
        }
    }
}

/// Why a figure that exists can't be said yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// It runs on another machine, whose node is asked of it only
    /// while the launcher shows the cell, and isn't now.
    Far,
    /// Its machine's node is asked and nothing of its answer is in
    /// hand yet: the reader rests while no place shows a hold, so the
    /// first making of one is ahead of its first reading.
    Asked,
    /// Its machine's node answered lately and lists no such session,
    /// as of one begun since.
    Unnamed,
    /// The last ask brought no list, for this.
    Failed(Failed),
    /// Its machine's node answers and says no session's, as one from
    /// before it counted them does.
    Older,
    /// Its machine's node says it in a shape this doesn't know.
    Misread,
}

/// Why no figure exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absent {
    /// A pi host runs it, with this many sessions in all where the
    /// realm says more than it alone.
    Hosted(usize),
    /// No hold keeps it.
    Unheld,
    /// Its hold runs in no scope of its own.
    Unscoped,
}

/// What can be said of what a cell uses.
#[derive(Debug, Clone, PartialEq)]
pub enum Uses {
    Said(Use),
    Unread(Unread),
    /// Its machine's node was asked and refused, in these words of the
    /// node's own: a figure exists, and can't be said.
    Refused(String),
    Absent(Absent),
}

impl Uses {
    /// What the places sum of it, where a reading says both.
    #[must_use]
    pub fn hold(&self) -> Option<Hold> {
        match self {
            Self::Said(used) => used.hold(),
            Self::Unread(_) | Self::Refused(_) | Self::Absent(_) => None,
        }
    }
}

/// How a node last answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stood {
    Unanswered(Failed),
    /// It answered, and said no session's.
    Silent,
    Says,
}

/// What the nodes last said their sessions use.
#[derive(Debug, Default)]
pub struct Told {
    readings: HashMap<String, Pair>,
    /// The sessions a machine's node last listed with no reading, by
    /// that machine and pi's id: when, and whether it was one misread.
    unsaid: HashMap<(String, String), (Instant, bool)>,
    /// How each machine's node last answered and when, this machine's
    /// under "".
    stood: HashMap<String, (Instant, Stood)>,
    /// The words a machine's node last refused the ask in, and when,
    /// while it hasn't answered since.
    refused: HashMap<String, (Instant, String)>,
    /// The sessions another machine's node is asked of now, by that
    /// machine and pi's id, and when that was last said.
    asked: HashMap<(String, String), Instant>,
    /// How often such a node is asked, as that was last said: nought
    /// until one is.
    far_pace: Duration,
}

/// Whether a session runs in a pi host: its record names its host, or
/// its presence says it is hosted.
fn hosted(session: Session) -> bool {
    let said = |value: Option<&Value>| {
        value.is_some_and(|said| !matches!(said, Value::Null | Value::Bool(false)))
    };
    said(session.0.get("host")) || said(session.presence().and_then(|own| own.get("hosted")))
}

impl Told {
    /// Takes an answer. A reading read at another time than the one
    /// held takes its place, and makes a pair with it where it is the
    /// later, both are of one hold and the two are near enough by the
    /// node's clock and by this one. One said again is no newer for
    /// it: a node keeps a reading five seconds, and one it never reads
    /// anew grows old as any does. A session the node lists with no
    /// reading has none from that node any more.
    pub fn hear(&mut self, answer: Answer) {
        let Answer {
            machine,
            heard,
            said,
            refused,
            failed,
        } = answer;
        let life = self.life(&machine);
        match refused {
            Some(why) => self.refused.insert(machine.clone(), (heard, why)),
            None => self.refused.remove(&machine),
        };
        let says = |said: &HashMap<String, Listed>| {
            let mut listed = said.values();
            listed.any(|one| matches!(one, Listed::Used(_)))
        };
        let stood = match &said {
            // One that lists nothing and says no why never came.
            None => Stood::Unanswered(failed.unwrap_or(Failed::Silent)),
            Some(said) if says(said) => Stood::Says,
            Some(_) => Stood::Silent,
        };
        for (id, listed) in said.into_iter().flatten() {
            let used = match listed {
                Listed::Used(used) => *used,
                unsaid => {
                    let own = |pair: &Pair| pair.from == machine;
                    if self.readings.get(&id).is_some_and(own) {
                        self.readings.remove(&id);
                    }
                    let misread = matches!(unsaid, Listed::Misread);
                    self.unsaid.insert((machine.clone(), id), (heard, misread));
                    continue;
                }
            };
            self.unsaid.remove(&(machine.clone(), id.clone()));
            let mut pair = Pair {
                now: used,
                before: None,
                heard,
                from: machine.clone(),
            };
            if let Some(held) = self.readings.remove(&id) {
                if held.now.at == pair.now.at {
                    pair = held;
                } else {
                    let apart = pair.now.at - held.now.at;
                    let near = (1..=SPAN_MOST_MS).contains(&apart)
                        && heard.saturating_duration_since(held.heard) <= life
                        && held.now.since == pair.now.since;
                    pair.before = near.then_some(held.now);
                }
            }
            self.readings.insert(id, pair);
        }
        self.stood.insert(machine, (heard, stood));
        let (own, far) = (self.life(""), self.life("far"));
        let lately = |machine: &str, at: Instant| {
            let life = if machine.is_empty() { own } else { far };
            heard.saturating_duration_since(at) <= life
        };
        self.readings
            .retain(|_, pair| lately(&pair.from, pair.heard));
        self.unsaid
            .retain(|(machine, _), (at, _)| lately(machine, *at));
        self.refused.retain(|machine, (at, _)| lately(machine, *at));
    }

    /// Takes which sessions each other machine's node is asked of from
    /// `at` on, whole, and at what `pace`: one named no more is asked
    /// of no longer, and says so rather than that its node hasn't
    /// answered.
    pub fn asked(&mut self, shown: &BTreeMap<String, Vec<String>>, at: Instant, pace: Duration) {
        if !shown.is_empty() {
            self.far_pace = pace;
        }
        let named = shown.iter().flat_map(|(machine, sessions)| {
            let keyed = |id: &String| ((machine.clone(), id.clone()), at);
            sessions.iter().map(keyed)
        });
        self.asked = named.collect();
    }

    /// How long what `machine`'s node said is a reading of now: a pace
    /// of its asker's and as long again as a reader is wanted for.
    /// Another machine's node is asked at the pace last said, which is
    /// never read as faster than this machine's is read.
    fn life(&self, machine: &str) -> Duration {
        let pace = if machine.is_empty() {
            PACE
        } else {
            self.far_pace.max(PACE)
        };
        WANTED_FOR + pace
    }

    /// Whether what `machine`'s node said at `heard` is still a reading
    /// of `now`: the reader rests once no place shows one, and what it
    /// read before is not what is used now.
    fn lately(&self, machine: &str, heard: Instant, now: Instant) -> bool {
        now.saturating_duration_since(heard) <= self.life(machine)
    }

    /// What the session `id` uses, as a reading of `now` says it.
    #[must_use]
    pub fn used(&self, id: &str, now: Instant) -> Option<Use> {
        let pair = self.readings.get(id)?;
        self.lately(&pair.from, pair.heard, now)
            .then(|| pair.used())
    }

    /// What can be said at `now` of what `session` uses. `shares` counts
    /// the sessions its pi host runs, asked only of a hosted one, and
    /// `mac` says whether this machine is a Mac, where no hold runs in
    /// a scope, asked only of a hold here its node says nothing of.
    #[must_use]
    pub fn of(
        &self,
        session: Session,
        shares: impl FnOnce() -> usize,
        mac: impl FnOnce() -> bool,
        now: Instant,
    ) -> Uses {
        if let Some(used) = self.used(session.id(), now) {
            return Uses::Said(used);
        }
        if hosted(session) {
            return Uses::Absent(Absent::Hosted(shares()));
        }
        // A node says nothing of a session no hold keeps, whatever it
        // counts and wherever it runs.
        if session.0["held"].as_str().is_none() {
            return Uses::Absent(Absent::Unheld);
        }
        let here = session.here();
        let node = if here { "" } else { session.machine() };
        let named = (node.to_owned(), session.id().to_owned());
        // Whatever its machine's node says of another cell there, or
        // refuses, nothing is being asked of this one.
        let asked = self.asked.get(&named);
        if !here && !asked.is_some_and(|at| self.lately(node, *at, now)) {
            return Uses::Unread(Unread::Far);
        }
        let refused = self.refused.get(node);
        let refused = refused.filter(|(heard, _)| self.lately(node, *heard, now));
        if let Some((_, why)) = refused {
            return Uses::Refused(why.clone());
        }
        let stood = self.stood.get(node);
        let stood = stood.filter(|(heard, _)| self.lately(node, *heard, now));
        let stood = stood.map(|(_, stood)| *stood);
        // What its own machine's node last said of it, where that node
        // listed it: this machine's lists every session of the realm,
        // and says nothing by it of one that runs elsewhere.
        let unsaid = self.unsaid.get(&named);
        let unsaid = unsaid.filter(|(heard, _)| self.lately(node, *heard, now));
        match (unsaid.map(|(_, misread)| *misread), stood) {
            (Some(true), _) => Uses::Unread(Unread::Misread),
            // Listed with no figure by a node that counts others: its
            // hold has no scope of its own to count.
            (Some(false), Some(Stood::Says)) => Uses::Absent(Absent::Unscoped),
            // Another machine's node says only what was asked of it,
            // and one from before it counted them refuses the ask.
            (Some(false), Some(Stood::Silent)) if !here || mac() => Uses::Absent(Absent::Unscoped),
            (Some(false), Some(Stood::Silent)) => Uses::Unread(Unread::Older),
            // Nothing its node said lately is in hand: it is asked,
            // and its answer is still to come.
            (_, None) => Uses::Unread(Unread::Asked),
            (_, Some(Stood::Unanswered(failed))) => Uses::Unread(Unread::Failed(failed)),
            // Another machine's node says only what was asked of it:
            // its last answer was of other cells, and this one's is
            // still to come.
            (None, _) if !here => Uses::Unread(Unread::Asked),
            // This machine's node answered, and hasn't listed it, as
            // one begun since.
            (None, _) => Uses::Unread(Unread::Unnamed),
        }
    }
}

/// The machine whose node is asked what `session` uses, where that is
/// another machine's: one that runs there, in a hold of its own. Of
/// any other no node there has a figure, so none is asked.
#[must_use]
pub fn asked_of(session: Session<'_>) -> Option<&str> {
    let counted = session.0["held"].as_str().is_some() && !hosted(session);
    let machine = Some(session.machine()).filter(|machine| !machine.is_empty());
    machine.filter(|_| counted && !session.here())
}

/// How many sessions among `all` the pi host that runs `session` runs,
/// itself among them: those on its machine whose record names its host.
/// One where its record names none.
#[must_use]
pub fn sharing<'a>(session: Session, all: impl Iterator<Item = Session<'a>>) -> usize {
    fn host(one: Session<'_>) -> Option<&str> {
        one.0.get("host").and_then(Value::as_str)
    }
    let Some(own) = host(session) else {
        return 1;
    };
    let machine = session.machine();
    let same = |one: &Session| one.machine() == machine && host(*one) == Some(own);
    all.filter(same).count().max(1)
}

/// Asks the node at `node` for its sessions each [`PACE`] while
/// `wanted` says a place shows what one uses, handing each answer to
/// `tell`, until `tell` says its hearer has gone. Its own thread's.
pub fn read_while_wanted(node: &Path, wanted: &Arc<Wanted>, tell: impl Fn(Answer) -> bool) {
    // Why the node last gave no list, told the journal once each time
    // it changes: every place says the unread mark meanwhile.
    let mut failed = None;
    loop {
        wanted.wait_until_wanted();
        let reply = sprout::asked(node, &json!("Sessions"), PATIENCE);
        let why = unlisted(&reply);
        if why != failed {
            match &why {
                Some(why) => eprintln!("agents: what each session uses is unread: {why}"),
                None => eprintln!("agents: what each session uses is read again"),
            }
            failed = why;
        }
        // What became of the ask is said beside the mark, in a drawer.
        let mut answer = Answer::of(reply.as_ref().ok(), Instant::now());
        if let Err(unanswered) = &reply {
            answer.failed = Some(Failed::of(unanswered));
        }
        if !tell(answer) {
            return;
        }
        std::thread::sleep(PACE);
    }
}

/// Why the node's `reply` lists no sessions, where it lists none.
fn unlisted(reply: &Result<Value, sprout::Unanswered>) -> Option<String> {
    match reply {
        Err(sprout::Unanswered::Unreached(why)) => {
            Some(format!("the node couldn't be reached: {why}"))
        }
        Err(sprout::Unanswered::Silent) => Some("the node didn't answer in time".to_owned()),
        Ok(reply) if reply["Ok"]["Sessions"].is_array() => None,
        Ok(reply) => {
            let said: String = reply.to_string().chars().take(200).collect();
            Some(format!("the node answered {said}"))
        }
    }
}

#[cfg(test)]
#[path = "uses_tests.rs"]
mod tests;
