//! The tray: what each cell of this machine is told of what it senses.
//!
//! A receptor says what the changes under its source's cover hold now
//! ([`Tray::found`]), or the units of a source the machine's table
//! says ([`Sources`](crate::sense::Sources)), each line held to its
//! source. The tray keeps what each holds, tells which
//! fields moved since it was last said, and cuts that for every sense
//! that takes it into the sense's own record. A record is read only by
//! the cell that holds its sense ([`Tray::of`]), so a cell is told of a
//! unit only through a sense the node took of it, judged against the
//! person's table by its fence when it was gathered. A session told to
//! ask only by what its process names ([`Proof::Named`]) reads only
//! the records of units that table opens to every cell, since which of
//! its host's sessions it is, is its own word. The person's own login
//! reads any cell's ([`Reader::Person`]): what the cells of their
//! machine are told is theirs to look at, as what a receptor found is
//! theirs alone to say, but on a room ([`lanes`]).
//!
//! A sense newly taken is told at once how each change beneath its
//! unit stands, where its terms take what the change holds, with
//! nothing marked as changed: a cell that says a sense needn't read
//! the source itself to know where it starts. From then on it is told
//! what moves.
//!
//! Records are numbered by one count a node, so a cell that has read
//! up to a number asks only for what came after. What changes hold,
//! and that count, rest in one file of the receptors' folder that the
//! node's account alone reads and writes, so a node that starts again
//! counts on from where it was and takes no change it knew for a new
//! one. The records themselves are made again from the presences, each
//! told afresh how things stand. No unit's part names a file, and
//! nothing here is served by the daemon interface or crosses a link.
//!
//! What a change holds is let go once no receptor has said it for a
//! [`SAID_WITHIN`], as where its receptor stopped reading it without
//! saying it ended, or no sense is of it any longer: a field's value
//! stands only as long as something still says the change. It is not
//! let go as its last sense goes, since senses come and go with every
//! gathering, one that stops among them, and a change let go then
//! would be told to every cell as new when it was next said.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use serde_json::{Value, json};
use tokio::sync::watch;

use super::asker::{self, Proof};
use super::sensing::{Cell, standing_here};
use super::{Shared, store};
use crate::declared::Kind;
use crate::sense::changes::{self, Fields};
use crate::sense::{Event, Open, Sense, Sources, Unit};
use crate::store::Store;
use crate::wire::{By, Reply, Response};

/// The file what changes hold rests in, in the receptors' folder.
const FILE: &str = "sensed.json";

/// The most that file is read to, in bytes.
const LARGEST: u64 = 16 << 20;

/// The most units one record tells of: the latest of each, and past
/// this many the one told longest ago goes.
const MOST_TOLD: usize = 50;

/// The most changes held at once, across every source and cell.
const MOST_UNITS: usize = 4096;

/// How long what a change holds is kept with no receptor saying it
/// again, in milliseconds: a day.
const SAID_WITHIN: i64 = 24 * 60 * 60 * 1000;

/// The field a change ends by, where a line says it.
const STATE: &str = "state";

/// The most refusals one saying is answered, each with why.
const MOST_REFUSED: usize = 8;

/// What one change was last said to hold.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Kept {
    fields: Fields,
    /// Whether it is over, merged or closed.
    ended: bool,
    /// When a receptor last said it, in milliseconds since the epoch.
    said: i64,
}

/// Lets go of each of `units` no receptor said within a [`SAID_WITHIN`]
/// before `now`, first holding one said after `now` as said at it:
/// only a planted file or a clock since set back says so, and neither
/// keeps it longer than a saying now would. Whether any moved.
fn let_go(units: &mut BTreeMap<Unit, Kept>, now: i64) -> bool {
    let mut moved = false;
    for kept in units.values_mut().filter(|kept| kept.said > now) {
        kept.said = now;
        moved = true;
    }
    let known = units.len();
    units.retain(|_, kept| now.saturating_sub(kept.said) < SAID_WITHIN);
    moved || units.len() != known
}

/// How a sense stands: taken, as the sense it is, or refused, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Stands {
    Taken(Sense),
    Refused(String),
}

