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
//! same sense is taken and no unit beneath it moved meanwhile. Any
//! other is newly taken and told afresh how things stand, as a
//! record that rested is ([`super::again`]): one whose unit another
//! sense or a room held, and so moved while it waited, was told
//! nothing of that move. One its cell had not read stands again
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

    /// The record set aside by `key` as it stood, where it is of the
    /// cell at `cell` and of `sense`, and no unit of `units` beneath
    /// the sense moved since it was set aside; none where nothing was
    /// set aside by that key or what was no longer stands so, its
    /// sense then being newly taken. Either way it waits no longer.
    pub(super) fn taken(
        &mut self,
        key: &Key,
        cell: &str,
        sense: &Sense,
        units: &BTreeMap<Unit, Kept>,
    ) -> Option<Record> {
        let (record, since) = self.0.remove(key)?;
        let moved = |(unit, kept): (&Unit, &Kept)| sense.unit().holds(unit) && kept.moved > since;
        let stands = record.cell == cell && record.stands == Stands::Taken(sense.clone());
        (stands && !units.iter().any(moved)).then_some(record)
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
