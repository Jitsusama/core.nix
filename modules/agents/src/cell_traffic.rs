//! What a cell's session carried over its machine's network, as its
//! machine's node says the firewall there counted it (`traffic` and
//! `traffic_unsaid` on a session's `uses`, mycelium's the-socket.md),
//! and what the Traffic row of its page and that row's drawer say of
//! it.
//!
//! The counts are whole bytes that run from a `since` of their own,
//! the session's first packet the firewall counted, and never from
//! when its hold began. The row says what crossed the machine's edge,
//! sent then received, and since when. What stayed on the machine, as
//! its model calls through a relay there do, is said in the drawer
//! alone, as one figure, with a day at the rate so far once an hour
//! has been counted: less would say a burst as a day.
//!
//! The one rule of a cell's figures holds here too. The unread mark
//! stands only where a figure exists that can't be said: counts in a
//! shape that isn't read, a writer that stopped, a node from before
//! the figure. Words stand where none exists: a machine whose firewall
//! counts nothing, a session its firewall holds no count of. That is
//! one that had carried nothing yet and, as much, one whose counts a
//! firewall reload took away until its next packet, which the node's
//! one word doesn't tell apart: so the words say that nothing is
//! counted, never that nothing was carried. A count that is nought in
//! what the node says is a true nought, and is said.

use serde_json::{Value, json};

use crate::clock;
use crate::row::Words;
use crate::spoken::Spoken;

/// How long a session's traffic must have been counted before it is
/// said as a day's, in milliseconds.
const COUNTED_LEAST_MS: i64 = 60 * 60 * 1000;

/// A day, which the rate is said by, in milliseconds.
const DAY_MS: u128 = 24 * 60 * 60 * 1000;

/// What a node's reading says of its session's traffic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Traffic {
    /// What its machine's firewall counted.
    Counted(Counted),
    /// Why the node says no count, in the one word it says.
    Unsaid(Unsaid),
    /// The node says neither a count nor why, as one from before the
    /// figure does.
    Older,
    /// The node says a count, or why it says none, in a shape this
    /// doesn't know.
    Misread,
}

/// A firewall's counts of one session's traffic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counted {
    /// When the counts began, in milliseconds since 1970.
    pub since: i64,
    /// When the node read them, by its own clock, in milliseconds.
    pub read: i64,
    /// Bytes sent and received on links that leave the machine.
    pub sent: u64,
    pub received: u64,
    /// Bytes sent and received on links that never leave it, together.
    pub here: u64,
}

/// Why a node says no count of a session's traffic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unsaid {
    /// Its machine writes no counts, as one whose firewall counts none.
    Uncounted,
    /// Its machine's counts are in no shape its node knows.
    Unread,
    /// Its machine stopped writing its counts.
    Stale,
    /// The counts its machine last wrote hold none of it: it had
    /// carried nothing, or nothing since they were made afresh.
    Unseen,
}

impl Traffic {
    /// What `uses`, a node's reading of a session made at `read`, says
    /// of its traffic. A count in a shape this doesn't know costs the
    /// reading this one figure and not the rest.
    #[must_use]
    pub fn of(uses: &Value, read: i64) -> Self {
        let said = |key: &str| uses.get(key).filter(|said| !said.is_null());
        match (said("traffic"), said("traffic_unsaid")) {
            (Some(counted), _) => Counted::of(counted, read).map_or(Self::Misread, Self::Counted),
            (None, Some(why)) => Unsaid::of(why).map_or(Self::Misread, Self::Unsaid),
            (None, None) => Self::Older,
        }
    }
}

impl Counted {
    /// The counts `traffic` holds, as a node says them, read at `read`;
    /// none where one of them is no whole count or `since` is no time
    /// in text, which a bare number would be read as milliseconds for.
    fn of(traffic: &Value, read: i64) -> Option<Self> {
        let count = |key: &str| traffic.get(key)?.as_u64();
        let since = traffic["since"].as_str().map(Value::from);
        Some(Self {
            since: since.and_then(|since| clock::ms_of(&since))?,
            read,
            sent: count("sent")?,
            received: count("received")?,
            here: count("sent_here")?.saturating_add(count("received_here")?),
        })
    }

    /// What a day at the rate so far would carry, sent then received
    /// on links that leave the machine; none until an hour is counted,
    /// by the clock of the node that said both times.
    fn a_day(&self) -> Option<(u64, u64)> {
        let counted = self.read.checked_sub(self.since)?;
        let span = u128::try_from(counted).ok()?;
        let rate = |bytes: u64| {
            let a_day = u128::from(bytes) * DAY_MS / span;
            u64::try_from(a_day).unwrap_or(u64::MAX)
        };
        (counted >= COUNTED_LEAST_MS).then(|| (rate(self.sent), rate(self.received)))
    }
}