/// What a cell was told of one unit, last.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Told {
    /// The count it was told at.
    seq: u64,
    /// When, to the second.
    at: String,
    /// The fields that moved, none where it is how the unit stood as
    /// the sense was taken.
    changed: BTreeSet<String>,
    /// What the unit holds, as much as this sense is shown.
    fields: Fields,
}

/// One sense's record: what its cell is told.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {
    /// The cell's address, as its presence says it.
    cell: String,
    /// The sense as its cell said it, or nothing where it couldn't be
    /// read as one.
    said: String,
    stands: Stands,
    /// Whether the very change it is of is over.
    ended: bool,
    /// The count it last moved at.
    seq: u64,
    told: BTreeMap<Unit, Told>,
}

impl Record {
    /// A sense newly taken at `seq`, told how each of `units` beneath
    /// it stands `at` that time.
    fn taken(cell: &str, sense: &Sense, units: &BTreeMap<Unit, Kept>, seq: u64, at: &str) -> Self {
        let mut record = Self {
            cell: cell.to_owned(),
            said: sense.said().to_owned(),
            stands: Stands::Taken(sense.clone()),
            ended: false,
            seq,
            told: BTreeMap::new(),
        };
        // How a change stands is judged by the sense's terms for what
        // it holds alone: `on` asks what moves, and nothing has.
        let moved: BTreeSet<String> = sense.fields().map(str::to_owned).collect();
        for (unit, kept) in units {
            if !sense.unit().holds(unit) || record.told.len() >= MOST_TOLD {
                continue;
            }
            let stood = Event {
                unit: Some(unit.clone()),
                changed: moved.clone(),
                fields: kept.fields.clone(),
            };
            if sense.takes(&stood) {
                let told = Told {
                    seq,
                    at: at.to_owned(),
                    changed: BTreeSet::new(),
                    fields: told_of(unit, &kept.fields, sense),
                };
                record.told.insert(unit.clone(), told);
            }
            record.ended |= kept.ended && unit == sense.unit();
        }
        record
    }

    /// A sense refused at `seq`, and `why`.
    fn refused(cell: &str, why: &str, seq: u64) -> Self {
        Self {
            cell: cell.to_owned(),
            said: String::new(),
            stands: Stands::Refused(why.to_owned()),
            ended: false,
            seq,
            told: BTreeMap::new(),
        }
    }

    /// Whether this is a sense taken of `unit`, or of one above it.
    fn senses(&self, unit: &Unit) -> bool {
        matches!(&self.stands, Stands::Taken(sense) if sense.unit().holds(unit))
    }

    /// Tells this record of `event`, a change that moved, and whether
    /// it `ends`, where its sense takes it; whether the record moved,
    /// which it then did at `seq`.
    fn take(&mut self, event: &Event, ends: bool, at: &str, seq: u64) -> bool {
        let (Stands::Taken(sense), Some(unit)) = (&self.stands, &event.unit) else {
            return false;
        };
        if !sense.unit().holds(unit) {
            return false;
        }
        let mut moved = false;
        // What a cell is told changed is cut to the fields it is shown,
        // so a change of names it isn't shown is no word to it.
        let fields = told_of(unit, &event.fields, sense);
        let changed: BTreeSet<String> = event
            .changed
            .iter()
            .filter(|field| fields.contains_key(*field))
            .cloned()
            .collect();
        if !changed.is_empty() && sense.takes(event) {
            let told = Told {
                seq,
                at: at.to_owned(),
                changed,
                fields,
            };
            self.told.insert(unit.clone(), told);
            if self.told.len() > MOST_TOLD {
                let oldest = self.told.iter().min_by_key(|(_, told)| told.seq);
                if let Some(oldest) = oldest.map(|(unit, _)| unit.clone()) {
                    self.told.remove(&oldest);
                }
            }
            moved = true;
        }
        if sense.unit() == unit && self.ended != ends {
            self.ended = ends;
            moved = true;
        }
        if moved {
            self.seq = seq;
        }
        moved
    }

