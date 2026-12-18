//! What a machine's node of the realm itself takes of it: its share of
//! a processor, what it reads and writes, the memory it holds, what
//! its links carried and the disk its state takes. The node counts
//! itself once a minute and keeps the counts beside its socket
//! ([`crate::itself`]); each measure of the machine reads that one
//! small file and says what the counts come to, so every machine of
//! the realm reads what every other's node takes without asking each.
//!
//! The rates are of the last ten minutes the counts span, and none is
//! said while they span under a minute, so a node just started is
//! judged by nobody. A count its node couldn't read, or one that went
//! backwards, is left out, never said as nought. Counts their node
//! stopped keeping say nothing, and neither do counts dated ahead of
//! the clock that reads them; counts made before a clock was set back
//! are passed over, since no span can be made across the setting.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// How old a node's newest count may be, in seconds, before its counts
/// say nothing: three of its minutes, so one late count doesn't blank
/// what the machine says.
const SAYS_FOR: i64 = 180;

/// How many seconds of counts the rates are made of, at the most: the
/// ten minutes the bar is ruled over and half a minute more, so that
/// ten counts a minute apart are all of them inside it though each
/// was made a moment late.
const RATES_OVER: i64 = 630;

/// How few seconds of counts say a rate.
const RATES_FROM: i64 = 60;

/// How many seconds of counts the bytes of its links are summed over,
/// at the most: an hour, and the same half minute more.
const LINKS_OVER: i64 = 3_630;

/// The most bytes read of a node's counts: the sixty-one a node keeps
/// take under twenty kilobytes however large each count has grown.
const MOST_KEPT: u64 = 64 * 1024;

/// What a machine's node of the realm itself takes of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnNode {
    /// The second the node started.
    pub since: i64,
    /// How many seconds the rates were counted over, ten minutes or a
    /// little over at the most; under 60 says no rate.
    pub seconds: u64,
    /// Its share of one core over them, in whole thousandths: 0.197
    /// is 19.7% of one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processor: Option<f64>,
    /// The bytes a minute it read that reached storage: its own, and
    /// those of each process it started, from when that one ended and
    /// the node took its ending, as its kernel counts them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<u64>,
    /// The bytes a minute it wrote that reached storage, counted so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written: Option<u64>,
    /// The read calls it made a minute, counted so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_calls: Option<u64>,
    /// The bytes a minute those calls gave back, from storage, the
    /// page cache, a socket or a pipe alike, as the kernel counts them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_calls_bytes: Option<u64>,
    /// The bytes of memory resident for it, as last read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory: Option<u64>,
    /// The bytes its links sent in the last hour, or since it started,
    /// at the least: what a link sent in its last minute is lost
    /// where another with the same machine began inside that minute.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<u64>,
    /// The bytes its links received over the same time, at the least
    /// as `sent` is: every byte each took off its link, as its tally
    /// last kept it, so behind by a link's keep and the node's count
    /// as `sent` is. Left out while a link that was up in that time
    /// counted none of what it received, as one whose end was built
    /// before this does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received: Option<u64>,
    /// The bytes its state takes on disk, as last sized.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk: Option<u64>,
    /// The most sessions on its machine whose presence said busy at
    /// once over the seconds counted: none busy is a node at rest,
    /// and each one busy raises its bar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub busy_sessions: Option<u32>,
    /// The bar it is held to, raised already by the sessions busy,
    /// so no reader keeps a copy or works it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bar: Option<Bar>,
}

/// The most a node may take, over ten minutes, whatever runs on its
/// machine: a ruling of the crate's lead of 16 December 2026, and no
/// word of the person's. A node is held to it busy or not, since a
/// machine a person works at has sessions busy in every minute and a
/// bar for a node at rest alone would never hold its node.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bar {
    /// Its share of one core.
    pub processor: f64,
    /// The bytes a minute it reads that reach storage.
    pub read: u64,
    /// The bytes a minute it writes that reach storage.
    pub written: u64,
}

impl Bar {
    /// The bar as ruled for a node at rest: under 5% of one core,
    /// under 10 MB read and under 1 MB written a minute.
    pub const RULED: Self = Self {
        processor: 0.05,
        read: 10_000_000,
        written: 1_000_000,
    };

