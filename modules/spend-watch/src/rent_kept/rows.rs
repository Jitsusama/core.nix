//! Each machine the last sample lists, as rent's row of it.

use super::Spent;
use crate::rent::{Machine, Renting};
use crate::time::{parse, rfc3339};
use serde::Serialize;
use std::collections::BTreeMap;

/// One machine's rent.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rented {
    /// An hour as it's listed: its shape while it runs, and its disks.
    pub rate: f64,
    pub today: f64,
    pub month: f64,
    pub running: bool,
    /// Whether its `rate` is short of something the table has no rate
    /// for, which counts as nothing: the shape it runs on, or a kind
    /// of disk it holds, running or not. A reader may then withhold a
    /// sum of the rows. Left out where nothing is left out of its
    /// rate; a stopped machine's shape costs nothing and marks
    /// nothing. A disk of no GB marks nothing either, whatever its
    /// kind: nothing is taken from the rate there. One dropped for a
    /// size out of bounds marks its row, of a kind with a rate or
    /// without: the key is named for the first thing it said and
    /// means a rate short of anything, priced by the table or not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unpriced: bool,
    /// Who asked for it, where its name says.
    pub asked_by: String,
    /// When it was made.
    pub since: String,
}

/// A row for each name among `machines`, with what its name `spent`
/// today and this month. Whether a row is short is asked of the one
/// answer rent's top and the notes are said by, of its own machine
/// ([`Renting::short_of`]): asked here of the shape alone, a machine
/// on a disk kind with no rate read as whole beside a note that said
/// otherwise (round 000459, F1).
pub(super) fn rows(
    renting: &Renting,
    machines: &[Machine],
    spent: &Spent,
) -> BTreeMap<String, Rented> {
    let mut rows: BTreeMap<String, Rented> = BTreeMap::new();
    for machine in machines {
        let (today, month) = spent.get(&machine.name).copied().unwrap_or_default();
        let (rate, running) = (renting.rate(machine), machine.runs());
        let unpriced = renting.short_of(machine).any();
        // Machines of one name, as two zones may hold, are one here as
        // they are in the hours: their rates summed, the first's making.
        rows.entry(machine.name.clone())
            .and_modify(|rented| {
                rented.rate += rate;
                rented.running |= running;
                rented.unpriced |= unpriced;
            })
            .or_insert_with(|| Rented {
                rate,
                today,
                month,
                running,
                unpriced,
                asked_by: renting.asker(&machine.name),
                since: parse(&machine.made).map_or_else(|| machine.made.clone(), rfc3339),
            });
    }
    rows
}