    /// The record as its cell reads it, the sense going by `want`.
    fn shown(&self, want: &str) -> Value {
        let (state, why) = match (&self.stands, self.ended) {
            (Stands::Refused(why), _) => ("refused", Some(why)),
            (Stands::Taken(_), true) => ("ended", None),
            (Stands::Taken(_), false) => ("taken", None),
        };
        let told: Vec<Value> = self
            .told
            .iter()
            .map(|(unit, told)| {
                json!({
                    "unit": unit.to_string(),
                    "seq": told.seq,
                    "at": told.at,
                    "changed": told.changed,
                    "fields": shown(unit, &told.fields),
                })
            })
            .collect();
        json!({
            "cell": self.cell,
            "want": want,
            "said": self.said,
            "state": state,
            "why": why,
            "seq": self.seq,
            "told": told,
        })
    }
}

/// The `fields` of `unit` as the cell holding `sense` is told them: a
/// change's as its source shows them ([`changes::shown`]), and those
/// of a source the table says whole, each being a kind's value.
fn told_of(unit: &Unit, fields: &Fields, sense: &Sense) -> Fields {
    if unit.source() == changes::SOURCE {
        changes::shown(fields, sense)
    } else {
        fields.clone()
    }
}

/// The `fields` of `unit` as a record or the file at rest says them:
/// a list where the field holds one, as a change's failed checks do,
/// and otherwise its one value.
fn shown(unit: &Unit, fields: &Fields) -> Value {
    let lists = unit.source() == changes::SOURCE;
    let shown = fields.iter().map(|(field, held)| {
        let value = if lists && field == changes::FAILED {
            json!(held)
        } else {
            json!(held.first())
        };
        (field.clone(), value)
    });
    Value::Object(shown.collect())
}

/// Who reads a cell's tray.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Reader {
    /// The session proved to be the cell, and how far it is proved.
    Session(String, Proof),
    /// The person's own login, looking at the cell at this address.
    Person(String),
}

/// What became of the lines of one saying.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Found {
    /// Changes that moved, or were first read.
    pub moved: usize,
    /// Changes that hold what they held.
    pub same: usize,
    /// Lines of a unit no sense here is of.
    pub unwanted: usize,
    /// Lines refused.
    pub refused: usize,
    /// Why, for the first few of them, each said once.
    pub why: Vec<String>,
}

impl Found {
    fn refuse(&mut self, why: String) {
        self.refused += 1;
        if self.why.len() < MOST_REFUSED && !self.why.contains(&why) {
            self.why.push(why);
        }
    }
}

#[derive(Default)]
struct Held {
    /// The count records are numbered by.
    seq: u64,
    units: BTreeMap<Unit, Kept>,
    /// Each sense's record, by the session its cell is kept by and the
    /// id its want goes by.
    records: BTreeMap<(String, String), Record>,
    /// Whether what rests in the file is no longer what is held.
    unrested: bool,
    /// Whether lanes say into the tray ([`lanes`]), never unset.
    lanes: bool,
}

/// What the cells of this machine are told.
pub(super) struct Tray {
    /// The file what changes hold rests in.
    file: Option<PathBuf>,
    held: Mutex<Held>,
    /// The person's table of open units, once the node has read it.
    open: OnceLock<Open>,
    /// Held while it is put to rest, so two rests never cross and the
    /// one written last is the newer.
    resting: Mutex<()>,
    /// Told as any record moves.
    told: watch::Sender<u64>,
    /// How many asks wait for a record to move: each session's, and
    /// the person's on each cell, counted apart.
    waiting: Mutex<BTreeMap<wait::Counted, usize>>,
    /// Whether it last failed to be put to rest, so that is said once.
    failing: AtomicBool,
}

