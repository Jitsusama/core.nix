//! Landed's records kept apart by who landed them, so a making makes
//! again only the landings of those whose sayings moved.
//!
//! Every record was made again whenever one landing came or left its
//! day. Joel's laptop held about six thousand sayings of landings on
//! 18 December 2026, between one and nine of Landed's records moved in
//! each of twelve minutes counted there, and making them was a fifth
//! of the daemon's samples in a profile there the same day. Five
//! thousand landings of four hundred landers took 140 ms to make from
//! nothing here, and 8 ms kept apart as one more came
//! (`cargo test --release`, 2026-12-18).
//!
//! - A landing's record reads only what its lander's own sayings say
//!   of it, and what every record reads alike (`From`). Sayings fold
//!   into one row, or leave one out, only by a key or a fold that
//!   opens with who landed them (`Lander::by`) and a space. So the
//!   sayings are parted by that name as far as its first space, which
//!   any two that share a key or a fold share, and each part is made
//!   as all of them were, by the same functions.
//! - A part is made again once a saying of its own moved, a time one
//!   of them waits for came, or what he read of one of its landings
//!   moved. What every record reads alike is the caller's to weigh: it
//!   starts from nothing when any of that moved.
//! - The parts are put together in the order one making gave: by time,
//!   newest first, and of two that landed at one time the one whose
//!   first saying was heard first (`Lay`).
//! - Each record is shared by count, so putting them together copies
//!   none, and one that stands is the same record to whoever holds the
//!   last set.
//! - What the rows hold off To Try is journalled as the parts are put
//!   together, of them all.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use daemon_serve::watch::Held;
use serde_json::Value;

use super::{Reading, carried_by, days, drawn, held_for_switch, held_off_said, kept_quiet, turns};
use crate::carried::{Carried, Lacks};
use crate::feedback;
use crate::row::Words;
use crate::seen::Seen;
use crate::session::Session;
use crate::talks::Talk;

/// All a making of Landed's records reads.
pub struct From<'a> {
    /// The node's landing records.
    pub landings: &'a Held,
    /// The landings seen in a presence and kept (seen.rs).
    pub seen: &'a Seen,
    /// Each session running or parked, by its record's key, in the
    /// node's order.
    pub live: &'a [(&'a str, Session<'a>)],
    pub read: &'a Reading,
    pub carried: &'a Carried,
    pub words: &'a Words,
    /// What a machine is said as, by its name (called.rs).
    pub called: &'a dyn Fn(&str) -> String,
    /// Each quest's title by its id.
    pub titles: &'a HashMap<&'a str, &'a str>,
    /// The lines kept of Joel's words on landings (feedback.rs), and
    /// the talks they were sent as, by id.
    pub fed_back: &'a [Value],
    pub talks: &'a HashMap<String, Talk>,
    /// The wall's milliseconds.
    pub now: i64,
}

/// Where a saying of a landing lies among all Landed is made from, in
/// the order they are heard: the node's by their keys, then those seen
/// by theirs, then each live session's in the order it says them, the
/// sessions by their records' keys. A landing's record stands where
/// the saying that first listed it lies, among those of its time.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Lay {
    Node(String),
    Seen(String),
    Live(String, usize),
}

/// The sayings of one part, in the order they are heard.
#[derive(Default)]
struct Part<'a> {
    node: Vec<(&'a str, &'a Value)>,
    seen: Vec<(&'a str, &'a Value)>,
    live: Vec<(&'a str, Session<'a>)>,
}

impl<'a> Part<'a> {
    /// Every saying heard of a landing, in the order `made` hears them.
    fn said(&self) -> impl Iterator<Item = (Lay, &'a Value)> + '_ {
        let node = self.node.iter();
        let node = node.map(|(key, one)| (Lay::Node((*key).to_owned()), *one));
        let seen = self.seen.iter();
        let seen = seen.map(|(key, one)| (Lay::Seen((*key).to_owned()), *one));
        let live = self.live.iter().flat_map(|(key, session)| {
            let said = carried_by(*session).iter().enumerate();
            said.map(|(at, one)| (Lay::Live((*key).to_owned(), at), one))
        });
        node.chain(seen).chain(live)
    }
}

/// What a field of a saying says, as text (`super::text`), borrowed
/// where it is text already.
fn said<'a>(one: &'a Value, field: &str) -> Cow<'a, str> {
    match &one[field] {
        Value::String(said) => Cow::Borrowed(said),
        Value::Null => Cow::Borrowed(""),
        other => Cow::Owned(other.to_string()),
    }
}

