//! What crossed the links of a spread realm while it was held: the
//! bytes each node says it sent over its links (`mycelium health`),
//! read as the hold begins and again as it ends.
//!
//! A link here is a pipe between two processes, so these are the bytes
//! a network between the machines would carry, counted by the nodes
//! themselves, and of what the person's node sent, how much it only
//! passed from one worker to another: what a link between the two
//! workers would take off the person's own line. A node says each
//! link's bytes by the machine at its other end too, so what a worker
//! sent the person's node is read apart from what it sent the workers
//! it links itself. A link says nothing until it has kept its first
//! tally, so one silent at the first read is counted from its
//! beginning, not the hold's, and how many were is said.
//!
//! Read with them, from each worker's node's log: how many of its
//! links ended or failed, so a link between two workers that went
//! while the realm was held is counted on the part it went on, one a
//! newer link with the same machine took over counted apart, and
//! apart again one the far end took over as a pair's first dials
//! crossed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Stdio;
use std::thread;
use std::time::Instant;

use serde::Deserialize;

use crate::bounds::Measure;
use crate::home::{Home, MACHINE, figure, mb, to_f64};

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

/// One link of a node, as `mycelium health` says it.
#[derive(Deserialize)]
struct Link {
    /// The machine at its other end.
    machine: String,
    /// Whether it stands: `up` where it does.
    #[serde(default)]
    state: String,
    /// What it has sent since it began: said only while it is up and
    /// has kept a tally.
    #[serde(default)]
    sent: Option<Count>,
}

/// The line `mycelium health` prints, read no further than what was
/// sent and whether the node answered.
#[derive(Deserialize)]
struct Health {
    /// What went over the node's links.
    #[serde(default)]
    sent: Said,
    /// Each link the node has.
    #[serde(default)]
    links: Vec<Link>,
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
    /// What of it went over a link to the person's node, in bytes:
    /// none of what the person's node itself sent.
    home: u64,
    /// How many links that stood had said nothing of what they sent.
    silent: usize,
    /// How many other workers a link stood with: of one node, never
    /// summed.
    beside: usize,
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
            home: health
                .links
                .iter()
                .filter(|link| link.machine == MACHINE)
                .filter_map(|link| link.sent.as_ref())
                .map(|sent| sent.bytes)
                .sum(),
            silent: health
                .links
                .iter()
                .filter(|link| link.state == "up" && link.sent.is_none())
                .count(),
            beside: health
                .links
                .iter()
                .filter(|link| link.state == "up" && link.machine != MACHINE)
                .map(|link| link.machine.as_str())
                .collect::<BTreeSet<_>>()
                .len(),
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
        self.home += other.home;
        self.silent += other.silent;
        for (kind, bytes) in &other.kinds {
            *self.kinds.entry(kind.clone()).or_default() += bytes;
        }
        self
    }

    /// What went since `before` was read. A link that ended between
    /// the two reads counts anew from nothing, so what it sent before
    /// it ended is lost to this, never counted twice; one silent at
    /// `before` is counted from its beginning.
    fn since(&self, before: &Self) -> Self {
        Self {
            whole: self.whole.saturating_sub(before.whole),
            between: self.between.saturating_sub(before.between),
            home: self.home.saturating_sub(before.home),
            silent: before.silent,
            beside: self.beside,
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
    /// What the person's node sent, or why that was not read: none
    /// where it runs on another part's machine.
    person: Option<Result<Sent, String>>,
    /// What the workers' nodes that answered sent, summed.
    workers: Sent,
    /// How many workers' nodes did not answer, and why the first
    /// did not.
    unread: (usize, Option<String>),
    /// The fewest other workers any worker's node that answered had
    /// a link standing with.
    beside: Option<usize>,
    /// How many links the workers' nodes' logs say went since each
    /// began, by how each went.
    gone: Gone,
    /// How many workers' nodes were asked: those that run here.
    asked: usize,
}

/// Whether `line` of a node's log says a link ended or failed.
pub fn link_gone(line: &str) -> bool {
    line.starts_with("the link over ") && (line.ends_with(" ended") || line.contains(" failed: "))
}

/// Whether `line` of a node's log says a newer link with a machine
/// took over the one it held with it.
pub fn taken_over(line: &str) -> bool {
    line.contains(" failed: a newer link with ") && line.ends_with(" took over")
}

/// How many links a node's log says went, by how each went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Gone {
    /// Those that ended or failed with none taking their place.
    lost: usize,
    /// Those the node says a newer link with the same machine took
    /// over.
    taken: usize,
    /// Those the far end took over as a pair's first dials crossed.
    crossed: usize,
}

