//! The records set aside: each the record of a sense its node still
//! judges its cell to want, though no cell holds it now, until that
//! sense is taken again or is wanted no longer.
//!
//! A look leaves a session out for some seconds each time it loads
//! again, and its senses are lowered meanwhile
//! ([`crate::node::sensing`]). Were their records let go, each sense
//! taken again would be newly taken, at a new count: word to a cell
//! that waits, of nothing that moved. So a record waits here, read
//! by nobody, and stands again as it stood where the same cell's
//! same sense is taken and no unit beneath it moved meanwhile. One
//! whose unit another sense or a worker machine held, and so moved
//! while it waited, is newly taken, told how things stand with the
//! fields that differ from what it was told before marked as moved
//! ([`Record::marked_since`]): it was told nothing of the move, and
//! a cell that reads only what moved would miss it. Any other is
//! newly taken and told afresh, as a record that rested is
//! ([`super::again`]). One its cell had not read stands again
//! told as it was, at the node's next count
//! ([`Record::standing_again`]): a cell that reads meanwhile goes
//! on from the highest count it was shown, and would never read a
//! record that stood again beneath it. None is put to rest, so a
//! node that starts meanwhile takes each newly.

use std::collections::{BTreeMap, BTreeSet};

use super::Kept;
use super::record::{Record, Stands};
use crate::sense::{Sense, Unit};

/// A sense's record by the session its cell is kept by and the id
/// its want goes by.
type Key = (String, String);

/// What a sense set aside comes back as, taken again by its cell.
pub(super) enum Back {
    /// Its record as it stood, no unit beneath it having moved.
    Stood(Record),
    /// Its record as it was set aside, a unit beneath it having
    /// moved since: the sense is newly taken and told against it.
    Moved(Record),
}

impl Back {
    /// The record of `back` as it stood, and as it was where a unit
    /// beneath it moved since; neither where nothing came back.
    pub(super) fn split(back: Option<Self>) -> (Option<Record>, Option<Record>) {
        match back {
            Some(Self::Stood(stood)) => (Some(stood), None),
            Some(Self::Moved(before)) => (None, Some(before)),
            None => (None, None),
        }
    }
}

/// `record`, kept apart from the count `since`, as it comes back where
/// it is of the cell at `cell` and of `sense`: as it stood where no
/// unit of `units` beneath the sense moved since, and as moved where
/// one did. None where it is of another cell or sense.
pub(super) fn back(
    record: Record,
    since: u64,
    cell: &str,
    sense: &Sense,
    units: &BTreeMap<Unit, Kept>,
) -> Option<Back> {
    let moved = |(unit, kept): (&Unit, &Kept)| sense.unit().holds(unit) && kept.moved > since;
    let stands = stands(&record, cell, sense);
    let back = if units.iter().any(moved) {
        Back::Moved
    } else {
        Back::Stood
    };
    stands.then(|| back(record))
}

/// Whether `record` is of the cell at `cell` and of `sense` taken, so
/// it may come back to it.
pub(super) fn stands(record: &Record, cell: &str, sense: &Sense) -> bool {
    record.cell == cell && record.stands == Stands::Taken(sense.clone())
}

/// The records set aside, each with the node's count as it was.
#[derive(Default)]
pub(super) struct Aside(BTreeMap<Key, (Record, u64)>);

impl Aside {
    /// Sets aside each of `records` that is of a sense taken, stands
    /// no longer by `standing` and is still `asked` for, at the count
    /// `seq`; and lets go of each set aside before that is asked for
    /// no longer, or stands again, as one refused does.
    pub(super) fn keep(
        &mut self,
        records: &mut BTreeMap<Key, Record>,
        standing: &BTreeSet<Key>,
        asked: &BTreeSet<Key>,
        seq: u64,
    ) {
        let waits = |key: &Key| asked.contains(key) && !standing.contains(key);
        self.0.retain(|key, _| waits(key));
        let leaving: Vec<Key> = records.keys().filter(|key| waits(key)).cloned().collect();
        for key in leaving {
            match records.remove(&key) {
                Some(record) if matches!(record.stands, Stands::Taken(_)) => {
                    self.0.insert(key, (record, seq));
                }
                _ => {}
            }
        }
    }

    /// The record set aside by `key`, where it is of the cell at
    /// `cell` and of `sense`: as it stood where no unit of `units`
    /// beneath the sense moved since it was set aside, and as moved
    /// where one did. None where nothing was set aside by that key or
    /// what was is of another cell or sense, its sense then being
    /// newly taken afresh. Either way it waits no longer.
    pub(super) fn taken(
        &mut self,
        key: &Key,
        cell: &str,
        sense: &Sense,
        units: &BTreeMap<Unit, Kept>,
    ) -> Option<Back> {
        let (record, since) = self.0.remove(key)?;
        back(record, since, cell, sense, units)
    }

    /// Takes in an ask of `session` for what moved of the cell at
    /// `cell` after the count `after`, which shows it none of these
    /// ([`Record::asked_aside`]). One by a count at or past a
    /// record's is a word that its reader has it only where its
    /// asker `may` be shown it; one from beneath leaves it unread
    /// whoever asks, which costs a telling and never loses one.
    pub(super) fn asked(
        &mut self,
        session: &str,
        cell: &str,
        after: u64,
        may: impl Fn(&Record) -> bool,
    ) {
        let first = (session.to_owned(), String::new());
        let its = self.0.range_mut(first..);
        for (_, (record, _)) in its.take_while(|((kept_by, _), _)| kept_by == session) {
            if record.cell == cell && (record.seq > after || may(record)) {
                record.asked_aside(after);
            }
        }
    }
}
