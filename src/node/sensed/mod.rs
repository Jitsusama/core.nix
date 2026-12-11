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
//! person's table by its fence when it was gathered; of a sense refused
//! it reads why, which may name a row of that table open to its own
//! fence. A session told to
//! ask only by what its process names ([`Proof::Named`]) reads only
//! the records of units that table opens to every cell, since which of
//! its host's sessions it is, is its own word; a refusal it reads as any
//! cell may, naming only a row open to every cell. The person's own login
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
//! one. Of each record there rest, in plain, the session and want it
//! goes by, the count it moved at and, of each unit it told, the
//! unit, the count, the time and the names of the fields that moved;
//! its cell's address and its sense's words rest only within a digest
//! of whose it is ([`Record::resting`]). A sense said again by that
//! cell in those words takes its record up as it stood: read by its
//! cell, at its count, so a node's start tells a cell nothing it
//! read; unread, at the node's next. The node counts on by one
//! for each all the same, as for a sense newly taken, so a start
//! gives no count sooner than it did. That holds only where no
//! unit beneath the sense moved since the record rested and the
//! record waited no longer than ten minutes ([`again`]); any other is
//! newly taken and told afresh how things stand. A sense lowered
//! while its node still judges its cell to want it, as while a look
//! leaves the cell out, keeps its record too, set aside and read by
//! nobody, and stands again as one that rested does ([`aside`]).
//! Each unit held takes the count too as it moves, the one its
//! record moved at or the next where no
//! record took the move, and rests with it, so which of the units
//! held moved after a count is known whether or not a cell was told.
//! No unit's part names a file, and nothing here is served by the
//! daemon interface. Only what a room is told crosses a link
//! ([`rooms`]): the units the table opens to every cell, asked for
//! by the end of a link the node keeps to that room.
//!
//! What a change holds is let go once no receptor has said it for a
//! [`SAID_WITHIN`], as where its receptor stopped reading it without
//! saying it ended, or neither a sense nor a room is of it any
//! longer ([`rooms::Rooms`]): a field's value
//! stands only as long as something still says the change. It is not
//! let go as its last sense goes, since senses come and go with every
//! gathering, one that stops among them, and a change let go then
//! would be told to every cell as new when it was next said.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use serde_json::Value;
use tokio::sync::watch;

use self::record::{Record, Stands};
use self::source::Reads;
use super::asker::{self, Proof};
use super::sensing::{Cell, standing_here};
use super::{Shared, store};
use crate::sense::changes::{self, Fields};
use crate::sense::{Event, Open, Sense, Unit};
use crate::store::Store;
use crate::wire::{By, Reply, Response};

/// The file what changes hold rests in, in the receptors' folder, which
/// is why no receptor is of a source so named.
const FILE: &str = crate::receptor::RESTED;

/// The most that file is read to, in bytes.
const LARGEST: u64 = 16 << 20;

/// The most units one record tells of: the latest of each, and past
/// this many the one told longest ago goes.
const MOST_TOLD: usize = 50;

/// The most changes held at once, across every cell.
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
    /// The node's count as it last moved, which no other unit held
    /// moved at.
    moved: u64,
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
    /// Lines of a unit neither a sense here nor a room is of.
    pub unwanted: usize,
    /// Lines refused.
    pub refused: usize,
    /// Why, for the first few of them, each said once.
    pub why: Vec<String>,
    /// The address of each cell a record of whose moved.
    pub fed: BTreeSet<String>,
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
    /// The count records are numbered by, and each unit held as it
    /// moves.
    seq: u64,
    units: BTreeMap<Unit, Kept>,
    /// What rested of a source a table says, told to no cell until
    /// the node's table is read and judges it ([`Tray::opened`]).
    unjudged: BTreeMap<Unit, Kept>,
    /// Each sense's record, by the session its cell is kept by and the
    /// id its want goes by.
    records: BTreeMap<(String, String), Record>,
    /// What rested of the records a node before this one held, each
    /// until its sense is said again or it has waited long enough.
    again: again::Again,
    /// The records set aside, each until its sense is taken again
    /// or is wanted no longer.
    aside: aside::Aside,
    /// What each room this node tells last asked of, kept a while
    /// past its ask and never put to rest.
    rooms: rooms::Rooms,
    /// Whether what rests in the file is no longer what is held.
    unrested: bool,
    /// Whether lanes say into the tray ([`lanes`]), never unset.
    lanes: bool,
}

