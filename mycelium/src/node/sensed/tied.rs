//! The ties a find makes: where what a receptor found moves a record
//! of a cell, the node ties that source's receptor to the cell, so a
//! receptor shows as feeding the cells it feeds and one that feeds
//! none shows tied to no one. A tie holds who, when and how many:
//! never a unit's id, a field or a word of what was found.
//!
//! The receptor's end is `receptor:<source>@<machine>`, its cell's
//! name under [`RECEPTOR`], which no cell's name starts with, as a
//! cell is named in capitals: a reader tells a find's tie from talk
//! by the key alone, and no session's address is ever a receptor's
//! end. These ties are said among the node's `tie` records and woven
//! into no network, since a source that feeds two cells is no talk
//! between them.
//!
//! A find counts once for a cell however many of its records it
//! moved, and no more than once a [`MINUTE`], so a source that moves
//! each second weighs no more on a cell than 1,440 messages a day
//! would. A receptor is tied to at most [`MOST_CELLS`] cells: past
//! them a cell newly fed takes the place of the one fed longest ago
//! only where that one went an [`HOUR`] unfed, and is otherwise tied
//! to nothing, so the cells held keep their counts and their minute.
//! A tie fed by nothing in a day is gone, as a tie of talk is. All of
//! it is held only while the node runs: a node that starts again says
//! none until a find next moves a record, which costs a reader less
//! than a file to keep true would. What is held is each feeding's
//! time, 1,440 a cell at most, in a queue that may hold room for
//! 2,048: within 2.5 MB a source, so within 43 MB for the seventeen
//! a node takes finds of.
//!
//! A cell is held by the address it senses by and named as its ties
//! name it only when the records are made, so a cell that comes to go
//! by another name keeps one tie, and a find takes the node's lock
//! for nothing.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};

use super::super::tie::{self, faded};
use super::super::woven::Who;
use super::Shared;
use crate::carry::cell::named;
use crate::daemon;
use crate::store::Store;

/// What a receptor's end of a tie starts with, before its cell's name:
/// the very word a weaving passes a tie over by.
pub(in crate::node) const RECEPTOR: &str = crate::networks::woven::RECEPTOR;

/// The one intent a tie from a receptor says: it fed what a cell
/// senses, which no message's intent is.
const INTENT: &str = "sense";

/// What joins a tie's two ends in its key, as the ties of talk join
/// theirs, so a machine whose name holds it has no receptor's end.
const BETWEEN: char = '~';

/// Whose word a tie is where lanes say what was found, as the tray
/// marks what it tells then.
const BY: &str = "worker";

/// The most cells one source's receptor is tied to at once: as many
/// ties as a cell brings with it to another machine.
const MOST_CELLS: usize = crate::carry::cell::TIES_MOST;

/// A minute, in milliseconds: how far apart two feedings of one cell
/// are for both to count.
const MINUTE: i64 = 60 * 1000;

/// An hour, in milliseconds: how long a cell goes unfed before one
/// newly fed may take its place among a receptor's.
const HOUR: i64 = 60 * MINUTE;

/// A day, in milliseconds: how long a feeding is counted for.
const DAY: i64 = 24 * HOUR;

/// What one source's receptor fed one cell in the last day.
#[derive(Debug)]
struct Fed {
    /// When each feeding counted was, the oldest first, in milliseconds
    /// since the epoch: no two within a [`MINUTE`], so 1,440 at most,
    /// and none after now, so the last is the latest.
    at: VecDeque<i64>,
    /// Its strength as it stood at the last of them.
    strength: f64,
}

/// What a tie says of one cell: its feedings of the hour and the day,
/// when the last was and its strength then.
#[derive(Clone, Copy, Debug)]
struct Said {
    hour: usize,
    today: usize,
    heard: i64,
    strength: f64,
}

impl Said {
    /// What `fed` says at `now`.
    fn of(fed: &Fed, now: i64) -> Self {
        let older = fed.at.partition_point(|at| now - *at >= HOUR);
        Self {
            hour: fed.at.len() - older,
            today: fed.at.len(),
            heard: fed.at.back().copied().unwrap_or(now),
            strength: fed.strength,
        }
    }

    /// Takes in `other`, of the same cell under another of its
    /// addresses: their feedings together, heard at the later, the
    /// earlier's strength faded to then.
    fn joined(self, other: Self) -> Self {
        let (earlier, later) = if self.heard <= other.heard {
            (self, other)
        } else {
            (other, self)
        };
        Self {
            hour: self.hour + other.hour,
            today: self.today + other.today,
            heard: later.heard,
            strength: earlier.strength * faded(later.heard - earlier.heard) + later.strength,
        }
    }
}