/// The part a saying kept of a landing is made in: who landed it, its
/// session's id, else its address (`Lander::by`), as far as the first
/// space.
fn part_kept(one: &Value) -> Cow<'_, str> {
    let id = said(one, "session");
    let by = if id.is_empty() {
        said(one, "address")
    } else {
        id
    };
    match by {
        Cow::Borrowed(by) => Cow::Borrowed(part_of(by)),
        Cow::Owned(by) => Cow::Owned(part_of(&by).to_owned()),
    }
}

/// The part a live session's landings are made in, as [`part_kept`]
/// names the part of one kept of it.
fn part_live(session: Session<'_>) -> &str {
    part_of(if session.id().is_empty() {
        session.address()
    } else {
        session.id()
    })
}

/// A lander's name as far as its first space.
fn part_of(by: &str) -> &str {
    by.split(' ').next().unwrap_or("")
}

/// The sayings parted by who landed them.
fn parted<'a>(from: &From<'a>) -> HashMap<Cow<'a, str>, Part<'a>> {
    let mut parts: HashMap<Cow<'a, str>, Part<'a>> = HashMap::new();
    for (key, one) in from.landings.records() {
        parts
            .entry(part_kept(one))
            .or_default()
            .node
            .push((key, one));
    }
    for (key, one) in from.seen.keyed() {
        parts
            .entry(part_kept(one))
            .or_default()
            .seen
            .push((key, one));
    }
    for (key, session) in from.live {
        let part = parts.entry(Cow::Borrowed(part_live(*session)));
        part.or_default().live.push((key, *session));
    }
    parts
}

/// What of a live session a landing reads: its record's key, and its
/// address, title, id and landings (`Lander::of`).
#[derive(PartialEq)]
struct Live {
    key: String,
    address: String,
    title: String,
    id: String,
    landings: Vec<Value>,
}

impl Live {
    fn of(key: &str, session: Session<'_>) -> Self {
        Self {
            key: key.to_owned(),
            address: session.address().to_owned(),
            title: session.named().0,
            id: session.id().to_owned(),
            landings: carried_by(session).to_vec(),
        }
    }

    /// Whether `session`, under `key`, reads as this did.
    fn reads(&self, key: &str, session: Session<'_>) -> bool {
        self.key == key
            && self.address == session.address()
            && self.id == session.id()
            && self.landings == carried_by(session)
            && self.title == session.named().0
    }
}

/// When Joel read a landing, as what he read keeps it (`Reading`):
/// never, before when was kept, or at a time.
#[derive(Clone, Copy, PartialEq)]
enum Read {
    Never,
    Before,
    At(i64),
}

impl Read {
    fn of(read: &Reading, key: &str) -> Self {
        match read.at.get(key) {
            None => Self::Never,
            Some(None) => Self::Before,
            Some(Some(at)) => Self::At(*at),
        }
    }
}

/// One landing as served: its record, its `try` record where it has
/// one, and its drawer.
struct Piece {
    /// Its record's order, and where the saying that first listed it
    /// lies: what the records are ordered by.
    order: Option<i64>,
    lay: Lay,
    /// The landing's own key, with when he read it and when its
    /// session withdrew it as its record was made.
    key: String,
    read: Read,
    withdrawn: Option<i64>,
    landed: Arc<Value>,
    tries: Option<Arc<Value>>,
    drawer: Arc<Value>,
}

/// One part as last made, with what it was made from.
struct Made {
    /// The node's landings in it, each by its key with how the node's
    /// count stood as it last moved.
    node: Vec<(String, Option<u64>)>,
    seen: Vec<(String, Value)>,
    live: Vec<Live>,
    /// When it was made, and the first time after it at which one of
    /// its landings reads otherwise by the clock alone (`turns`).
    at: i64,
    turn: Option<i64>,
    pieces: Vec<Piece>,
    held: Vec<String>,
    days: BTreeMap<String, u64>,
    past: BTreeMap<String, u64>,
    /// What it holds off To Try, as `held_for_switch` and
    /// `kept_quiet` count it.
    quiet: usize,
    untold: usize,
    lacking: BTreeMap<String, Lacks>,
}

