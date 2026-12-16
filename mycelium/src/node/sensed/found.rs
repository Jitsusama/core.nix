//! A receptor's saying taken into the tray ([`Tray::found`]): each line
//! of a unit some sense here is of, or some room asks of, is kept, and
//! where it moved, every sense that takes it is told.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::asked::Asking;
use super::record::Record;
use super::source::{Reads, counted};
use super::{Held, Kept, Tray, at, let_go, machines};
use crate::sense::changes;
use crate::sense::{Event, Unit};

/// The field a change ends by, where a line says it.
const STATE: &str = "state";

/// The most refusals one saying is answered, each with why.
const MOST_REFUSED: usize = 8;

/// Whose word a saying is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sayer {
    /// The node's own reader's, or the person's own login's: a move
    /// it makes may wake a parked cell it moves a record of.
    Own,
    /// The lanes' account's, on a room ([`super::lanes`]): any lane's
    /// word, so a move it makes wakes no parked cell, since a wake is
    /// a turn the cell pays for, until the node's own word says the
    /// same ([`rouse_for`]).
    Lanes,
}

/// What became of the lines of one saying.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::node) struct Found {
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

/// Whether some sense of `records` is of `unit` or of one above it,
/// or some ask of `workers` or of `asking` is.
fn sensed(
    records: &BTreeMap<(String, String), Record>,
    (workers, asking): (&machines::Machines, &Asking),
    unit: &Unit,
) -> bool {
    records.values().any(|record| record.senses(unit)) || workers.sense(unit) || asking.senses(unit)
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
/// own word now saying what the lane said; whether any was.
fn rouse_for(records: &mut BTreeMap<(String, String), Record>, unit: &Unit) -> bool {
    let mut roused = false;
    for record in records.values_mut() {
        roused |= record.rouse_for(unit);
    }
    roused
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
    /// sense here is of, or some room asks of, is kept, and where it
    /// moved, every sense that takes it is told; one kept for a room
    /// alone counts as moved and feeds no cell. A line that is none
    /// of the source's is refused whole and the rest are still taken.
    /// Each record it moves is marked as moved by a saying that may
    /// wake its cell where `by` is the node's own or the person's, as
    /// is each that a lane's move it finds again moved ([`rouse_for`]).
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
        by: Sayer,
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
            machines,
            asking,
            unrested,
            ..
        } = &mut *held;
        machines.let_go();
        let (mut room, mut full, mut why) = (reads.room(units.keys()), false, None);
        let (mut roused, mut asked) = (false, false);
        for line in lines {
            let said = match reads.line(line) {
                Ok(said) => said,
                Err(why) => {
                    found.refuse(why);
                    continue;
                }
            };
            if !sensed(records, (&*machines, &*asking), &said.unit) {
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
                    if by == Sayer::Own && kept.lanes_alone {
                        kept.lanes_alone = false;
                        roused |= rouse_for(records, &said.unit);
                    }
                }
                continue;
            }
            if was.is_none() && room == 0 && !full {
                // Those neither a sense nor a room is of any longer go
                // first, once a saying.
                units.retain(|unit, _| sensed(records, (&*machines, &*asking), unit));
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
            let event = Event {
                unit: Some(said.unit.clone()),
                changed,
                fields,
            };
            let untold = *seq;
            for record in records.values_mut() {
                if record.take(&event, ends, &at, *seq + 1, by == Sayer::Own) {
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
                lanes_alone: by == Sayer::Lanes,
            };
            units.insert(said.unit, kept);
            *unrested = true;
        }
        machines.moved(found.moved);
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