impl Unsaid {
    /// The cause the node's one word names; none for a word this
    /// doesn't know.
    fn of(why: &Value) -> Option<Self> {
        match why.as_str()? {
            "uncounted" => Some(Self::Uncounted),
            "unread" => Some(Self::Unread),
            "stale" => Some(Self::Stale),
            "unseen" => Some(Self::Unseen),
            _ => None,
        }
    }
}

/// What a cell's Traffic row says, in words.
#[derive(Debug, Clone, PartialEq)]
pub enum Worded {
    /// Its counts: what its side says, sent then received, when they
    /// began, said after them, and what its drawer says of them.
    Counted {
        side: Vec<String>,
        since: i64,
        facts: Vec<Value>,
    },
    /// No figure exists: the words that say so, then why.
    Words(String, String),
    /// A figure exists and isn't said, which waits on what this says.
    Waits(String),
}

/// What stands until a cell's traffic is worded: a wait with no cause,
/// which no page may say (`contract::marks_caused`).
impl Default for Worded {
    fn default() -> Self {
        Self::Waits(String::new())
    }
}

impl Worded {
    /// No figure, said in the word `said` of `agents:footprint`, for
    /// the cause its word `why` says.
    fn words(words: &Words, said: &str, why: &str) -> Self {
        let word = |key: &str| words.footprint.word(key).to_owned();
        Self::Words(word(said), word(why))
    }

    /// Of a cell nothing counts apart: one a pi host runs, one no hold
    /// keeps, one whose hold runs in no scope of its own.
    #[must_use]
    pub fn apart(words: &Words) -> Self {
        Self::words(words, "notCounted", "trafficOfCell")
    }

    /// Of a cell that has ended, which its node says nothing of.
    #[must_use]
    pub fn ended(words: &Words) -> Self {
        Self::words(words, "notCounted", "trafficEnded")
    }

    /// What a reading's `traffic` says, in words.
    #[must_use]
    pub fn of(words: &Words, traffic: &Traffic) -> Self {
        let waits = |why: &str| Self::Waits(words.footprint.word(why).to_owned());
        match traffic {
            Traffic::Counted(counted) => Self::counted(words, counted),
            Traffic::Unsaid(Unsaid::Uncounted) => {
                Self::words(words, "notCounted", "trafficCellUncounted")
            }
            Traffic::Unsaid(Unsaid::Unseen) => {
                Self::words(words, "noneCounted", "trafficCellUnseen")
            }
            Traffic::Unsaid(Unsaid::Unread) => waits("trafficCellUnread"),
            Traffic::Unsaid(Unsaid::Stale) => waits("trafficCellStale"),
            Traffic::Older => waits("figureOlder"),
            Traffic::Misread => waits("usesMisread"),
        }
    }

    /// Counts in words: the two that crossed the machine's edge on the
    /// row, and each of them, what stayed, since when and a day at the
    /// rate so far in its drawer. What stayed is said with what it
    /// mostly is only where something did: nought is mostly nothing.
    fn counted(words: &Words, counted: &Counted) -> Self {
        let (spoken, footprint) = (&words.places, &words.footprint);
        let size = |key: &str, bytes: u64| footprint.fill(key, &[("size", &spoken.bytes(bytes))]);
        let edge =
            |sent: u64, received: u64| vec![size("trafficOut", sent), size("trafficIn", received)];
        let name = |id: &str| words.names.word(&format!("footprint:{id}")).to_owned();
        let fact = |id: &str, said: String| json!({"name": name(id), "said": said});
        let since = json!({
            "name": name("since"), "said": "{time}", "at": counted.since, "as": "moment",
        });
        let a_day = counted
            .a_day()
            .map(|(sent, received)| fact("traffic-a-day", Spoken::dotted(&edge(sent, received))));
        let here = match counted.here {
            0 => spoken.bytes(0),
            here => size("trafficHere", here),
        };
        let facts = [
            fact("traffic-sent", spoken.bytes(counted.sent)),
            fact("traffic-received", spoken.bytes(counted.received)),
            fact("traffic-here", here),
            since,
        ];
        Self::Counted {
            side: edge(counted.sent, counted.received),
            since: counted.since,
            facts: facts.into_iter().chain(a_day).collect(),
        }
    }
}

#[cfg(test)]
#[path = "cell_traffic_tests.rs"]
mod tests;
