//! What a reader is answered of a cell's tray: the records it may be
//! shown, and how many of its own it was kept from and why.
//!
//! A reader proved only by the name its process gives
//! ([`Proof::Named`]) is shown only records of units the person's
//! table opens to every cell. A row of 10 December 2026: one so
//! proved was answered nothing of the rest, and nothing said so, so a
//! wait of an hour on them read as an hour in which nothing moved. So
//! an answer to a reader kept from records of its own says how many
//! of its wants hold them, and why, in a line no reader takes for a
//! record; what it is shown stays as it was. The risk desk's read of
//! that day: a count of those that moved past the count it asks after
//! would tell it, asked again and again, the minute each moved, so
//! the count is of wants, whatever it asks after.

use std::sync::PoisonError;

use serde_json::{Value, json};

use super::record::{Record, Stands};
use super::{Reader, Tray, lanes};
use crate::declared::Kind;
use crate::node::asker::Proof;

/// Why a reader proved only by name is kept from records of its own
/// cell ([`Tray::answered`]), said beside how many.
const HELD_BACK: &str = "the node proves which session asks only by the name its process \
                         gives, so it shows it only records of units the person's table \
                         opens to every cell; these are of units open to some fences only, \
                         or the node hasn't read the table yet. A process the node proves \
                         alone, or the person's own login, reads them";

/// How long, in milliseconds, the log goes without saying again of
/// one cell that a read of it was kept from records of its own.
const HELD_SAID_EVERY: i64 = 60_000;

impl Tray {
    /// What `reader` is answered of the cell at `cell` after the count
    /// `after`: its records ([`Self::records`]), as
    /// [`Self::answered`] says them.
    pub(super) fn read(&self, reader: &Reader, cell: &str, after: u64) -> Vec<Value> {
        let records = self.records(reader, cell, after);
        self.answered(reader, cell, records)
    }

    /// What `reader` reads of the cell at `cell` after the count
    /// `after`: a session its own records ([`Self::of`]), the person
    /// every record of that address ([`Self::of_address`]); each unit
    /// told marked where lanes say into the tray ([`lanes::marked`]).
    pub(super) fn records(&self, reader: &Reader, cell: &str, after: u64) -> Vec<Value> {
        let records = match reader {
            Reader::Session(session, proof) => self.of(session, cell, after, *proof),
            Reader::Person(_) => self.of_address(cell, after),
        };
        lanes::marked(records, self.lock().lanes)
    }

    /// `records`, read by `reader` of the cell at `cell`, and after
    /// them, where its proof keeps any records of its own from it,
    /// one line of how many of its wants hold them and why
    /// ([`HELD_BACK`]), which names no unit, want or count of theirs.
    /// It is the same line wherever the reader asks after, so it
    /// moves only as a want first holds a record or goes. It carries
    /// no `want` and no `seq`, so no reader takes it for a record or
    /// asks on past it. The log says, once a
    /// minute a cell at most, that a read was proved only by name and
    /// how many it was kept from, so such a read is found there.
    pub(super) fn answered(
        &self,
        reader: &Reader,
        cell: &str,
        mut records: Vec<Value>,
    ) -> Vec<Value> {
        let Reader::Session(session, proof) = reader else {
            return records;
        };
        let held = self.held_back(session, cell, *proof);
        if held == 0 {
            return records;
        }
        if self.held_said_now(cell, jiff::Timestamp::now().as_millisecond()) {
            said!(
                "mycelium: a read of the cell at {cell} was proved only by the session its \
                 process names, so {held} of its records were held back from it"
            );
        }
        records.push(json!({"held_back": held, "why": HELD_BACK}));
        records
    }

    /// Whether any cell may be shown `record`: a refusal, or a record
    /// of a unit the person's table opens to every cell, once the node
    /// has read it.
    pub(super) fn every_cell_may(&self, record: &Record) -> bool {
        match (&record.stands, self.open().as_deref()) {
            (Stands::Taken(sense), Some(open)) => open.opens(sense.unit(), Kind::Strict),
            (Stands::Taken(_), None) => false,
            (Stands::Refused(_), _) => true,
        }
    }

    /// How many wants of the cell at `cell`, kept by `session`, hold a
    /// record `proof` keeps from being shown, as [`Self::of`] passes
    /// them over: a record to each want, however long ago it moved.
    fn held_back(&self, session: &str, cell: &str, proof: Proof) -> usize {
        if proof == Proof::Alone {
            return 0;
        }
        let first = (session.to_owned(), String::new());
        let held = self.lock();
        held.records
            .range(first..)
            .take_while(|((kept_by, _), _)| kept_by == session)
            .filter(|(_, record)| record.cell == cell && !self.every_cell_may(record))
            .count()
    }

    /// Whether the log is to say now, `now` milliseconds since the
    /// epoch, that a read of the cell at `cell` was kept from records
    /// of its own: where it hasn't of that cell in the last minute.
    /// Only cells said of within the minute are kept.
    fn held_said_now(&self, cell: &str, now: i64) -> bool {
        let mut said = self
            .said_held
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        said.retain(|_, at| now.saturating_sub(*at) < HELD_SAID_EVERY);
        if said.contains_key(cell) {
            return false;
        }
        said.insert(cell.to_owned(), now);
        true
    }
}