    /// The thousandths of one core a node at rest may take, what each
    /// busy session adds, and the most they come to: 5%, 1% and 15%.
    const CORE: (u32, u32, u32) = (50, 10, 150);

    /// The bytes written a minute each busy session adds, and the
    /// most a node may write however many are busy: 0.25 MB and 5 MB.
    const WRITTEN: (u64, u64) = (250_000, 5_000_000);

    /// The bar of a node on whose machine `busy` sessions were busy
    /// at once: [`Bar::RULED`], raised for each by 1% of one core and
    /// 0.25 MB written a minute, to 15% and 5 MB at the most. What it
    /// may read is raised by none.
    #[must_use]
    pub fn raised(busy: u32) -> Self {
        let (rest, each, most) = Self::CORE;
        let thousandths = rest.saturating_add(busy.saturating_mul(each)).min(most);
        let (more, written_most) = Self::WRITTEN;
        let written = (Self::RULED.written)
            .saturating_add(u64::from(busy).saturating_mul(more))
            .min(written_most);
        Self {
            processor: f64::from(thousandths) / 1000.0,
            read: Self::RULED.read,
            written,
        }
    }
}

/// What a node keeps of itself beside its socket, written whole each
/// minute.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counted {
    /// The second the node started.
    pub since: i64,
    /// The bytes of memory resident for it, as last read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory: Option<u64>,
    /// The bytes its state takes on disk, as last sized.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk: Option<u64>,
    /// Its counts, the oldest first, a minute apart.
    #[serde(default)]
    pub counts: Vec<Count>,
    /// What building each kind's records for its watches took in the
    /// minute before its newest count, by kind
    /// ([`crate::daemon::building`]); a kind nothing asked for in it
    /// is left out. It is the node's own to read beside its socket,
    /// and no measure says it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub builds: BTreeMap<String, Builds>,
    /// The same of the builds made for one watch alone, which are
    /// counted apart: they are the worker's socket's, where every ask
    /// is a build, so each kind's asks here are its builds.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub builds_unshared: BTreeMap<String, Builds>,
}

/// What building one kind's records took in a minute.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Builds {
    /// How often its records were asked for.
    pub asks: u64,
    /// How often they were built anew for an ask.
    pub made: u64,
    /// How long those builds took in all, in milliseconds.
    pub milliseconds: u64,
    /// How long its newest build rests it before it is built anew, in
    /// milliseconds, where that is longer than a second, which every
    /// kind rests ([`crate::daemon::building::Taken::rests_ms`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rests_ms: Option<u64>,
}

/// What a node had taken in all, at one moment, since it started: each
/// a count that only rises, but for the sessions busy then.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// The second it was counted.
    pub at: i64,
    /// The processor time it has taken, in nanoseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processor: Option<u64>,
    /// The bytes it has read that reached storage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<u64>,
    /// The bytes it has written that reached storage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written: Option<u64>,
    /// The read calls it has made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_calls: Option<u64>,
    /// The bytes those calls have given back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_calls_bytes: Option<u64>,
    /// The bytes its links have sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<u64>,
    /// The bytes its links have received; none while a link that is
    /// up counts none of what it receives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received: Option<u64>,
    /// The sessions on its machine whose presence said busy then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub busy_sessions: Option<u32>,
}

impl Counted {
    /// Where the node of `realm` keeps its counts: beside `reached`,
    /// the record of what its machine reaches, which lies beside its
    /// socket.
    #[must_use]
    pub fn beside(reached: &Path, realm: &str) -> PathBuf {
        reached.with_file_name(format!("{realm}.node.json"))
    }