impl Tray {
    /// The tray as it rested in `folder`, the receptors' folder, and
    /// why what rested there wasn't taken, where it wasn't; with no
    /// folder, or nothing resting there, an empty one.
    pub(super) fn at(folder: Option<&Path>) -> (Self, Option<String>) {
        let file = folder.map(|folder| folder.join(FILE));
        let (held, why) = match file.as_deref().map(rest::rested) {
            None | Some(Ok(None)) => (Held::default(), None),
            Some(Ok(Some(held))) => (held, None),
            Some(Err(why)) => (Held::default(), Some(why)),
        };
        let tray = Self {
            file,
            held: Mutex::new(held),
            open: OnceLock::new(),
            resting: Mutex::default(),
            told: watch::Sender::new(0),
            waiting: Mutex::default(),
            failing: AtomicBool::new(false),
        };
        (tray, why)
    }

    /// Takes `open` as the person's table of open units, the one the
    /// node read as it started: the first given stands. What rested
    /// of a source the table says was read by its shape alone, the
    /// table not yet known, so here it is let go where this table
    /// wouldn't take it.
    pub(super) fn opened(&self, open: &Open) {
        if self.open.set(open.clone()).is_err() {
            return;
        }
        let mut held = self.lock();
        let known = held.units.len();
        held.units.retain(|unit, kept| {
            unit.source() == changes::SOURCE || open.sources().keeps(unit, &kept.fields)
        });
        held.unrested |= held.units.len() != known;
    }

    /// The count the newest record moved at.
    #[cfg(test)]
    pub(super) fn seq(&self) -> u64 {
        self.lock().seq
    }

    /// Holds a record for each sense of `cells`, each cell by its
    /// session, as the senses stand at `now` (milliseconds since the
    /// epoch): one newly taken, or taken as another sense than it was,
    /// is told how things stand; one newly refused says why; one no
    /// longer said goes. What its changes hold stays, until no receptor
    /// has said it for a [`SAID_WITHIN`], which is judged here too so
    /// it goes where every receptor has stopped.
    pub(super) fn stand(&self, cells: &BTreeMap<String, Cell>, now: i64) {
        let at = at(now);
        let mut held = self.lock();
        let Held {
            seq,
            units,
            records,
            unrested,
            ..
        } = &mut *held;
        *unrested |= let_go(units, now);
        let before = (*seq, records.len());
        let mut standing = BTreeSet::new();
        for (session, cell) in cells {
            for wanted in &cell.taken {
                let key = (session.clone(), wanted.id.clone());
                let stands = records.get(&key).is_some_and(|record| {
                    record.cell == cell.address
                        && record.stands == Stands::Taken(wanted.sense.clone())
                });
                if !stands {
                    *seq += 1;
                    let record = Record::taken(&cell.address, &wanted.sense, units, *seq, &at);
                    records.insert(key.clone(), record);
                }
                standing.insert(key);
            }
            for refused in &cell.refused {
                let key = (session.clone(), refused.id.clone());
                let stands = records.get(&key).is_some_and(|record| {
                    record.cell == cell.address
                        && record.stands == Stands::Refused(refused.why.clone())
                });
                if !stands {
                    *seq += 1;
                    let record = Record::refused(&cell.address, &refused.why, *seq);
                    records.insert(key.clone(), record);
                }
                standing.insert(key);
            }
        }
        records.retain(|key, _| standing.contains(key));
        // The count rests too, so a node that starts again counts on.
        let moved = before.0 != *seq;
        *unrested |= moved;
        drop(held);
        if moved {
            self.told.send_modify(|told| *told += 1);
        }
    }

