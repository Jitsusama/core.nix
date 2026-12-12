//! The records a gathering found under a key no sense stands at now,
//! each to be kept on where the same cell's same want comes to stand
//! under another key in that gathering.
//!
//! A cell's records are kept by the session its presence names and its
//! want's id, and a session two presences name is kept by a second key
//! as well ([`crate::node::sensing`]). So a cell can come to be kept
//! under another key between two gatherings while its senses stay as
//! they were: a row of 10 December 2026 saw a seat going from idle to
//! busy have its six senses lowered and taken again in one gathering.
//! Were each newly taken, it would be at a new count, word to a cell
//! that waits, of nothing that moved. So a record left under a key no
//! sense stands at is moved whole to the new one, at its count and as
//! read as it was, where the cell's address, the want's id and how it
//! stands are the same; any other is newly taken.

use std::collections::{BTreeMap, BTreeSet};

use super::Cell;
use super::record::{Record, Stands};
use crate::sense::{Refused, Wanted};

/// A sense's record by the session its cell is kept by and the id
/// its want goes by.
type Key = (String, String);

/// The keys left, each by the cell's address and the want's id, and
/// what moved of them.
pub(super) struct Left {
    keys: BTreeMap<(String, String), Key>,
    /// Whether a record moved, so what rests moves with it: a node
    /// started again finds it under the key it moved to.
    pub(super) moved: bool,
    /// Whether a record its cell never read moved, which wakes the
    /// cells that wait: one may wait under the new key for it.
    pub(super) unread: bool,
}

impl Left {
    /// The keys of `records` that no sense of `cells` stands at and
    /// that aren't `asked` for, which are set aside ([`super::aside`]).
    /// Where two such keys hold the same cell's same want, the first
    /// by the order of keys is the one kept on; the other goes.
    pub(super) fn of(
        records: &BTreeMap<Key, Record>,
        cells: &BTreeMap<String, Cell>,
        asked: &BTreeSet<Key>,
    ) -> Self {
        let standing: BTreeSet<Key> = cells
            .iter()
            .flat_map(|(session, cell)| {
                let taken = cell.taken.iter().map(|wanted| &wanted.id);
                let refused = cell.refused.iter().map(|refused| &refused.id);
                taken
                    .chain(refused)
                    .map(move |id| (session.clone(), id.clone()))
            })
            .collect();
        let left = records
            .iter()
            .filter(|(key, _)| !standing.contains(*key) && !asked.contains(*key))
            .map(|(key, record)| ((record.cell.clone(), key.1.clone()), key.clone()));
        let mut keys = BTreeMap::new();
        for (of, key) in left {
            keys.entry(of).or_insert(key);
        }
        Self {
            keys,
            moved: false,
            unread: false,
        }
    }

    /// The record left of the cell at `cell` of `wanted`, taken out
    /// of `records`, where it was taken as the same sense; none where
    /// none was left so, the sense then being newly taken.
    pub(super) fn wanted(
        &mut self,
        records: &mut BTreeMap<Key, Record>,
        cell: &str,
        wanted: &Wanted,
    ) -> Option<Record> {
        let stands = Stands::Taken(wanted.sense.clone());
        self.taken(records, cell, &wanted.id, &stands)
    }

    /// As [`Self::wanted`], of a sense refused, where it was refused
    /// as `refused` says.
    pub(super) fn refused(
        &mut self,
        records: &mut BTreeMap<Key, Record>,
        cell: &str,
        refused: &Refused,
    ) -> Option<Record> {
        let stands = Stands::Refused(refused.clone());
        self.taken(records, cell, &refused.id, &stands)
    }

    /// The record left of the cell at `cell` by the want `id`, taken
    /// out of `records`, where it stands as `stands`.
    fn taken(
        &mut self,
        records: &mut BTreeMap<Key, Record>,
        cell: &str,
        id: &str,
        stands: &Stands,
    ) -> Option<Record> {
        let of = (cell.to_owned(), id.to_owned());
        let key = self.keys.get(&of)?;
        if records
            .get(key)
            .is_none_or(|record| &record.stands != stands)
        {
            return None;
        }
        let key = self.keys.remove(&of)?;
        let record = records.remove(&key)?;
        self.moved = true;
        self.unread |= !record.was_read();
        Some(record)
    }
}
