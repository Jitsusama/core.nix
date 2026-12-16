//! What crossed the links of a spread realm while it was held: the
//! bytes each node says it sent over its links (`mycelium health`),
//! read as the hold begins and again as it ends.
//!
//! A link here is a pipe between two processes, so these are the bytes
//! a network between the machines would carry, counted by the nodes
//! themselves, and of what the person's node sent, how much it only
//! passed from one worker to another: what a link between the two
//! workers would take off the person's own line. A node says what it
//! sent whole, never by link, so where the workers link each other
//! too, what they sent the person's node is not told apart from what
//! they sent each other.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::process::Stdio;
use std::thread;
use std::time::Instant;

use serde::Deserialize;

use crate::bounds::Measure;
use crate::home::{Home, figure, mb, to_f64};

/// How many nodes are asked at once for what they sent.
const READERS: usize = 16;

/// How many kinds of frame a measure names, the most bytes first.
const KINDS_NAMED: usize = 4;

/// A count of what went, as `mycelium health` says one.
#[derive(Deserialize, Default)]
struct Count {
    /// How many bytes.
    #[serde(default)]
    bytes: u64,
}

/// What `mycelium health` says a node sent over its links.
#[derive(Deserialize, Default)]
struct Said {
    /// All of it.
    #[serde(default)]
    bytes: u64,
    /// Each kind of frame's share of it.
    #[serde(default)]
    kinds: BTreeMap<String, Count>,
    /// What of it was written on one worker and sent to another.
    #[serde(default, rename = "betweenWorkers")]
    between: Count,
}

/// The line `mycelium health` prints, read no further than what was
/// sent and whether the node answered.
#[derive(Deserialize)]
struct Health {
    /// What went over the node's links.
    #[serde(default)]
    sent: Said,
    /// Said, as false, only where the node did not answer and the
    /// line is made of what was last kept.
    #[serde(default)]
    kept: Option<bool>,
}

/// What a node, or several summed, sent over links since each began.
#[derive(Default, Clone)]
struct Sent {
    /// All of it, in bytes.
    whole: u64,
    /// What of it went from one worker to another, in bytes.
    between: u64,
    /// Each kind of frame's bytes.
    kinds: BTreeMap<String, u64>,
}