    /// Takes `lines`, what a receptor of `source` said its units hold
    /// at `now` (milliseconds since the epoch): each of a unit some
    /// sense here is of is kept, and where it moved, every sense that
    /// takes it is told. A line that is none of the source's is refused
    /// whole and the rest are still taken.
    ///
    /// # Errors
    ///
    /// When `source` is one this node keeps nothing of, neither
    /// `changes` nor one the table it read says, or more lines are
    /// said at once than [`changes::MOST_AT_ONCE`].
    pub(super) fn found(&self, source: &str, lines: &[Value], now: i64) -> Result<Found, String> {
        let said = self.open.get().map(Open::sources);
        let table = said.filter(|said| said.says(source));
        if source != changes::SOURCE && table.is_none() {
            // A node whose table says no source answers as one built
            // before a table could, word for word.
            return Err(if said.is_some_and(|said| *said != Sources::default()) {
                format!(
                    "this node keeps what a receptor finds of {} and of each source its table \
                     of senses says",
                    changes::SOURCE
                )
            } else {
                format!(
                    "this node keeps what a receptor finds of {} alone",
                    changes::SOURCE
                )
            });
        }
        let read = |line: &Value| match table {
            Some(table) if source != changes::SOURCE => table.said(source, line),
            _ => changes::said(line),
        };
        if lines.len() > changes::MOST_AT_ONCE {
            return Err(format!(
                "at most {} lines are taken at once",
                changes::MOST_AT_ONCE
            ));
        }
        let at = at(now);
        let mut found = Found::default();
        let mut held = self.lock();
        let Held {
            seq,
            units,
            records,
            unrested,
            ..
        } = &mut *held;
        let mut full = false;
        let before = *seq;
        for line in lines {
            let said = match read(line) {
                Ok(said) => said,
                Err(why) => {
                    found.refuse(why);
                    continue;
                }
            };
            if !records.values().any(|record| record.senses(&said.unit)) {
                found.unwanted += 1;
                continue;
            }
            let was = units.get(&said.unit);
            let (fields, changed) = changes::read(was.map(|kept| &kept.fields), &said.fields);
            let was = was.map(|kept| kept.ended);
            // A line that says no state leaves a change that ended as it
            // ended: only a state that goes on opens it again.
            let stateless = !said.fields.contains_key(STATE);
            let ends = said.ends || (stateless && was == Some(true));
            if changed.is_empty() && was == Some(ends) {
                found.same += 1;
                if let Some(kept) = units.get_mut(&said.unit) {
                    kept.said = now;
                    *unrested = true;
                }
                continue;
            }
            if was.is_none() && units.len() >= MOST_UNITS && !full {
                // Those no sense is of any longer go first, once a saying.
                units.retain(|unit, _| records.values().any(|record| record.senses(unit)));
                full = true;
            }
            if was.is_none() && units.len() >= MOST_UNITS {
                found.refuse(format!(
                    "{MOST_UNITS} changes are held, the most a node holds"
                ));
                continue;
            }
            found.moved += 1;
            let event = Event {
                unit: Some(said.unit.clone()),
                changed,
                fields,
            };
            for record in records.values_mut() {
                if record.take(&event, ends, &at, *seq + 1) {
                    *seq += 1;
                }
            }
            let kept = Kept {
                fields: event.fields,
                ended: ends,
                said: now,
            };
            units.insert(said.unit, kept);
            *unrested = true;
        }
        *unrested |= let_go(units, now);
        let moved = *seq != before;
        drop(held);
        if moved {
            self.told.send_modify(|told| *told += 1);
        }
        Ok(found)
    }

    /// What the cell at `cell`, kept by `session`, reads of its senses:
    /// each record that moved after the count `after`, in the order of
    /// the ids its wants go by, and each there is where `after` is past
    /// this node's own count, which then began again since the cell
    /// read it. A session told by `proof` only as the
    /// one its process names reads those of a unit the person's table
    /// opens to every cell, and none before the node has read it.
    pub(super) fn of(&self, session: &str, cell: &str, after: u64, proof: Proof) -> Vec<Value> {
        let any_may = |record: &Record| match (&record.stands, self.open.get()) {
            (Stands::Taken(sense), Some(open)) => open.opens(sense.unit(), Kind::Strict),
            (Stands::Taken(_), None) => false,
            (Stands::Refused(_), _) => true,
        };
        // Its session's own records sit together, so a read costs what
        // one cell holds and nothing of how many cells there are.
        let first = (session.to_owned(), String::new());
        let held = self.lock();
        let after = if after > held.seq { 0 } else { after };
        held.records
            .range(first..)
            .take_while(|((kept_by, _), _)| kept_by == session)
            .filter(|(_, record)| record.cell == cell && record.seq > after)
            .filter(|(_, record)| proof == Proof::Alone || any_may(record))
            .map(|((_, want), record)| record.shown(want))
            .collect()
    }