impl Gone {
    /// These and `other`'s, summed.
    const fn and(self, other: Self) -> Self {
        Self {
            lost: self.lost + other.lost,
            taken: self.taken + other.taken,
            crossed: self.crossed + other.crossed,
        }
    }

    /// What went since `before` was read of the same logs.
    const fn since(self, before: Self) -> Self {
        Self {
            lost: self.lost.saturating_sub(before.lost),
            taken: self.taken.saturating_sub(before.taken),
            crossed: self.crossed.saturating_sub(before.crossed),
        }
    }
}

/// The machine whose node, by the process carrying this node's link
/// to it, says a newer link with this machine took that link over:
/// the far end's word, which this node's own line of the link's end
/// does not repeat.
fn far_took_over(line: &str) -> Option<&str> {
    let (machine, said) = (line.strip_prefix("link to ")?).split_once(": mycelium: ")?;
    (said.starts_with("a newer link with ") && said.ends_with(" took over")).then_some(machine)
}

/// The machine `line` of a node's log says a link ended or failed
/// with: the last word of the way it names.
fn gone_with(line: &str) -> Option<&str> {
    let way = line.strip_prefix("the link over ")?;
    let way =
        (way.strip_suffix(" ended")).or_else(|| way.split_once(" failed: ").map(|(way, _)| way))?;
    way.split(' ').next_back()
}

/// How many links the lines of a node's log say went, by how each
/// went. Two workers given each other as lines may both dial as they
/// start, and each dial let in ends the other's: the far end says a
/// newer link took over, and this node's own line says only that the
/// link ended or its pipe broke. The pair then dials anew, which the
/// link's holder keeps as what a start together costs, so such an
/// end is counted apart, once a machine: a pair whose dials cross
/// again has no such leave and is counted as lost.
fn gone_of(log: &str) -> Gone {
    let mut gone = Gone::default();
    let mut told: BTreeSet<&str> = BTreeSet::new();
    let mut crossed: BTreeSet<&str> = BTreeSet::new();
    for line in log.lines() {
        if let Some(machine) = far_took_over(line) {
            told.insert(machine);
            continue;
        }
        if !link_gone(line) {
            continue;
        }
        let far = gone_with(line).is_some_and(|machine| told.remove(machine));
        if taken_over(line) {
            gone.taken += 1;
        } else if far && gone_with(line).is_some_and(|machine| crossed.insert(machine)) {
            gone.crossed += 1;
        } else {
            gone.lost += 1;
        }
    }
    gone
}

/// How many links the node's log at `log` says went, by how each
/// went.
pub fn gone_in(log: &Path) -> Gone {
    // A node that wrote no log said no link ended.
    gone_of(&fs::read_to_string(log).unwrap_or_default())
}

impl Crossed {
    /// The fewest other workers any worker's node here has a link
    /// standing with: none where one did not answer.
    pub fn fewest_beside(&self) -> Option<usize> {
        self.beside.filter(|_| self.unread.0 == 0)
    }
}

/// Reads what the person's node, where it runs here, and each
/// worker's sent over their links, the workers [`READERS`] at once.
pub fn read(person: Option<&Home>, workers: &[&Home], mycelium: &Path) -> Crossed {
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
    let mut beside: Option<usize> = None;
    for one in read {
        match one {
            Ok(sent) => {
                beside = Some(beside.map_or(sent.beside, |fewest| fewest.min(sent.beside)));
                summed = summed.and(&sent);
            }
            Err(why) => {
                unread.0 += 1;
                unread.1.get_or_insert_with(|| why.to_string());
            }
        }
    }
    Crossed {
        at,
        person: person.map(|home| Sent::of(home, mycelium).map_err(|why| why.to_string())),
        workers: summed,
        unread,
        beside,
        gone: (workers.iter().map(|home| gone_in(&home.log()))).fold(Gone::default(), Gone::and),
        asked: workers.len(),
    }
}

