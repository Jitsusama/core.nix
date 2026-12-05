//! The ties a find makes: where what a receptor found moves a record
//! of a cell, the node ties that source's receptor to the cell, so a
//! receptor shows as feeding the cells it feeds and one that feeds
//! none shows tied to no one. A tie holds who, when and how many:
//! never a unit's id, a field or a word of what was found.
//!
//! The receptor's end is `receptor:<source>@<machine>`, its cell's
//! name under [`RECEPTOR`], which no cell's name starts with, as a
//! cell is named in capitals: a reader tells a feeding from talk by
//! the key alone, and no session's address is ever a receptor's end.
//! These ties are said among the node's `tie` records and woven into
//! no network, since a source that feeds two cells is no talk between
//! them.
//!
//! A find counts once for a cell however many of its records it
//! moved, and no more than once a [`MINUTE`], so a source that moves
//! each second weighs no more on a cell than 1,440 messages a day
//! would. A receptor is tied to at most [`MOST_CELLS`] cells, the one
//! fed longest ago going first, and a tie fed by nothing in a day is
//! gone, as a tie of talk is. All of it is held only while the node
//! runs: a node that starts again says none until a find next moves a
//! record, which costs a reader less than a file to keep true would.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};

use super::super::tie::{self, faded};
use super::Shared;
use crate::daemon;
use crate::store::Store;

/// What a receptor's end of a tie starts with, before its cell's name.
pub(in crate::node) const RECEPTOR: &str = "receptor:";

/// The one intent a tie from a receptor says: it fed what a cell
/// senses, which no message's intent is.
const INTENT: &str = "sense";

/// What joins a tie's two ends in its key, as the ties of talk join
/// theirs, so a name that holds it is tied to nothing.
const BETWEEN: char = '~';

/// The most cells one source's receptor is tied to at once: as many
/// ties as a cell brings with it to another machine.
const MOST_CELLS: usize = crate::carry::cell::TIES_MOST;

/// A minute, in milliseconds: how far apart two feedings of one cell
/// are for both to count.
const MINUTE: i64 = 60 * 1000;

/// An hour, in milliseconds.
const HOUR: i64 = 60 * MINUTE;

/// A day, in milliseconds: how long a feeding is counted for.
const DAY: i64 = 24 * HOUR;

/// What one source's receptor fed one cell in the last day.
#[derive(Debug, Default)]
struct Fed {
    /// When each feeding counted was, the oldest first, in milliseconds
    /// since the epoch: no two within a [`MINUTE`], so 1,440 at most.
    at: VecDeque<i64>,
    /// Its strength as it stood at the last of them.
    strength: f64,
}

/// Which cells each source's receptor fed in the last day, by the
/// source and then the cell, as its ties name it.
#[derive(Debug, Default)]
pub(in crate::node) struct Tied(Mutex<BTreeMap<String, BTreeMap<String, Fed>>>);