/// What every source's receptor fed, and how it is said.
#[derive(Debug, Default)]
struct Held {
    /// Each cell a source's receptor fed in the last day, by the source
    /// and then the address the cell senses by, in capitals.
    fed: BTreeMap<String, BTreeMap<String, Fed>>,
    /// When every source was last let go of what is past, so one that
    /// stops finding is let go by the next find of any, a minute on,
    /// though nobody reads the ties.
    swept: i64,
    /// Whether lanes said a find that fed a cell: every tie is their
    /// account's word from then on, as the tray's records are.
    lanes: bool,
}

/// Which cells each source's receptor fed in the last day.
#[derive(Debug, Default)]
pub(in crate::node) struct Tied(Mutex<Held>);

impl Tied {
    /// Nothing fed yet but what the node before this one kept of the
    /// UTC day `now` is in, beside `receptors`, the receptors' folder,
    /// where it keeps the day's feedings from now on; and why what was
    /// kept there wasn't taken up, where it wasn't.
    pub(in crate::node) fn at(_receptors: Option<&Path>, _now: i64) -> (Self, Option<String>) {
        todo!("a node takes up the day's feedings as it starts")
    }

    /// Keeps the day's feedings as of `now` where one counted since
    /// they last were, a minute or more ago.
    ///
    /// # Errors
    ///
    /// When the file can't be written or moved into its place.
    pub(in crate::node) fn keep(&self, _now: i64) -> io::Result<()> {
        todo!("a node keeps the day's feedings as one counts")
    }

    /// Counts that `source`'s receptor fed each of `cells` at `now`,
    /// milliseconds since the epoch, each once, and whether any
    /// counted: one fed less than a [`MINUTE`] before doesn't, nor one
    /// whose name no tie's key could hold at an end, nor one newly fed
    /// while the receptor holds [`MOST_CELLS`] fed within the [`HOUR`].
    /// A feeding counted by a clock since set back is taken as of
    /// `now`, so the cell counts again a minute on.
    pub(in crate::node) fn fed<'a>(
        &self,
        source: &str,
        cells: impl IntoIterator<Item = &'a str>,
        now: i64,
    ) -> bool {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if now - held.swept >= MINUTE || now < held.swept {
            held.fed.retain(|_, fed| let_go(fed, now));
            held.swept = now;
        }
        let fed = held.fed.entry(source.to_owned()).or_default();
        let_go(fed, now);
        let mut counted = false;
        for cell in cells.into_iter().filter(|cell| named(cell)) {
            if let Some(one) = fed.get_mut(cell) {
                let last = one.at.back().copied().unwrap_or(now);
                if now - last >= MINUTE {
                    one.strength = one.strength * faded(now - last) + 1.0;
                    one.at.push_back(now);
                    counted = true;
                }
                continue;
            }
            if fed.len() >= MOST_CELLS && !made_room(fed, now) {
                continue;
            }
            let one = Fed {
                at: VecDeque::from([now]),
                strength: 1.0,
            };
            fed.insert(cell.to_owned(), one);
            counted = true;
        }
        if fed.is_empty() {
            held.fed.remove(source);
        }
        counted
    }

    /// How many feedings of cells `source`'s receptor counted in the
    /// hour and in the day before `now`, over every cell it is tied
    /// to, as its own tie says them: each cell once a [`MINUTE`].
    pub(in crate::node) fn fed_of(&self, source: &str, now: i64) -> (usize, usize) {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(fed) = held.fed.get(source) else {
            return (0, 0);
        };
        let at = fed.values().flat_map(|one| one.at.iter());
        let within = |most: i64| at.clone().filter(|at| now - **at < most).count();
        (within(HOUR), within(DAY))
    }

    /// Marks every tie as the lanes' account's word, which nothing
    /// takes back while the node runs.
    pub(in crate::node) fn said_by_lanes(&self) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).lanes = true;
    }

    /// The records of what each receptor on `machine` fed in the day
    /// before `now`, by key, each cell named as `who` says its address
    /// is, and otherwise by the address: a tie keyed by its ends
    /// joined, `tie:<CELL>~receptor:<source>@<machine>`, the cell's
    /// first, as a name in capitals sorts, saying as a tie of talk
    /// does, the receptor's feedings as its end's `hour` and `today`
    /// and none as the cell's, the one intent `sense`, no group, and
    /// its `strength`, heard at the last feeding; and each receptor's
    /// own, `tie:receptor:<source>@<machine>`, saying what it fed the
    /// cells it is tied to and how many `ties` it has. Each says `by`
    /// where lanes said a find. A cell whose name no tie's key could
    /// hold at an end is said in none, and no machine whose name holds
    /// what joins the ends has a receptor's end.
    pub(in crate::node) fn records_as(
        &self,
        machine: &str,
        who: &Who,
        now: i64,
    ) -> BTreeMap<String, daemon::Record> {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.fed.retain(|_, fed| let_go(fed, now));
        held.swept = now;
        let mut made = BTreeMap::new();
        if machine.contains(BETWEEN) {
            return made;
        }
        let lanes = held.lanes;
        let marked = |mut fields: Value| {
            if lanes {
                fields["by"] = json!(BY);
            }
            fields
        };
        for (source, fed) in &held.fed {
            let mut cells: BTreeMap<&str, Said> = BTreeMap::new();
            for (address, one) in fed {
                let name = who.get(address).unwrap_or(address);
                if named(name) {
                    let said = Said::of(one, now);
                    let all = cells
                        .get(name.as_str())
                        .map_or(said, |held| held.joined(said));
                    cells.insert(name.as_str(), all);
                }
            }
            let Some(heard) = cells.values().map(|said| said.heard).max() else {
                continue;
            };
            let receptor = format!("{RECEPTOR}{source}@{machine}");
            for (cell, said) in &cells {
                let fields = marked(json!({
                    "hour": [0, said.hour],
                    "today": [0, said.today],
                    "intents": [INTENT],
                    "groups": [],
                    "strength": (said.strength * 1000.0).round() / 1000.0,
                }));
                let id = format!("{cell}{BETWEEN}{receptor}");
                let (key, tie) = record(&id, said.heard, fields);
                made.insert(key, tie);
            }
            let hour: usize = cells.values().map(|said| said.hour).sum();
            let today: usize = cells.values().map(|said| said.today).sum();
            let fields = marked(json!({"hour": hour, "today": today, "ties": cells.len()}));
            let (key, own) = record(&receptor, heard, fields);
            made.insert(key, own);
        }
        made
    }

    /// [`Self::records_as`] on a node where each cell goes by the
    /// address it senses by alone, as the cases of what is counted
    /// read it.
    #[cfg(test)]
    pub(in crate::node) fn records(
        &self,
        machine: &str,
        now: i64,
    ) -> BTreeMap<String, daemon::Record> {
        self.records_as(machine, &Who::default(), now)
    }
}

