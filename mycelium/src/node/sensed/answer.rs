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
//!
//! A lane of a machine whose sessions run as an account of their own
//! is proved by the hold the kernel names its process in
//! ([`Proof::Held`]), and is shown the records of units the table
//! opens to the fence this node says it started that hold in: a row
//! open to the fenced alone was taken of a fenced lane's cell and
//! read by nobody while every lane read as one only named. What that
//! fence keeps from it is counted and said the same way, naming the
//! fence.

use std::sync::PoisonError;

use serde_json::{Value, json};

use super::record::{Record, Stands};
use super::{Reader, Tray, lanes};
use crate::node::asker::Proof;

/// Why a reader proved only by name is kept from records of its own
/// cell ([`Tray::answered`]), said beside how many.
const HELD_BACK: &str = "the node proves which session asks only by the name its process \
                         gives, so it shows it only records of units the person's table \
                         opens to every cell; these are of units open to some fences only, \
                         or the node hasn't read the table yet. A process the node proves \
                         alone, or the person's own login, reads them";

/// Why a reader proved as `proof` is kept from records of its own cell
/// ([`Tray::answered`]): [`HELD_BACK`], or of one proved by its hold
/// the fence it reads at, which is why.
fn held_why(proof: Proof) -> String {
    let Proof::Held(fence) = proof else {
        return HELD_BACK.to_owned();
    };
    format!(
        "the node judges a session of a hold it started by the fence it says it started that \
         hold in, the strictest where it says none, so it shows it only records of units the \
         person's table opens to a cell that runs {fence}; these are of units shut to such a \
         cell, or the node hasn't read the table yet. The person's own login reads them"
    )
}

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
    /// ([`held_why`]), which names no unit, want or count of theirs.
    /// It is the same line wherever the reader asks after, so it
    /// moves only as a want first holds a record or goes. It carries
    /// no `want` and no `seq`, so no reader takes it for a record or
    /// asks on past it. The log says, once a
    /// minute a cell at most, that a read was proved only by name, or
    /// judged at its hold's fence, and how many it was kept from, so
    /// such a read is found there.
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
            let by = match proof {
                Proof::Held(fence) => format!(
                    "judged as one from a cell that runs {fence}, the fence this node says \
                     it started the asker's hold in"
                ),
                Proof::Alone | Proof::Named => {
                    "proved only by the session its process names".to_owned()
                }
            };
            said!(
                "mycelium: a read of the cell at {cell} was {by}, so {held} of its records \
                 were held back from it"
            );
        }
        records.push(json!({"held_back": held, "why": held_why(*proof)}));
        records
    }

    /// Whether a reader proved as `proof` may be shown `record`: any
    /// record where it reads at no fence ([`Proof::reads_at`]); else a
    /// refusal, or a record of a unit the person's table opens to a
    /// cell fenced as it reads, once the node has read it. So one only
    /// named is shown what every cell may, and one proved by its hold
    /// what that hold's fence may and nothing looser.
    pub(super) fn shows(&self, record: &Record, proof: Proof) -> bool {
        let Some(fence) = proof.reads_at() else {
            return true;
        };
        match (&record.stands, self.open().as_deref()) {
            (Stands::Taken(sense), Some(open)) => open.opens(sense.unit(), fence),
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
            .filter(|(_, record)| record.cell == cell && !self.shows(record, proof))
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
