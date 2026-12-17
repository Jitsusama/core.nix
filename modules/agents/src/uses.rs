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
//! that shows one is watched. No ask reaches another machine's yet: a
//! cell there has a figure that can't be said, and says why. A reading
//! is kept by the session's id and says nothing of where it came from,
//! so an answer brought from another machine's node is heard as this
//! one's is ([`Answer`]).
//!
//! A session a pi host runs has no figure of its own, for good: the
//! kernel counts the host's one process, which every session it runs
//! shares. Neither has one that no hold keeps, or whose hold runs in
//! no scope of its own. Those say so in words, since no figure exists.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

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
}

impl Used {
    /// The reading a session's record bears as `uses`; none where it
    /// bears none, or one in a shape this doesn't know: no time it was
    /// read at, or a count that is neither whole nor null.
    #[must_use]
    pub fn said(record: &Value) -> Option<Self> {
        let uses = record.get("uses").filter(|uses| uses.is_object())?;
        let count = |key: &str| match uses.get(key) {
            None | Some(Value::Null) => Some(None),
            Some(count) => count.as_u64().map(Some),
        };
        Some(Self {
            at: uses["at"]
                .as_str()
                .and_then(|_| clock::ms_of(&uses["at"]))?,
            since: uses["since"].as_str()?.to_owned(),
            cpu_usec: count("cpu_usec")?,
            memory: count("memory_bytes")?,
            peak: count("memory_peak_bytes")?,
            read: count("read_bytes")?,
            written: count("written_bytes")?,
            processes: count("processes")?,
        })
    }
}

/// One answer of a node's: what it said each session uses, by pi's id.
#[derive(Debug, Clone)]
pub struct Answer {
    /// The machine whose node it is, "" for this machine's.
    pub machine: String,
    /// When it was heard, by this daemon's clock.
    pub heard: Instant,
    /// Each session it said `uses` of; none where it didn't answer.
    pub said: Option<HashMap<String, Used>>,
}

impl Answer {
    /// What this machine's node replied to `Sessions`, heard at `heard`:
    /// read from the reply's own JSON, since a reader of an older shape
    /// drops the key unseen.
    #[must_use]
    pub fn of(reply: Option<&Value>, heard: Instant) -> Self {
        let sessions = reply.and_then(|reply| reply["Ok"]["Sessions"].as_array());
        let said = sessions.map(|sessions| {
            let used = sessions.iter().filter_map(|record| {
                let id = Some(Session(record).id()).filter(|id| !id.is_empty())?;
                Some((id.to_owned(), Used::said(record)?))
            });
            used.collect()
        });
        Self {
            machine: String::new(),
            heard,
            said,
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
/// rate, and when a node last said it.
#[derive(Debug, Clone)]
struct Pair {
    now: Used,
    before: Option<Used>,
    heard: Instant,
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
            span,
            since: clock::ms_of(&json!(now.since)),
        }
    }
}

/// Why a figure that exists can't be said yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// It runs on another machine, whose node nothing here asks yet.
    Far,
    /// Its machine's node hasn't answered, or not lately.
    Unanswered,
    /// Its machine's node answers and says no session's, as one from
    /// before it counted them does.
    Older,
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
    Absent(Absent),
}

impl Uses {
    /// What the places sum of it, where a reading says both.
    #[must_use]
    pub fn hold(&self) -> Option<Hold> {
        match self {
            Self::Said(used) => used.hold(),
            Self::Unread(_) | Self::Absent(_) => None,
        }
    }
}

/// How a node last answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stood {
    Unanswered,
    /// It answered, and said no session's.
    Silent,
    Says,
}

/// What the nodes last said their sessions use.
#[derive(Debug, Default)]
pub struct Told {
    readings: HashMap<String, Pair>,
    /// How each machine's node last answered and when, this machine's
    /// under "".
    stood: HashMap<String, (Instant, Stood)>,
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
    /// Takes an answer: a reading newer than the one held makes a pair
    /// with it where both are of one hold and near enough, and one said
    /// again is heard again.
    pub fn hear(&mut self, answer: Answer) {
        let Answer {
            machine,
            heard,
            said,
        } = answer;
        let stood = match &said {
            None => Stood::Unanswered,
            Some(said) if said.is_empty() => Stood::Silent,
            Some(_) => Stood::Says,
        };
        self.stood.insert(machine, (heard, stood));
        for (id, used) in said.into_iter().flatten() {
            let Some(pair) = self.readings.get_mut(&id) else {
                let pair = Pair {
                    now: used,
                    before: None,
                    heard,
                };
                self.readings.insert(id, pair);
                continue;
            };
            pair.heard = heard;
            if used.at > pair.now.at {
                let before = std::mem::replace(&mut pair.now, used);
                let near = pair.now.at - before.at <= SPAN_MOST_MS;
                pair.before = Some(before).filter(|before| near && before.since == pair.now.since);
            }
        }
        let lately = |at: Instant| Self::lately(at, heard);
        self.readings.retain(|_, pair| lately(pair.heard));
    }

    /// Whether what was heard at `heard` is still a reading of `now`:
    /// the reader rests once no place shows one, and what it read
    /// before is not what is used now.
    fn lately(heard: Instant, now: Instant) -> bool {
        now.saturating_duration_since(heard) <= WANTED_FOR + PACE
    }

    /// What the session `id` uses, as a reading of `now` says it.
    #[must_use]
    pub fn used(&self, id: &str, now: Instant) -> Option<Use> {
        let pair = self.readings.get(id)?;
        Self::lately(pair.heard, now).then(|| pair.used())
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
        let stood = self.stood.get(node);
        let stood = stood.filter(|(heard, _)| Self::lately(*heard, now));
        match stood.map(|(_, stood)| *stood) {
            None if !here => Uses::Unread(Unread::Far),
            None | Some(Stood::Unanswered) => Uses::Unread(Unread::Unanswered),
            Some(Stood::Silent) if !(here && mac()) => Uses::Unread(Unread::Older),
            Some(Stood::Says | Stood::Silent) => Uses::Absent(Absent::Unscoped),
        }
    }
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
    loop {
        wanted.wait_until_wanted();
        let reply = sprout::asked(node, &json!("Sessions"), PATIENCE).ok();
        if !tell(Answer::of(reply.as_ref(), Instant::now())) {
            return;
        }
        std::thread::sleep(PACE);
    }
}

#[cfg(test)]
#[path = "uses_tests.rs"]
mod tests;