/// How many of the workers' links here went between the read
/// `before` and the read `after`: those that ended or failed with
/// none taking their place, which should be none, those a newer
/// link with the same machine took over, and those the far end took
/// over as a pair's first dials crossed.
fn gone(before: &Crossed, after: &Crossed) -> [Measure; 3] {
    let went = after.gone.since(before.gone);
    let lost = Measure::said(
        "links",
        "workers' links here that ended or failed while held",
        to_f64(went.lost),
        "",
    )
    .within(
        0.0,
        "a link between two workers that ends leaves their cells to the person's \
         own line until another is dialled",
    );
    let taken = Measure::said(
        "links",
        "workers' links here a newer link took over while held",
        to_f64(went.taken),
        "",
    )
    .noted(
        "two workers that dialled each other, the later dial taking the earlier's \
         place: the pair is linked throughout",
    );
    let crossed = Measure::said(
        "links",
        "workers' links here the far end took over while held, first dials crossing",
        to_f64(went.crossed),
        "",
    )
    .noted(
        "two workers whose first dials crossed, each ending the other's: the pair \
         has no link until one dials anew, which a start together costs; a pair \
         that crosses again is counted as ended",
    );
    [lost, taken, crossed]
}

/// What crossed the links between the read `before` and the read
/// `after`, by the second: what the person's node sent and how much
/// of it was one worker's for another, what the workers sent, what
/// the person's own line carried both ways (what its node sent and
/// what each worker sent over its link to it), and, where the workers
/// sent each other anything, that apart; and how many of the workers'
/// links ended or failed between the two. Of a realm of `machines`
/// workers of which only some run here, the person's line is said in
/// its halves, the workers' on each part's own table.
pub fn measures(before: &Crossed, after: &Crossed, machines: usize) -> Vec<Measure> {
    let seconds = after.at.duration_since(before.at).as_secs_f64().max(1.0);
    let up = after.workers.since(&before.workers);
    let failed = before.unread.0.max(after.unread.0);
    let mut why = after.unread.1.clone().or_else(|| before.unread.1.clone());
    let mut measures = Vec::new();
    let down = match (&before.person, &after.person) {
        (Some(Ok(before)), Some(Ok(after))) => Some(after.since(before)),
        (Some(Err(error)), _) | (_, Some(Err(error))) => {
            why = Some(error.clone());
            None
        }
        _ => None,
    };
    let unasked = before.person.is_none() || after.person.is_none();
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
            "{} of {} here read: {}",
            after.asked.saturating_sub(failed),
            after.asked,
            up.kinds_said()
        )),
    );
    let whole = after.asked >= machines;
    measures.extend(own_line(down.as_ref(), whole, &up, seconds));
    measures.extend(gone(before, after));
    let between = up.whole.saturating_sub(up.home);
    if between > 0 {
        measures.push(
            Measure::said(
                "links",
                "the workers sent each other, a second, all summed",
                kilobytes(between) / seconds,
                "kB/s",
            )
            .noted("over the links between workers: none of it on the person's line"),
        );
    }
    let silent = up.silent + down.as_ref().map_or(0, |down| down.silent);
    measures.push(
        Measure::said(
            "links",
            "links that had said nothing of what they sent as the hold began",
            to_f64(silent),
            "",
        )
        .noted(
            "each is counted from its own beginning, so over a short hold the lines \
             above say too much",
        ),
    );
    let unread = usize::from(down.is_none() && !unasked) + failed;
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

/// What the person's own line carried in `seconds`: both ways, of a
/// `whole` realm whose every worker is here, where what its node
/// sent `down` was read; and of one part, the half this part's
/// workers sent `up` it.
fn own_line(down: Option<&Sent>, whole: bool, up: &Sent, seconds: f64) -> Option<Measure> {
    if !whole {
        let half = Measure::said(
            "links",
            "this part's workers sent the person's node, a second",
            kilobytes(up.home) / seconds,
            "kB/s",
        );
        return Some(half.noted(
            "the person's own line carried what its node sent and this of every \
             part: the reader's to add",
        ));
    }
    let both = Measure::said(
        "links",
        "the person's own line carried, both ways, a second",
        kilobytes(down?.whole + up.home) / seconds,
        "kB/s",
    );
    Some(both.noted(
        "what its node sent and what each worker sent over its link to it, \
         were every worker elsewhere",
    ))
}

/// `bytes` in whole kilobytes of a thousand, which a figure holds
/// exactly up to four terabytes.
fn kilobytes(bytes: u64) -> f64 {
    figure(bytes / 1000)
}

/// `part` of `whole`, in hundredths, each read in whole kilobytes,
/// and none of less than one.
fn share(part: u64, whole: u64) -> f64 {
    if whole < 1000 {
        return 0.0;
    }
    kilobytes(part) / kilobytes(whole) * 100.0
}
