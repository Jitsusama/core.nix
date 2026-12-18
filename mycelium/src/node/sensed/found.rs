//! A receptor's saying taken into the tray ([`Tray::found`]): each line
//! of a unit some sense here is of, or some machine asks of, is kept, and
//! where it moved, every sense that takes it is told. A line of a unit
//! that lay unsensed is the reading its new askers waited on, and is
//! told to each of them whether it moved or not ([`super::unsensed`]).
//! A unit that holds a name, a part spelt by whoever senses it, is
//! kept only where a sense or a worker machine's ask is of that very
//! unit, and told only to such a sense: a name may hold words, so the
//! only one a cell is told is one it said, and neither a reader nor
//! another cell says it one. A line the machine that made this one
//! told is told only to a cell held no stricter than the fence it
//! was asked for ([`super::fenced`]).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::asked::Asking;
use super::fenced::{self, Answered, Bound, Fences};
use super::record::Record;
use super::source::{Reads, counted};
use super::unsensed::{self, Said};
use super::{Held, Kept, Tray, at, let_go, machines};
use crate::sense::changes;
use crate::sense::{Event, Unit};

/// The field a change ends by, where a line says it.
const STATE: &str = "state";

/// The field saying when a change was last updated, where a line says
/// it.
const UPDATED: &str = "updated";

/// The most refusals one saying is answered, each with why.
const MOST_REFUSED: usize = 8;

/// Whose word a saying is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sayer<'a> {
    /// The node's own reader's, or the person's own login's: a move
    /// it makes may wake a parked cell it moves a record of.
    Own,
    /// The lanes' account's, on an agents' machine ([`super::lanes`]): any
    /// lane's word, so a move it makes wakes no parked cell, since a wake
    /// is a turn the cell pays for, until the node's own word or its
    /// maker's says the same ([`rouse_for`]), which the maker is asked
    /// for where a parked cell senses the unit ([`Tray::lanes_alone_for`]).
    Lanes,
    /// The machine's that made this one, read there and asked of it
    /// over the link ([`super::here`]): the node's own word as
    /// [`Self::Own`] is, and no reading made on this machine. With
    /// each unit it answered an ask of and the fence that was asked
    /// for, which is as far as a line beneath it is told
    /// ([`super::fenced`]).
    Maker(&'a Answered),
}

impl Sayer<'_> {
    /// Whether a move it makes may wake a parked cell: any but a
    /// lane's.
    fn wakes(self) -> bool {
        self != Self::Lanes
    }

    /// When a reading made on this machine last said a unit, once
    /// this one says it at `now` where it was `before`: now, but for
    /// the maker's word, which leaves it as it was.
    fn read_here(self, before: Option<i64>, now: i64) -> Option<i64> {
        if matches!(self, Self::Maker(_)) {
            before
        } else {
            Some(now)
        }
    }
}

/// What became of the lines of one saying.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::node) struct Found {
    /// Changes that moved, or were first read.
    pub moved: usize,
    /// Changes that hold what they held.
    pub same: usize,
    /// Lines of a unit neither a sense here nor an agents' machine is of.
    pub unwanted: usize,
    /// Lines refused.
    pub refused: usize,
    /// Why, for the first few of them and of the fields left out of a
    /// line that was kept, each said once.
    pub why: Vec<String>,
    /// The address of each cell a record of whose moved.
    pub fed: BTreeSet<String>,
}

impl Found {
    fn refuse(&mut self, why: String) {
        self.refused += 1;
        self.say(why);
    }

    /// Says `why`, where it wasn't said and fewer than
    /// [`MOST_REFUSED`] reasons were.
    fn say(&mut self, why: String) {
        if self.why.len() < MOST_REFUSED && !self.why.contains(&why) {
            self.why.push(why);
        }
    }

    /// What a line holds, as its source `read` it: each field it left
    /// out said, or the line refused and nothing.
    fn taken<Line>(&mut self, read: Result<(Line, Vec<String>), String>) -> Option<Line> {
        match read {
            Ok((line, left_out)) => {
                for why in left_out {
                    self.say(why);
                }
                Some(line)
            }
            Err(why) => {
                self.refuse(why);
                None
            }
        }
    }
}

/// Whether some sense of `records` is of `unit` or of one above it,
/// or some ask of `workers` or of `asking` is.
fn sensed(
    records: &BTreeMap<(String, String), Record>,
    (workers, asking): (&machines::Machines, &Asking),
    unit: &Unit,
) -> bool {
    records.values().any(|record| record.senses(unit)) || workers.sense(unit) || asking.senses(unit)
}