    /// What the person reads of the cell at `cell`: each record cut for
    /// that address that moved after the count `after`, read as
    /// [`Self::of`] reads one, whatever session keeps it and whatever
    /// fence its unit is open to. None where no cell here senses by
    /// that address. It looks through every cell's records, which only
    /// the person's own asking costs.
    fn of_address(&self, cell: &str, after: u64) -> Vec<Value> {
        let held = self.lock();
        let after = if after > held.seq { 0 } else { after };
        held.records
            .iter()
            .filter(|(_, record)| record.cell == cell && record.seq > after)
            .map(|((_, want), record)| record.shown(want))
            .collect()
    }

    /// What `reader` reads of the cell at `cell` after the count
    /// `after`: a session its own records ([`Self::of`]), the person
    /// every record of that address ([`Self::of_address`]); each unit
    /// told marked where lanes say into the tray ([`lanes::marked`]).
    fn read(&self, reader: &Reader, cell: &str, after: u64) -> Vec<Value> {
        let records = match reader {
            Reader::Session(session, proof) => self.of(session, cell, after, *proof),
            Reader::Person(_) => self.of_address(cell, after),
        };
        lanes::marked(records, self.lock().lanes)
    }

    /// Whether what is held is yet to be put to rest.
    pub(super) fn unrested(&self) -> bool {
        self.lock().unrested
    }