/// Which of what the parts are held against moved since the last
/// making: the node's landings, those seen, and what he read.
#[derive(Clone, Copy)]
struct Moved {
    node: bool,
    seen: bool,
    read: bool,
}

impl Made {
    /// Whether `part` and what `from` reads of its landings stand as
    /// this was made from them. The node's landings and those seen are
    /// held against it only once either moved at all.
    fn stands(&self, part: &Part<'_>, from: &From<'_>, moved: Moved) -> bool {
        let node =
            || {
                self.node.len() == part.node.len()
                    && self.node.iter().zip(&part.node).all(|(was, (key, _))| {
                        was.0 == *key && was.1 == from.landings.moved_at(key)
                    })
            };
        let seen = || {
            self.seen.len() == part.seen.len()
                && (self.seen.iter().zip(&part.seen))
                    .all(|(was, (key, one))| was.0 == *key && was.1 == **one)
        };
        let live = self.live.len() == part.live.len()
            && (self.live.iter().zip(&part.live))
                .all(|(was, (key, session))| was.reads(key, *session));
        let read = || {
            self.pieces.iter().all(|piece| {
                piece.read == Read::of(from.read, &piece.key)
                    && piece.withdrawn == from.read.withdrawn.get(&piece.key).copied()
            })
        };
        // A clock set back to before it was made may be before a time
        // one of its landings had already turned at.
        from.now >= self.at
            && self.turn.is_none_or(|turn| from.now < turn)
            && live
            && (!moved.node || node())
            && (!moved.seen || seen())
            && (!moved.read || read())
    }

    /// The landings of `part` made as all of them once were: listed,
    /// held back for the switch that brings them, drawn and told what
    /// Joel said of them, by the functions that made them all.
    fn of(part: &Part<'_>, from: &From<'_>) -> Self {
        let (lays, said): (Vec<Lay>, Vec<&Value>) = part.said().unzip();
        let sessions: Vec<Session> = part.live.iter().map(|(_, one)| *one).collect();
        let kept = part.node.iter().chain(&part.seen).map(|(_, one)| *one);
        let made = super::made(kept, &sessions, from.read, from.now);
        let (firsts, mut records): (Vec<usize>, Vec<Value>) = made.landed.into_iter().unzip();
        let count = records.len();
        let tries: Vec<Value> = records.iter().filter_map(super::tried).collect();
        records.extend(tries);
        let (untold, lacking) = held_for_switch(&mut records, from.carried);
        let quiet = kept_quiet(&records);
        let worded = (from.words, from.called);
        drawn(&mut records, worded, from.titles, from.carried);
        if !from.fed_back.is_empty() {
            feedback::told(&mut records, from.fed_back, from.talks, from.words);
        }
        // Each landing's record, then the `try` records left, then a
        // drawer for each landing, in the landings' order.
        let drawers = records.split_off(records.len() - count);
        let mut tries: HashMap<String, Value> = records
            .split_off(count)
            .into_iter()
            .filter_map(|one| Some((one["try"]["landing"].as_str()?.to_owned(), one)))
            .collect();
        let pieces = records.into_iter().zip(firsts).zip(drawers);
        let pieces = pieces.map(|((record, first), drawer)| {
            let key = record["landed"]["key"].as_str().unwrap_or("").to_owned();
            let tries = record["key"].as_str().and_then(|key| tries.remove(key));
            Piece {
                order: record["order"].as_i64(),
                lay: lays[first].clone(),
                read: Read::of(from.read, &key),
                withdrawn: from.read.withdrawn.get(&key).copied(),
                key,
                landed: Arc::new(record),
                tries: tries.map(Arc::new),
                drawer: Arc::new(drawer),
            }
        });
        let node = part.node.iter();
        let seen = part.seen.iter();
        Self {
            node: node
                .map(|(key, _)| ((*key).to_owned(), from.landings.moved_at(key)))
                .collect(),
            seen: seen
                .map(|(key, one)| ((*key).to_owned(), (*one).clone()))
                .collect(),
            live: (part.live.iter())
                .map(|(key, session)| Live::of(key, *session))
                .collect(),
            at: from.now,
            turn: said.iter().flat_map(|one| turns(one, from.now)).min(),
            pieces: pieces.collect(),
            held: made.held.into_iter().collect(),
            days: made.days,
            past: made.past,
            quiet,
            untold,
            lacking: lacking.unwrap_or_default(),
        }
    }
}