/// Whether `unit` is one something here senses, and so one to keep
/// and one a receptor reads: one that holds a name, as `whole` says,
/// where some sense of `records`, or some ask of `workers`, is of
/// that very unit, since a sense or an ask of a unit above it never
/// said that name; any other as [`sensed`] says.
pub(super) fn wanted(
    records: &BTreeMap<(String, String), Record>,
    (workers, asking): (&machines::Machines, &Asking),
    unit: &Unit,
    whole: bool,
) -> bool {
    if whole {
        let very = |asked: &Unit| asked == unit;
        records.values().any(|record| record.names(unit)) || workers.units().any(very)
    } else {
        sensed(records, (workers, asking), unit)
    }
}

/// Why a unit of the source `reads` reads isn't kept where the tray
/// has no room for it ([`Reads::full`]), and how many of the units
/// it is counted beside are held for worker machines alone, no sense
/// of `records` being of them, where any are: a machine's ask holds
/// a unit as a cell's sense does, so a tray may be full of what no
/// cell of this machine senses.
fn no_room(
    reads: &Reads,
    units: &BTreeMap<Unit, Kept>,
    records: &BTreeMap<(String, String), Record>,
) -> String {
    let beside = units.keys().filter(|unit| counted(unit) == reads.counts());
    let unsensed = |unit: &&Unit| !records.values().any(|record| record.senses(unit));
    match beside.filter(unsensed).count() {
        0 => reads.full(),
        held => format!("{}, {held} of them for worker machines alone", reads.full()),
    }
}

/// Marks each of `records` that senses `unit`, whose last move a lane
/// alone said, as moved by a saying that may wake its cell, the node's
/// own word now saying what the lane said; whether any was. Of a unit
/// that holds a name, `whole`, only a record of that very unit is.
fn rouse_for(records: &mut BTreeMap<(String, String), Record>, unit: &Unit, whole: bool) -> bool {
    let mut roused = false;
    for record in records.values_mut() {
        roused |= (!whole || record.names(unit)) && record.rouse_for(unit);
    }
    roused
}

/// Tells each of `records` that takes it what `event` says moved of
/// `unit`, ended or not as `ends` says, `at` that time, each at a
/// count of its own past `seq`; one told nothing of a unit that
/// `lay` unsensed is told how it stands in place of what moved
/// ([`Record::stood`]). The unit moved at the count the last of them
/// took, and at the next where none took the move, which `seq` then
/// is. Each is told by a saying that may wake its cell where it
/// `wakes`. Of a unit that holds a name, `whole`, only a record of
/// that very unit is told. Only a record whose cell is told as far
/// as `told_to`, how far the unit is told with this move, by the
/// fence `fences` says it is held to, is told; one held stricter
/// awaits the unit, and one the unit was kept from as far as it
/// `was` told is told how it stands, as one told nothing of a unit
/// that lay unsensed is ([`super::fenced`]). The address of each
/// cell so told.
fn told_each(
    (records, fences): (&mut BTreeMap<(String, String), Record>, &Fences),
    (unit, event, ends): (&Unit, &Event, bool),
    (was, told_to): (Bound, Bound),
    (lay, whole): (bool, bool),
    (at, seq): (&str, &mut u64),
    wakes: bool,
) -> BTreeSet<String> {
    let (untold, mut fed) = (*seq, BTreeSet::new());
    for ((session, _), record) in records.iter_mut() {
        if whole && !record.names(unit) {
            continue;
        }
        if !fences.tells(session, told_to) {
            record.kept_from(unit);
            continue;
        }
        let awaited = lay || !fences.tells(session, was);
        let stood = awaited && record.stood(unit, (&event.fields, ends), at, *seq + 1, wakes);
        if stood || record.take(event, ends, at, *seq + 1, wakes) {
            *seq += 1;
            fed.insert(record.cell.clone());
        }
    }
    *seq += u64::from(*seq == untold);
    fed
}

impl Tray {
    /// Takes `lines` as [`Self::found_by`] does, the node's own word
    /// or the person's.
    ///
    /// # Errors
    ///
    /// As [`Self::found_by`]'s.
    pub(in crate::node) fn found(
        &self,
        source: &str,
        lines: &[Value],
        now: i64,
    ) -> Result<Found, String> {
        self.found_by(source, lines, now, Sayer::Own)
    }