/// Whether some sense of `records` is of `unit` or of one above it,
/// or some room of `rooms` asks of it.
fn sensed(records: &BTreeMap<(String, String), Record>, rooms: &rooms::Rooms, unit: &Unit) -> bool {
    records.values().any(|record| record.senses(unit)) || rooms.sense(unit)
}

/// Why a unit of the source `reads` reads isn't kept where the tray
/// has no room for it ([`Reads::full`]), and how many of the units
/// it is counted beside are held for rooms alone, no sense of
/// `records` being of them, where any are: a room's ask holds a unit
/// as a cell's sense does, so a tray may be full of what no cell of
/// this machine senses.
fn no_room(
    reads: &Reads,
    units: &BTreeMap<Unit, Kept>,
    records: &BTreeMap<(String, String), Record>,
) -> String {
    let own = matches!(reads, Reads::Changes);
    let beside = units
        .keys()
        .filter(|unit| (unit.source() == changes::SOURCE) == own);
    let unsensed = |unit: &&Unit| !records.values().any(|record| record.senses(unit));
    match beside.filter(unsensed).count() {
        0 => reads.full(),
        roomed => format!("{}, {roomed} of them for rooms alone", reads.full()),
    }
}

/// What moved of one sense taken ([`Tray::moved_after`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Moved {
    /// The id the sense's want goes by.
    pub want: String,
    /// Its cell's address, as its presence says it.
    pub cell: String,
    /// Each unit it was told of since, none where only its change's
    /// end moved.
    pub units: Vec<String>,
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
    /// Told as any record moves or is newly held.
    told: watch::Sender<u64>,
    /// How many asks wait for a record to move: each session's, and
    /// the person's on each cell, counted apart.
    waiting: Mutex<BTreeMap<wait::Counted, usize>>,
    /// Whether it last failed to be put to rest, so that is said once.
    failing: AtomicBool,
    /// The refusals of what a room senses the log said this run.
    refusals: rooms::Refusals,
    /// When the log last said, by the cell, that a read of it was
    /// kept from records of its own ([`Self::answered`]).
    said_held: Mutex<BTreeMap<String, i64>>,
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
            refusals: rooms::Refusals::default(),
            said_held: Mutex::default(),
        };
        (tray, why)
    }

    /// Takes `open` as the person's table of open units, the one the
    /// node read as it started: the first given stands. What rested
    /// of a source the table says was read by its shape alone and
    /// held apart, the table not yet known, so here it is kept where
    /// this table would take it and let go where it wouldn't.
    pub(super) fn opened(&self, open: &Open) {
        if self.open.set(open.clone()).is_err() {
            return;
        }
        let mut held = self.lock();
        let unjudged = std::mem::take(&mut held.unjudged);
        let (rested, known) = (unjudged.len(), held.units.len());
        let keeps = |(unit, kept): &(Unit, Kept)| open.sources().keeps(unit, &kept.fields);
        held.units.extend(unjudged.into_iter().filter(keeps));
        held.unrested |= held.units.len() != known + rested;
    }

    /// The count the newest record or unit moved at.
    pub(super) fn seq(&self) -> u64 {
        self.lock().seq
    }

    /// Told as any record moves or is newly held.
    pub(super) fn moves(&self) -> watch::Receiver<u64> {
        self.told.subscribe()
    }

    /// What moved of `session`'s senses taken after the count `after`:
    /// each record that moved since, by the id its want goes by, with
    /// its cell's address and the units it was told of since.
    pub(super) fn moved_after(&self, session: &str, after: u64) -> Vec<Moved> {
        let first = (session.to_owned(), String::new());
        let held = self.lock();
        (held.records.range(first..))
            .take_while(|((kept_by, _), _)| kept_by == session)
            .filter(|(_, record)| record.seq > after)
            .filter_map(|((_, want), record)| {
                Some(Moved {
                    want: want.clone(),
                    cell: record.cell.clone(),
                    units: record.told_after(after)?,
                })
            })
            .collect()
    }

    /// Holds a record for each sense of `cells`, each cell by its
    /// session, as the senses stand at `now` (milliseconds since the
    /// epoch): one newly taken, or taken as another sense than it was,
    /// is told how things stand; one newly refused says why; one no
    /// longer said goes. One a node before this one held, said again
    /// by the same cell as the same sense, is taken up as it rested
    /// ([`Record::taken_again`]) and, read by its cell, moves at no
    /// count, so a start is no word to it, though the node counts on by one
    /// for it as for one newly taken: a file left behind what cells
    /// read then puts the next move no nearer a count already given
    /// than it did before records rested. Answers the line to say
    /// once every record that rested was taken up or let go, of how
    /// they went. One kept under another key by the same cell as the
    /// same sense moves whole, at its count, to rest so ([`rekeyed`]).
    /// Each record newly held, or moved unread, wakes the cells that
    /// wait to look: one may be past the count its cell waits after.
    /// What its changes hold stays, until no receptor has said it for
    /// a [`SAID_WITHIN`], judged here too so it goes where every
    /// receptor has stopped.
    pub(super) fn stand(&self, cells: &BTreeMap<String, Cell>, now: i64) -> Option<String> {
        self.stand_asked(cells, &BTreeSet::new(), now)
    }

    /// As [`Self::stand`], where the gathering judged its cells to
    /// want each sense of `asked`, by its session and its want's id,
    /// though `cells` may not hold it: one that waits on a look that
    /// tells its cell's fence, or on room to be said. The record of
    /// such a sense is set aside, not let go, and read by nobody; it
    /// stands again as it stood, at its count and as no word to a
    /// cell that read it, and at the node's next to one that did
    /// not, once the sense is taken again, unless a unit beneath it
    /// moved meanwhile ([`aside`]).
    pub(super) fn stand_asked(
        &self,
        cells: &BTreeMap<String, Cell>,
        asked: &BTreeSet<(String, String)>,
        now: i64,
    ) -> Option<String> {
        let at = at(now);
        let mut held = self.lock();
        let Held {
            seq,
            units,
            unjudged,
            records,
            again,
            aside,
            unrested,
            ..
        } = &mut *held;
        *unrested |= let_go(units, now);
        *unrested |= again.let_go(now);
        let before = (*seq, records.len(), again.len());
        // A unit yet to be judged is none a record that rested was
        // told of, so no sense that may hold one takes its record up.
        let judged = |sense: &Sense| !unjudged.keys().any(|unit| sense.unit().holds(unit));
        let mut held_anew = false;
        let mut standing = BTreeSet::new();
        let mut left = rekeyed::Left::of(records, cells, asked);
        for (session, cell) in cells {
            for wanted in &cell.taken {
                let key = (session.clone(), wanted.id.clone());
                let stands = records.get(&key).is_some_and(|record| {
                    record.cell == cell.address
                        && record.stands == Stands::Taken(wanted.sense.clone())
                });
                let (cell, sense) = (&cell.address, &wanted.sense);
                if let Some(stood) = (!stands)
                    .then(|| aside.taken(&key, cell, sense, units))
                    .flatten()
                {
                    // Read, it moves no count; either way it is said
                    // to rest and wakes the cells that wait: one may
                    // wait after a count this record is past.
                    *seq += u64::from(!stood.was_read());
                    records.insert(key.clone(), stood.standing_again(*seq));
                    (held_anew, *unrested) = (true, true);
                } else if let Some(moved) = (!stands)
                    .then(|| left.wanted(records, cell, wanted))
                    .flatten()
                {
                    records.insert(key.clone(), moved);
                } else if !stands {
                    let stood = again.taken(&key, |rested| {
                        let stood = || Record::taken_again(cell, sense, units, rested, *seq);
                        judged(sense).then(stood).flatten()
                    });
                    *seq += 1;
                    let newly = || Record::taken(cell, sense, units, *seq, &at);
                    let record = stood.map_or_else(newly, |stood| stood.standing_again(*seq));
                    records.insert(key.clone(), record);
                    held_anew = true;
                }
                standing.insert(key);
            }
            for refused in &cell.refused {
                let key = (session.clone(), refused.id.clone());
                let stands = records.get(&key).is_some_and(|record| {
                    record.cell == cell.address
                        && matches!(&record.stands, Stands::Refused(stood) if stood == refused)
                });
                let moved = (!stands).then(|| left.refused(records, &cell.address, refused));
                if let Some(moved) = moved.flatten() {
                    records.insert(key.clone(), moved);
                } else if !stands {
                    let stood = again.taken(&key, |rested| {
                        Record::refused_again(&cell.address, refused, rested, *seq)
                    });
                    *seq += 1;
                    let newly = || Record::refused(&cell.address, refused, *seq);
                    let record = stood.map_or_else(newly, |stood| stood.standing_again(*seq));
                    records.insert(key.clone(), record);
                    held_anew = true;
                }
                standing.insert(key);
            }
        }
        (*unrested, held_anew) = (*unrested || left.moved, held_anew || left.unread);
        aside.keep(records, &standing, asked, *seq);
        records.retain(|key, _| standing.contains(key));
        // The count rests too, so a node that starts again counts on,
        // and a record that went rests no longer.
        *unrested |= before != (*seq, records.len(), again.len());
        let line = again.line();
        drop(held);
        if held_anew {
            self.told.send_modify(|told| *told += 1);
        }
        line
    }

    /// Lets go of each record set aside, as [`Self::stand`] does of a
    /// node no cell of which says a sense: for one that held no sense
    /// as its gatherings stopped, and so has none to lower.
    pub(super) fn aside_let_go(&self) {
        self.lock().aside = aside::Aside::default();
    }

    /// Takes `lines`, what a receptor of `source` said its units hold
    /// at `now` (milliseconds since the epoch): each of a unit some
    /// sense here is of, or some room asks of, is kept, and where it
    /// moved, every sense that takes it is told; one kept for a room
    /// alone counts as moved and feeds no cell. A line that is none
    /// of the source's is refused whole and the rest are still taken.
    ///
    /// # Errors
    ///
    /// When `source` is one this node keeps nothing of, neither
    /// `changes` nor one the table it read says, or more lines are
    /// said at once than [`changes::MOST_AT_ONCE`].
    pub(super) fn found(&self, source: &str, lines: &[Value], now: i64) -> Result<Found, String> {
        let reads = Reads::of(source, self.open.get())?;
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
            rooms,
            unrested,
            ..
        } = &mut *held;
        rooms.let_go();
        let (mut room, mut full, mut why) = (reads.room(units.keys()), false, None);
        for line in lines {
            let said = match reads.line(line) {
                Ok(said) => said,
                Err(why) => {
                    found.refuse(why);
                    continue;
                }
            };
            if !sensed(records, rooms, &said.unit) {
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
            if was.is_none() && room == 0 && !full {
                // Those neither a sense nor a room is of any longer go
                // first, once a saying.
                units.retain(|unit, _| sensed(records, rooms, unit));
                (room, full) = (reads.room(units.keys()), true);
            }
            if was.is_none() && room == 0 {
                // Nothing is kept anew from here, so why stands for
                // every line after.
                let why = why.get_or_insert_with(|| no_room(&reads, units, records));
                found.refuse(why.clone());
                continue;
            }
            room -= usize::from(was.is_none());
            found.moved += 1;
            let event = Event {
                unit: Some(said.unit.clone()),
                changed,
                fields,
            };
            let untold = *seq;
            for record in records.values_mut() {
                if record.take(&event, ends, &at, *seq + 1) {
                    *seq += 1;
                    found.fed.insert(record.cell.clone());
                }
            }
            // The unit moved at the count its last record did, and at
            // the next where none took the move.
            *seq += u64::from(*seq == untold);
            let kept = Kept {
                fields: event.fields,
                ended: ends,
                said: now,
                moved: *seq,
            };
            units.insert(said.unit, kept);
            *unrested = true;
        }
        rooms.moved(found.moved);
        *unrested |= let_go(units, now);
        drop(held);
        // Only a record that moved is a word to a cell that waits.
        if !found.fed.is_empty() {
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
    /// opens to every cell, and none before the node has read it; and
    /// of a sense refused, why as any cell may read it, which names no
    /// row of the table shut to a stricter cell than the one refused.
    pub(super) fn of(&self, session: &str, cell: &str, after: u64, proof: Proof) -> Vec<Value> {
        let any_may = |record: &Record| self.every_cell_may(record);
        // Its session's own records sit together, so a read costs what
        // one cell holds and nothing of how many cells there are.
        let first = (session.to_owned(), String::new());
        let mut held = self.lock();
        let by = after;
        let after = if after > held.seq { 0 } else { after };
        let Held {
            records,
            aside,
            unrested,
            ..
        } = &mut *held;
        // An ask on past a record is its reader's word that it has
        // it only where its asker may be shown it: one proved only by
        // name confirms nothing of a record it can't read.
        let may = |record: &Record| proof == Proof::Alone || any_may(record);
        aside.asked(session, cell, after, may);
        let read = records
            .range_mut(first..)
            .take_while(|((kept_by, _), _)| kept_by == session)
            .filter(|(_, record)| record.cell == cell);
        // What it is shown is marked so, and is read once it asks on
        // past it, which rests with it: one read stands again at its
        // count, and one unread at the next.
        let (shown, moved) = record::answered(read, (after, by), proof, may);
        *unrested |= moved;
        shown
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
            .map(|((_, want), record)| record.shown(want, Proof::Alone))
            .collect()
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
            rest::resting(&held)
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
                     starts again would start from what last rested, behind what cells \
                     were told: {error}"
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
        let receptor = source.clone();
        let taken = tokio::task::spawn_blocking(move || {
            asker::persons_own(client, &processes, "say what a receptor found")?;
            let found = sensing.tray.found(&source, &lines, now)?;
            Ok::<_, String>((found, sensing.tray.rested()))
        });
        let (found, unrested) = taken
            .await
            .map_err(|error| format!("{}: {error}", crate::sense::TAKING_FAILED))??;
        self.tie_fed(&receptor, &found.fed, now);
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
            let (above, unlisted) = asker::unread_above(client.0, &processes, &claims);
            if asker::judge(client.0, &processes, &above) == By::Person {
                return Ok(None);
            }
            let said = |why| asker::Unlisted::beside(why, unlisted.as_ref());
            let owners = asker::proved(&claims, &processes, &hosts, &logs).map_err(said)?;
            asker::session_reading(client, &processes, &owners, &claims, &hosts, &spawners)
                .map(Some)
                .map_err(said)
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

mod again;
mod answer;
mod aside;
mod lanes;
mod record;
mod rekeyed;
mod rest;
mod rooms;
mod source;
#[cfg(test)]
mod tests;
mod tied;
mod wait;
pub(super) use self::tied::Tied;