impl Sent {
    /// What the node in `home` says it sent, asked as a person asks.
    fn of(home: &Home, mycelium: &Path) -> io::Result<Self> {
        let ended = home
            .command(mycelium, &["health"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()?;
        if !ended.status.success() {
            return Err(io::Error::other(format!(
                "mycelium health failed: {}",
                String::from_utf8_lossy(&ended.stderr).trim()
            )));
        }
        let health: Health = serde_json::from_slice(&ended.stdout)?;
        if health.kept == Some(false) {
            return Err(io::Error::other("its node did not answer mycelium health"));
        }
        Ok(Self {
            whole: health.sent.bytes,
            between: health.sent.between.bytes,
            kinds: health
                .sent
                .kinds
                .into_iter()
                .map(|(kind, count)| (kind, count.bytes))
                .collect(),
        })
    }

    /// This with `other` added.
    fn and(mut self, other: &Self) -> Self {
        self.whole += other.whole;
        self.between += other.between;
        for (kind, bytes) in &other.kinds {
            *self.kinds.entry(kind.clone()).or_default() += bytes;
        }
        self
    }

    /// What went since `before` was read. A link that ended between
    /// the two reads counts anew from nothing, so what it sent before
    /// it ended is lost to this, never counted twice.
    fn since(&self, before: &Self) -> Self {
        Self {
            whole: self.whole.saturating_sub(before.whole),
            between: self.between.saturating_sub(before.between),
            kinds: self
                .kinds
                .iter()
                .map(|(kind, bytes)| {
                    let was = before.kinds.get(kind).copied().unwrap_or(0);
                    (kind.clone(), bytes.saturating_sub(was))
                })
                .collect(),
        }
    }

    /// The kinds most of it went as, each with its megabytes.
    fn kinds_said(&self) -> String {
        let mut kinds: Vec<(&String, &u64)> = self.kinds.iter().collect();
        kinds.sort_by_key(|(_, bytes)| std::cmp::Reverse(**bytes));
        kinds
            .iter()
            .take(KINDS_NAMED)
            .map(|(kind, bytes)| format!("{kind} {:.1} MB", mb(**bytes)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// One read of what every node of a spread realm sent.
pub struct Crossed {
    /// When it was read.
    at: Instant,
    /// What the person's node sent, or why that was not read.
    person: Result<Sent, String>,
    /// What the workers' nodes that answered sent, summed.
    workers: Sent,
    /// How many workers' nodes did not answer, and why the first
    /// did not.
    unread: (usize, Option<String>),
}

/// Reads what the person's node and each worker's sent over their
/// links, the workers [`READERS`] at once.
pub fn read(person: &Home, workers: &[&Home], mycelium: &Path) -> Crossed {
    let at = Instant::now();
    let each = workers.len().div_ceil(READERS).max(1);
    let read: Vec<io::Result<Sent>> = thread::scope(|scope| {
        let readers: Vec<_> = workers
            .chunks(each)
            .map(|some| {
                scope.spawn(move || {
                    some.iter()
                        .map(|home| Sent::of(home, mycelium))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        readers
            .into_iter()
            .flat_map(|reader| reader.join().expect("a read doesn't panic"))
            .collect()
    });
    let mut summed = Sent::default();
    let mut unread = (0, None);
    for one in read {
        match one {
            Ok(sent) => summed = summed.and(&sent),
            Err(why) => {
                unread.0 += 1;
                unread.1.get_or_insert_with(|| why.to_string());
            }
        }
    }
    Crossed {
        at,
        person: Sent::of(person, mycelium).map_err(|why| why.to_string()),
        workers: summed,
        unread,
    }
}

/// What crossed the links between the read `before` and the read
/// `after`, by the second: what the person's node sent and how much
/// of it was one worker's for another, what the workers sent, and
/// the two together: the person's own line's load where each worker
/// links the person's node alone, and mostly the workers' own lines'
/// where each links `beside` others too.
pub fn measures(before: &Crossed, after: &Crossed, machines: usize, beside: usize) -> Vec<Measure> {
    let seconds = after.at.duration_since(before.at).as_secs_f64().max(1.0);
    let up = after.workers.since(&before.workers);
    let failed = before.unread.0.max(after.unread.0);
    let mut why = after.unread.1.clone().or_else(|| before.unread.1.clone());
    let mut measures = Vec::new();
    let down = match (&before.person, &after.person) {
        (Ok(before), Ok(after)) => Some(after.since(before)),
        (Err(error), _) | (_, Err(error)) => {
            why = Some(error.clone());
            None
        }
    };
    if let Some(down) = &down {
        measures.push(
            Measure::said(
                "links",
                "the person's node sent over its links, a second",
                kilobytes(down.whole) / seconds,
                "kB/s",
            )
            .noted(format!("in {seconds:.0} s: {}", down.kinds_said())),
        );
        measures.push(Measure::said(
            "links",
            "of that, one worker's words passed on to another",
            share(down.between, down.whole),
            "%",
        ));
    }
    measures.push(
        Measure::said(
            "links",
            "the workers' nodes sent over their links, a second, all summed",
            kilobytes(up.whole) / seconds,
            "kB/s",
        )
        .noted(format!(
            "{} of {machines} read: {}",
            machines - failed,
            up.kinds_said()
        )),
    );
    if let Some(down) = &down {
        measures.push(
            Measure::said(
                "links",
                "over every link, both ways, a second",
                megabits(down.whole + up.whole) / seconds,
                "Mbit/s",
            )
            .noted(if beside == 0 {
                "what the person's own line carries where every worker is elsewhere"
            } else {
                "mostly between workers: the person's own line carries what its node \
                 sent and what the workers sent it, which no node says apart"
            }),
        );
    }
    let unread = usize::from(down.is_none()) + failed;
    let mut unread = Measure::said(
        "links",
        "nodes that did not say what they sent",
        to_f64(unread),
        "",
    );
    if let Some(why) = why {
        unread = unread.noted(format!("the last asked said: {why}"));
    }
    measures.push(unread);
    measures
}

/// `bytes` in whole kilobytes of a thousand, which a figure holds
/// exactly up to four terabytes.
fn kilobytes(bytes: u64) -> f64 {
    figure(bytes / 1000)
}

/// `bytes` in megabits of a million.
fn megabits(bytes: u64) -> f64 {
    mb(bytes) * 8.0
}

/// `part` of `whole`, in hundredths, each read in whole kilobytes,
/// and none of less than one.
fn share(part: u64, whole: u64) -> f64 {
    if whole < 1000 {
        return 0.0;
    }
    kilobytes(part) / kilobytes(whole) * 100.0
}