/// Lets go of each feeding in `fed` a [`DAY`] before `now` or older
/// and of each cell left with none, and answers whether any cell is
/// left. A feeding counted after `now`, as a clock set back leaves
/// one, is taken as of `now`, as talk's messages are, so it leaves its
/// hour and its day and is never heard ahead of time.
fn let_go(fed: &mut BTreeMap<String, Fed>, now: i64) -> bool {
    fed.retain(|_, one| {
        for at in one.at.iter_mut().rev() {
            if *at <= now {
                break;
            }
            *at = now;
        }
        while one.at.front().is_some_and(|at| now - *at >= DAY) {
            one.at.pop_front();
        }
        !one.at.is_empty()
    });
    !fed.is_empty()
}

/// Lets go of the cell in `fed` fed longest ago where that was an
/// [`HOUR`] before `now` or more, the first by name of those fed then,
/// and answers whether it did. A cell fed within the hour keeps its
/// place, so its minute and its counts hold however many cells a find
/// names.
fn made_room(fed: &mut BTreeMap<String, Fed>, now: i64) -> bool {
    let last = |one: &Fed| one.at.back().copied();
    let oldest = fed.iter().min_by_key(|(_, one)| last(one));
    let Some((cell, Some(at))) = oldest.map(|(cell, one)| (cell.clone(), last(one))) else {
        return false;
    };
    if now - at < HOUR {
        return false;
    }
    fed.remove(&cell);
    true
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
    /// it senses by, its own word, held here in capitals as a tie
    /// names one; and tells who watches the ties, and the receptors'
    /// records, which say what each fed, where a feeding counted. The
    /// node's lock is never taken: a cell is named as its ties name it
    /// only as the records are made.
    pub(in crate::node) fn tie_fed(&self, source: &str, cells: &BTreeSet<String>, now: i64) {
        if cells.is_empty() {
            return;
        }
        let addresses: Vec<String> = cells
            .iter()
            .map(|address| address.to_ascii_uppercase())
            .collect();
        let cells = addresses.iter().map(String::as_str);
        if self.sensing.tied.fed(source, cells, now) {
            self.said.ties.send_modify(|told| *told += 1);
            self.said.wanted_moved();
        }
    }
}
