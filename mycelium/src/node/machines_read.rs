//! The machines' records as the kinds built at one moment read them.
//!
//! The cells and the networks are made of the machines' records and
//! the `machine` kind serves them. A word that wakes the watches of
//! the three has them wait to one moment ([`daemon::Built::due`])
//! and each kind built there, one after another, so each read the
//! machines for itself a moment apart: every row the store answers
//! copied and marked, and each machine said as a record, three
//! times over (a node of 37 links spent 130 of a profile's 5,338
//! samples so).
//!
//! A watch waits to its moment after it was woken, and the machines
//! are read after that moment came, so a reading made for one kind
//! as of a moment holds what woke every watch that waited to it:
//! the kinds built as of it are handed the one reading
//! ([`Shared::machines_as_of`]). It is shared no further. A change
//! told to the machines' watches since has them read anew, as of
//! that very moment too; a watch that waited to another moment
//! reads them anew, so a machine come that no count told of is
//! read then, as it always was; and an asker that waited to none,
//! as a get, a list, a watch's first answer and the node's own
//! judgements are, shares no reading at all.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::time::Instant;

use super::{Shared, json_of, millis_at};
use crate::store::Store;
use crate::{daemon, facts};

#[cfg(test)]
thread_local! {
    /// How many times this thread read the machines' records whole,
    /// for the tests that hold the kinds built at one moment to one
    /// reading of them.
    pub(super) static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The moment a watch waited until before it asked, or none for an
/// asker that waited to none ([`daemon::Holds::records_at`]).
pub(super) type AsOf = Option<Instant>;

/// The machines' records as one reading made them.
pub(super) type Machines = Arc<BTreeMap<String, Value>>;

/// The machines' records as last read for a watch that waited to a
/// moment, kept for the kinds built as of the same.
#[derive(Default)]
pub(super) struct Read(Mutex<Option<Kept>>);

/// One reading of the machines' records, and what it was read at.
struct Kept {
    /// The moment the watch it was read for waited until.
    as_of: Instant,
    /// How far the machines' watches had been told when it began.
    told: u64,
    /// The records.
    machines: Machines,
}

impl<S: Store> Shared<S> {
    /// The machines' records ([`Self::machine_records`]) for an asker
    /// that waited until `as_of`: the reading made for a kind built
    /// before it as of that moment, where the machines' watches were
    /// told of nothing since it began, and else one made now, which
    /// is kept for the next kind built as of it. An asker that
    /// waited to no moment is handed a reading of its own.
    pub(super) fn machines_as_of(&self, as_of: AsOf) -> Machines {
        let Some(as_of) = as_of else {
            return Arc::new(self.machine_records());
        };
        // Read before the machines are, so a change told while they
        // are read moves the count past the one this is kept at.
        let told = *self.said.machines.borrow();
        let mut kept = (self.machines_read.0.lock()).unwrap_or_else(PoisonError::into_inner);
        if let Some(last) = kept.as_ref()
            && last.as_of == as_of
            && last.told == told
        {
            return Arc::clone(&last.machines);
        }
        let machines = Arc::new(self.machine_records());
        *kept = Some(Kept {
            as_of,
            told,
            machines: Arc::clone(&machines),
        });
        machines
    }

    /// Every machine of the realm as the node holds it, each saying
    /// whether it is this one, and this one whether its boot's first
    /// look is over ([`Self::lays_own_word`]). The `machine` kind is
    /// served with more laid on each ([`Self::machines_served`]).
    pub(super) fn machine_records(&self) -> BTreeMap<String, Value> {
        #[cfg(test)]
        READ.set(READ.get() + 1);
        let kind = "machine";
        self.known_machines()
            .into_iter()
            .map(|machine| {
                let heard = millis_at(&machine.measured_at);
                let mut fields = json_of(&machine);
                if let Some(fields) = fields.as_object_mut() {
                    self.lays_own_word(&machine.name, fields);
                }
                let record = daemon::record(kind, &machine.name, heard, fields);
                (daemon::key(kind, &machine.name), record)
            })
            .collect()
    }

    /// Every machine of the realm as last known: this one as its minute's
    /// measure found it, once there has been one, then each other one as
    /// its links last carried it.
    pub(super) fn known_machines(&self) -> Vec<facts::Machine> {
        let here = self
            .measured
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        here.into_iter().chain(self.others()).collect()
    }
}