    /// Puts what changes hold, and the count, to rest in the tray's
    /// file, whole, where they moved since they last were: written
    /// beside it for the node's account alone and then moved over it,
    /// so a reader finds the old or the new and never a part.
    ///
    /// # Errors
    ///
    /// When the file can't be written or moved; what is held is then
    /// still to be put to rest.
    pub(super) fn rest(&self) -> io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let _one = self.resting.lock().unwrap_or_else(PoisonError::into_inner);
        let resting = {
            let mut held = self.lock();
            if !held.unrested {
                return Ok(());
            }
            held.unrested = false;
            let units: Vec<Value> = held
                .units
                .iter()
                .map(|(unit, kept)| {
                    json!({
                        "unit": unit.to_string(),
                        "fields": shown(unit, &kept.fields),
                        "ends": kept.ended,
                        "said": kept.said,
                    })
                })
                .collect();
            json!({"seq": held.seq, "units": units, "lanes": held.lanes}).to_string()
        };
        let written = rest::written(file, resting.as_bytes());
        if written.is_err() {
            self.lock().unrested = true;
        }
        written
    }

    /// Puts the tray to rest as [`Self::rest`] does; the line to say
    /// where that failed and the time before didn't.
    pub(super) fn rested(&self) -> Option<String> {
        match self.rest() {
            Ok(()) => {
                self.failing.store(false, Ordering::Relaxed);
                None
            }
            Err(error) => (!self.failing.swap(true, Ordering::Relaxed)).then(|| {
                format!(
                    "mycelium: what changes hold couldn't be put to rest, so a node that \
                     starts again would take them as new: {error}"
                )
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// `now`, milliseconds since the epoch, as a record says a time: to
/// the second, in UTC.
fn at(now: i64) -> String {
    jiff::Timestamp::from_second(now.div_euclid(1000))
        .map(|at| at.to_string())
        .unwrap_or_default()
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Puts the tray to rest where it moved, on a thread of its own,
    /// saying so where it couldn't be.
    pub(super) async fn rest_tray(&self) {
        if !self.sensing.tray.unrested() {
            return;
        }
        let sensing = Arc::clone(&self.sensing);
        let rested = tokio::task::spawn_blocking(move || sensing.tray.rested()).await;
        if let Ok(Some(line)) = rested {
            said!("{line}");
        }
    }

    /// Takes the `lines` a receptor of `source` found, as
    /// [`Tray::found`] does, where the person's own login says them: a
    /// cell's word of what a change holds is never taken, since it
    /// would be told to other cells as the source's. Who asks is
    /// judged, and the lines read, cut and put to rest, on a thread of
    /// their own.
    pub(super) async fn found(&self, source: String, lines: Vec<Value>) -> Reply {
        let (client, processes) = (self.client, self.processes.clone());
        let sensing = Arc::clone(&self.sensing);
        let now = jiff::Timestamp::now().as_millisecond();
        let taken = tokio::task::spawn_blocking(move || {
            asker::persons_own(client, &processes, "say what a receptor found")?;
            let found = sensing.tray.found(&source, &lines, now)?;
            Ok::<_, String>((found, sensing.tray.rested()))
        });
        let (found, unrested) = taken
            .await
            .map_err(|error| format!("{}: {error}", crate::sense::TAKING_FAILED))??;
        if let Some(line) = unrested {
            said!("{line}");
        }
        Ok(Response::Found {
            moved: found.moved,
            same: found.same,
            unwanted: found.unwanted,
            refused: found.refused,
            why: found.why,
        })
    }

    /// Who reads the tray of the cell at `cell`: the person, where
    /// their own login asks, judged as a run's asker is
    /// ([`asker::judge`]), so a session's claim above it or a fence's
    /// marks on it tell an agent's whatever unit it stands in; the
    /// person is no session and reads any cell's that senses here,
    /// and is told where none goes by that address. Else the session
    /// proved to ask ([`asker::session_reading`]), and how far, where
    /// it is the one whose presence here goes by that address; and
    /// otherwise why the asker holds no such cell, which says nothing
    /// of the cell: an address is no secret, so naming one proves
    /// nothing. On a machine no person works on every asker is an
    /// agent's, so there only the cell reads. Who asks is proved on a
    /// thread of its own.
    async fn reader(&self, cell: &str) -> Result<Result<Reader, String>, String> {
        let standing = self.standing();
        let claims: Vec<asker::Claim> = standing
            .iter()
            .filter_map(|presence| asker::Claim::of(&presence.session, &presence.body))
            .collect();
        let (client, processes, hosts, logs, spawners) = (
            (self.client, self.client_started),
            self.processes.clone(),
            self.hosts.clone(),
            self.logs.clone(),
            Arc::clone(&self.spawners),
        );
        let proved = tokio::task::spawn_blocking(move || {
            let above = asker::claimed_above(client.0, &processes, &claims);
            if asker::judge(client.0, &processes, &vec![None; above.len()]) == By::Person {
                return Ok(None);
            }
            let owners = asker::proved(&claims, &processes, &hosts, &logs)?;
            asker::session_reading(client, &processes, &owners, &claims, &hosts, &spawners)
                .map(Some)
        })
        .await
        .map_err(|error| format!("who asks couldn't be told: {error}"))?;
        Ok(proved.and_then(|proved| match proved {
            None if holds(&standing, &self.machine, None, cell) => {
                Ok(Reader::Person(cell.to_owned()))
            }
            None => Err("no cell of this machine senses by that address".to_owned()),
            Some((session, proof)) if holds(&standing, &self.machine, Some(&session), cell) => {
                Ok(Reader::Session(session, proof))
            }
            Some(_) => Err("the session that asks isn't the cell it names".to_owned()),
        }))
    }

    /// What the cell at `cell` reads of its senses, the records that
    /// moved after the count `after`, where the session proved to ask
    /// is that cell or the person's own login asks ([`Self::reader`]).
    /// Any other asker is told why it holds none.
    pub(super) async fn sensed(&self, cell: String, after: u64) -> Reply {
        Ok(match self.reader(&cell).await? {
            Ok(reader) => Response::Sensed(self.sensing.tray.read(&reader, &cell, after)),
            Err(why) => Response::Unheld(why),
        })
    }
}

/// Whether `session`, or any where none is named, is by the presences
/// `standing` on `machine` the cell at address `cell`: as the
/// gathering tells each session's address, so a tray is read by the
/// address its records were cut for.
fn holds(standing: &[store::Presence], machine: &str, session: Option<&str>, cell: &str) -> bool {
    standing_here(standing, machine)
        .iter()
        .any(|here| here.address == cell && session.is_none_or(|session| here.id == session))
}

mod lanes;
mod rest;
#[cfg(test)]
mod tests;
mod wait;