impl Tied {
    /// Counts that `source`'s receptor fed each of `cells` at `now`,
    /// milliseconds since the epoch, each once, and whether any
    /// counted: one fed less than a [`MINUTE`] before doesn't, nor one
    /// whose name is empty or holds [`BETWEEN`]. A clock stepped back
    /// counts none until it passes the last counted again.
    pub(in crate::node) fn fed<'a>(
        &self,
        source: &str,
        cells: impl IntoIterator<Item = &'a str>,
        now: i64,
    ) -> bool {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let fed = held.entry(source.to_owned()).or_default();
        let mut counted = false;
        for cell in cells {
            if cell.is_empty() || cell.contains(BETWEEN) {
                continue;
            }
            let one = fed.entry(cell.to_owned()).or_default();
            let last = one.at.back().copied();
            if last.is_some_and(|last| now - last < MINUTE) {
                continue;
            }
            let left = last.map_or(0.0, |last| one.strength * faded(now - last));
            one.strength = left + 1.0;
            one.at.push_back(now);
            counted = true;
        }
        let_go(fed, now);
        if fed.is_empty() {
            held.remove(source);
        }
        counted
    }

    /// The records of what each receptor on `machine` fed in the day
    /// before `now`, by key: a tie keyed by its ends sorted and joined,
    /// `tie:<CELL>~receptor:<source>@<machine>`, saying as a tie of
    /// talk does, the receptor's feedings as its end's `hour` and
    /// `today` and none as the cell's, the one intent `sense`, no
    /// group, and its `strength`, heard at the last feeding; and each
    /// receptor's own, `tie:receptor:<source>@<machine>`, saying what
    /// it fed all its cells and how many `ties` it has.
    pub(in crate::node) fn records(
        &self,
        machine: &str,
        now: i64,
    ) -> BTreeMap<String, daemon::Record> {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut made = BTreeMap::new();
        held.retain(|source, fed| {
            let_go(fed, now);
            let receptor = format!("{RECEPTOR}{source}@{machine}");
            let (mut hour, mut today, mut heard) = (0, 0, i64::MIN);
            for (cell, one) in fed.iter() {
                let within = one.at.iter().filter(|at| now - **at < HOUR).count();
                let last = one.at.back().copied().unwrap_or(now);
                hour += within;
                today += one.at.len();
                heard = heard.max(last);
                // A cell's name is in capitals and sorts first; one that
                // isn't still has its own count on its own side.
                let first = cell.as_str() <= receptor.as_str();
                let sided = |fed: usize| if first { [0, fed] } else { [fed, 0] };
                let id = if first {
                    format!("{cell}{BETWEEN}{receptor}")
                } else {
                    format!("{receptor}{BETWEEN}{cell}")
                };
                let fields = json!({
                    "hour": sided(within),
                    "today": sided(one.at.len()),
                    "intents": [INTENT],
                    "groups": [],
                    "strength": (one.strength * 1000.0).round() / 1000.0,
                });
                let (key, tie) = record(&id, last, fields);
                made.insert(key, tie);
            }
            if fed.is_empty() {
                return false;
            }
            let fields = json!({"hour": hour, "today": today, "ties": fed.len()});
            let (key, own) = record(&receptor, heard, fields);
            made.insert(key, own);
            true
        });
        made
    }
}

/// Lets go of each feeding in `fed` a [`DAY`] before `now` or older,
/// of each cell left with none, and of the cells fed longest ago past
/// [`MOST_CELLS`].
fn let_go(fed: &mut BTreeMap<String, Fed>, now: i64) {
    fed.retain(|_, one| {
        while one.at.front().is_some_and(|at| now - *at >= DAY) {
            one.at.pop_front();
        }
        !one.at.is_empty()
    });
    while fed.len() > MOST_CELLS {
        let last = |one: &Fed| one.at.back().copied();
        let oldest = fed.iter().min_by_key(|(_, one)| last(one));
        let Some(oldest) = oldest.map(|(cell, _)| cell.clone()) else {
            break;
        };
        fed.remove(&oldest);
    }
}

/// The tie record keyed `id`, heard at `heard`, holding `fields`, as
/// its bytes.
fn record(id: &str, heard: i64, fields: Value) -> (String, daemon::Record) {
    let record = daemon::record(tie::KIND, id, heard, fields);
    (daemon::key(tie::KIND, id), daemon::Record::from(record))
}

impl<S: Store> Shared<S> {
    /// Ties `source`'s receptor on this machine to each cell a find
    /// moved a record of at `now`, `cells` naming each by the address
    /// it senses by, which is named here as its ties name it; and
    /// tells who watches the ties where a feeding counted.
    pub(in crate::node) fn tie_fed(&self, source: &str, cells: &BTreeSet<String>, now: i64) {
        if cells.is_empty() {
            return;
        }
        let who = self.who();
        let named: Vec<String> = cells
            .iter()
            .map(|address| address.to_ascii_uppercase())
            .map(|address| who.get(&address).cloned().unwrap_or(address))
            .collect();
        if self
            .sensing
            .tied
            .fed(source, named.iter().map(String::as_str), now)
        {
            self.said.ties.send_modify(|told| *told += 1);
        }
    }
}