    /// Takes `lines`, what a receptor of `source` said its units hold
    /// at `now` (milliseconds since the epoch): each of a unit some
    /// sense here is of, or some machine asks of, is kept, and where it
    /// moved, every sense that takes it is told; one kept for an agents'
    /// machine alone counts as moved and feeds no cell. A line of a unit
    /// that holds a name is kept only where a sense or a worker machine's
    /// ask is of that very unit, and told only to such a sense. A line
    /// that is none of the source's is refused whole and the rest are
    /// still taken; a field its source has none of is left out of a line
    /// that is kept, and said as a reason is.
    /// Each record it moves is marked as moved by a saying that may
    /// wake its cell where `by` is the node's own or the person's, as
    /// is each that a lane's move it finds again moved ([`rouse_for`]).
    /// Each unit kept is marked as read on this machine as of `now`
    /// where `by` is no word of the machine that made this one
    /// ([`Tray::said_here`]); where it is, each line is told only as
    /// far as the fence it was asked for ([`super::fenced`]).
    ///
    /// # Errors
    ///
    /// When `source` is one this node keeps nothing of, neither
    /// `changes` nor one the table it read says, or more lines are
    /// said at once than [`changes::MOST_AT_ONCE`].
    pub(super) fn found_by(
        &self,
        source: &str,
        lines: &[Value],
        now: i64,
        by: Sayer<'_>,
    ) -> Result<Found, String> {
        let open = self.open();
        let reads = Reads::of(source, open.as_deref())?;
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
            fences,
            machines,
            asking,
            unrested,
            ..
        } = &mut *held;
        machines.let_go();
        let (mut room, mut full, mut why) = (reads.room(units.keys()), false, None);
        let (mut roused, mut asked, from, wakes) = (false, false, *seq, by.wakes());
        for line in lines {
            let Some(said) = found.taken(reads.line(line)) else {
                continue;
            };
            let whole = reads.named(&said.unit);
            if !wanted(records, (&*machines, &*asking), &said.unit, whole) {
                found.unwanted += 1;
                continue;
            }
            let was = units.get(&said.unit);
            // Whether this is the first word of it since it lay unsensed.
            let lay = was.is_some_and(|kept| kept.unsensed);
            let event = Event::read(&said.unit, was.map(|kept| &kept.fields), &said.fields);
            let here = by.read_here(was.and_then(|kept| kept.here), now);
            let bound = fenced::Line::of(by, &said.unit, was, &said.fields);
            let (was, behind) = (was.map(|kept| kept.ended), older(&said.fields, was));
            // A line that says no state leaves a change that ended as it
            // ended: only a state that goes on opens it again.
            let stateless = !said.fields.contains_key(STATE);
            let ends = said.ends || (stateless && was == Some(true));
            // A read older than the one kept is from a copy behind the
            // last, and says again what was, not what moved.
            if behind || (event.changed.is_empty() && was == Some(ends)) {
                found.same += 1;
                if let Some(kept) = units.get_mut(&said.unit) {
                    (kept.said, kept.here) = (kept.said.again(now), here);
                    kept.told_to = bound.leaves(!behind, lay);
                    *unrested = true;
                    if wakes && kept.lanes_alone {
                        kept.lanes_alone = false;
                        roused |= rouse_for(records, &said.unit, whole);
                    }
                    // Where it lay unsensed this is the reading its
                    // new askers waited on, as it is where it is told
                    // further than the unit was.
                    let (told, unit) = ((&mut *records, &*fences), (&said.unit, kept));
                    let counted = (&at[..], &mut *seq);
                    let fed = unsensed::said_anew(told, unit, bound.was, counted, (wakes, whole));
                    found.fed.extend(fed);
                }
                continue;
            }
            if was.is_none() && room == 0 && !full {
                // Those neither a sense nor an agents' machine is of any
                // longer go first, once a saying.
                let others = (&*machines, &*asking);
                units.retain(|unit, _| wanted(records, others, unit, reads.named(unit)));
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
            asked |= asking.senses(&said.unit);
            let told_to = bound.leaves(true, true);
            let (told, moved) = ((&mut *records, &*fences), (&said.unit, &event, ends));
            let (bounds, lay) = ((bound.was, told_to), (lay, whole));
            let fed = told_each(told, moved, bounds, lay, (&at, &mut *seq), wakes);
            found.fed.extend(fed);
            let kept = Kept {
                fields: event.fields,
                ended: ends,
                said: Said::after(units.get(&said.unit).map(|kept| kept.said), now),
                moved: *seq,
                lanes_alone: by == Sayer::Lanes,
                here,
                told_to,
                unsensed: false,
                said_anew: 0,
            };
            units.insert(said.unit, kept);
            *unrested = true;
        }
        // The count moved with each unit that did, and with each said
        // anew, which is a word to a worker machine that asks of it.
        machines.moved(usize::from(*seq > from));
        *unrested |= let_go(units, now);
        drop(held);
        // Only a record that moved is a word to a cell that waits, and
        // one a lane moved that may now wake its cell to the node; a
        // unit a place senses that moved is a word to that place.
        if !found.fed.is_empty() || roused || asked {
            self.told.send_modify(|told| *told += 1);
        }
        Ok(found)
    }
}

/// Whether `said` was last updated before what is `kept` was, where
/// both name when as a time; a line naming none, or one of the same
/// second, is no older, as is any where nothing is kept.
fn older(said: &changes::Fields, kept: Option<&Kept>) -> bool {
    let when = |fields: &changes::Fields| {
        let [time] = fields.get(UPDATED)?.as_slice() else {
            return None;
        };
        time.parse::<jiff::Timestamp>().ok()
    };
    when(said)
        .zip(kept.and_then(|kept| when(&kept.fields)))
        .is_some_and(|(said, kept)| said < kept)
}