    /// What these counts come to as of `now`, or none where they hold
    /// no count or their newest is further than [`SAYS_FOR`] from
    /// `now`, behind it or ahead.
    #[must_use]
    pub fn said(&self, now: i64) -> Option<OwnNode> {
        let newest = self.counts.last()?;
        if now.saturating_sub(newest.at).saturating_abs() > SAYS_FOR {
            return None;
        }
        // The counts that lead to the newest, each later than the one
        // before it: a clock set back begins them again.
        let set_back = |pair: &[Count]| matches!(pair, [older, newer] if newer.at <= older.at);
        let rising = (self.counts.windows(2).rposition(set_back)).map_or(0, |at| at + 1);
        let counts = self.counts.get(rising..).unwrap_or_default();
        let from = |seconds: i64| {
            let oldest = newest.at.saturating_sub(seconds);
            counts.iter().find(|count| count.at >= oldest)
        };
        let (rates, links) = (from(RATES_OVER)?, from(LINKS_OVER)?);
        let seconds = newest.at.saturating_sub(rates.at);
        // What rose between two counts, where both read it and the
        // older is an earlier moment.
        let rose = |older: &Count, of: fn(&Count) -> Option<u64>| {
            (older.at < newest.at)
                .then(|| of(newest)?.checked_sub(of(older)?))
                .flatten()
        };
        let a_minute = |of: fn(&Count) -> Option<u64>| {
            let span = u64::try_from(seconds)
                .ok()
                .filter(|_| seconds >= RATES_FROM)?;
            let rose = u128::from(rose(rates, of)?);
            u64::try_from(rose * 60 / u128::from(span)).ok()
        };
        let processor = a_minute(|count| count.processor).map(|nanoseconds| {
            // A minute's nanoseconds over a minute's, in the whole
            // thousandths of a core it comes to, the part of one left
            // off: so a share said under the bar is under it.
            let thousandths = u32::try_from(nanoseconds / 60_000_000).unwrap_or(u32::MAX);
            f64::from(thousandths) / 1000.0
        });
        let busy = (counts.iter())
            .filter(|count| count.at >= rates.at)
            .filter_map(|count| count.busy_sessions)
            .max();
        // A count that says none received was made while a link that
        // counts none was up, so a sum across it would say too little.
        let all_received = (counts.iter())
            .filter(|count| count.at >= links.at)
            .all(|count| count.received.is_some());
        Some(OwnNode {
            since: self.since,
            seconds: u64::try_from(seconds).unwrap_or(0),
            processor,
            read: a_minute(|count| count.read),
            written: a_minute(|count| count.written),
            read_calls: a_minute(|count| count.read_calls),
            read_calls_bytes: a_minute(|count| count.read_calls_bytes),
            memory: self.memory,
            sent: rose(links, |count| count.sent),
            received: rose(links, |count| count.received).filter(|_| all_received),
            disk: self.disk,
            busy_sessions: busy,
            bar: Some(Bar::raised(busy.unwrap_or(0))),
        })
    }

    /// Keeps these counts in `record`, whole, so a reader never sees
    /// half of them.
    ///
    /// # Errors
    ///
    /// Fails where the file can't be written beside the socket.
    pub fn keep(&self, record: &Path) -> std::io::Result<()> {
        let staged = record.with_extension("json.new");
        std::fs::write(&staged, serde_json::to_vec(self)?)?;
        std::fs::rename(&staged, record)
    }
}

/// What the node of `realm` whose counts lie beside `reached` takes,
/// as of `now`: none where it keeps none there, or none read as its
/// counts, or stopped keeping them. Boxed, as a machine's record
/// holds it: few of the records a program holds say one.
pub(super) fn read(reached: &Path, realm: &str, now: i64) -> Option<Box<OwnNode>> {
    let kept = Counted::beside(reached, realm);
    let kept = crate::plain_file::read_within(&kept, MOST_KEPT).ok()??;
    let counted = serde_json::from_slice::<Counted>(&kept).ok()?;
    counted.said(now).map(Box::new)
}

/// What another node said its machine's node takes, or none where the
/// word is in no shape known here, a share of a core that is no
/// share among them: so a newer node's word costs its record only
/// this, never the whole machine. A key this build doesn't know is
/// passed over.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<OwnNode>>, D::Error> {
    let said = crate::heard::misread::word("node", said)?;
    let heard = crate::heard::misread::mapped::<Box<OwnNode>>("node", said);
    let shares = |share: f64| share.is_finite() && share >= 0.0;
    let known = |node: &OwnNode| {
        node.processor.is_none_or(shares) && node.bar.is_none_or(|bar| shares(bar.processor))
    };
    match heard {
        Some(node) if !known(&node) => {
            crate::heard::misread::note("node");
            Ok(None)
        }
        heard => Ok(heard),
    }
}