/// Landed's records as last made, apart by who landed them.
#[derive(Default)]
pub struct Apart {
    parts: HashMap<String, Made>,
    /// How many times the node's landings and those seen had moved as
    /// the parts were last held against them, and what he had read.
    landings: Option<u64>,
    seen: Option<u64>,
    read: Reading,
}

impl Apart {
    /// Landed's records as `from` now reads, with the keys held and
    /// the first time after now at which a landing reads otherwise by
    /// the clock alone: the parts whose sayings stand kept as they
    /// were, the others made again, and all put together as one making
    /// of them all orders them. Started from nothing, every part is
    /// made, which is what a making owes once anything every record
    /// reads alike moved: what runs here, a quest's title, Joel's
    /// words on a landing or the talks they were sent as, what a
    /// machine is called, the launcher's words, or a clock set back.
    pub fn made(&mut self, from: &From<'_>) -> (Vec<Arc<Value>>, HashSet<String>, Option<i64>) {
        let parts = parted(from);
        let moved = Moved {
            node: self.landings != Some(from.landings.taken()),
            seen: self.seen != Some(from.seen.moved()),
            read: self.read != *from.read,
        };
        // Since when a landing of no kind asks nothing is read of each.
        if self.read.quiet_from != from.read.quiet_from {
            self.parts.clear();
        }
        self.parts
            .retain(|name, _| parts.contains_key(name.as_str()));
        for (name, part) in &parts {
            let was = self.parts.get(name.as_ref());
            if !was.is_some_and(|was| was.stands(part, from, moved)) {
                self.parts
                    .insert(name.clone().into_owned(), Made::of(part, from));
            }
        }
        self.landings = Some(from.landings.taken());
        self.seen = Some(from.seen.moved());
        if moved.read {
            self.read = from.read.clone();
        }
        self.together(from.carried)
    }

    /// The parts as one: each landing's record, newest first, then
    /// their `try` records, the days' record and their drawers, as one
    /// making of them all lays them. What they hold off To Try is
    /// journalled from here, where the counts are whole.
    fn together(&self, carried: &Carried) -> (Vec<Arc<Value>>, HashSet<String>, Option<i64>) {
        let mut pieces: Vec<&Piece> = self.parts.values().flat_map(|one| &one.pieces).collect();
        pieces.sort_by(|one, other| (one.order, &one.lay).cmp(&(other.order, &other.lay)));
        let tries = || pieces.iter().filter_map(|piece| piece.tries.as_ref());
        let (mut days_of, mut past) = (BTreeMap::new(), BTreeMap::new());
        let (mut quiet, mut untold, mut lacking) = (0, 0, BTreeMap::new());
        let mut held = HashSet::new();
        for part in self.parts.values() {
            for (day, count) in &part.days {
                *days_of.entry(day.clone()).or_default() += count;
            }
            for (day, count) in &part.past {
                *past.entry(day.clone()).or_default() += count;
            }
            quiet += part.quiet;
            untold += part.untold;
            lacking.extend(
                part.lacking
                    .iter()
                    .map(|(key, lacks)| (key.clone(), *lacks)),
            );
            held.extend(part.held.iter().cloned());
        }
        let lacking = carried.says_core().then_some(lacking);
        held_off_said((quiet, untold), lacking, tries().map(|one| &**one));
        let landed = pieces.iter().map(|piece| &piece.landed);
        let drawers = pieces.iter().map(|piece| &piece.drawer);
        let records = landed
            .chain(tries())
            .map(Arc::clone)
            .chain([Arc::new(days(&days_of, &past))])
            .chain(drawers.map(Arc::clone))
            .collect();
        let turn = self.parts.values().filter_map(|part| part.turn).min();
        (records, held, turn)
    }
}

#[cfg(test)]
#[path = "apart_tests.rs"]
mod tests;
