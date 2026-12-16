//! The realm's cells as the daemon interface holds them: a record each,
//! keyed by its name, holding exactly the cell `mycelium networks -o json`
//! prints, made by the same model from the same records (`network::made`),
//! so a page drawing the map live and the command never differ.
//!
//! A builder is no cell here: the machines' network names it among its
//! `builders`, and it is a `builder` record of its own.
//!
//! Every cell is made again at each change, as the networks are, and a
//! watch is sent only the cells that changed (`daemon::changes`). Each is
//! held as the bytes it is sent as, made one at a time, so ten thousand
//! build within 32 MB with every session woven in a network of ties, in
//! time that grows with them, as `tests/cells.rs` shows.

use std::collections::{BTreeMap, HashMap};

use super::network::{self, Holding, Made, Standing};
use crate::daemon;
use crate::networks::{self, Is};

/// The kind of a cell's records.
pub const KIND: &str = "cell";

/// The fields of a cell that change while it lives.
pub const LIVE: [&str; 43] = [
    "title",
    "window",
    "footer",
    "standing",
    "doing",
    "asks",
    "asked",
    "want",
    "raised",
    "choices",
    "other",
    "repo",
    "subjects",
    "usage",
    "leads",
    "machine",
    "quest",
    "doubles",
    "plan",
    "mission",
    "cwd",
    "trees",
    "shares",
    "state",
    "busy",
    "runs",
    "unreachable",
    "unreachable_since",
    "parked",
    "paused",
    "paused_by",
    "counts",
    "wanted",
    "sensed_by",
    "fed",
    "networks",
    "started_by",
    "started_by_from",
    "made_by",
    "asked_by",
    "joined",
    "unjoined_since",
    "woven",
];

/// Every cell the node's records make, by key, each session standing as
/// `standing` says: its sessions', its machines' and its receptors'. Each
/// is heard when its own record was.
pub fn records(held: &Holding<'_>, standing: &Standing<'_>) -> BTreeMap<String, daemon::Record> {
    let Made {
        mut mycelium,
        heard,
        ..
    } = network::made(held, standing);
    // The networks are let go before the records are made, and each cell
    // as its record is, so no cell is held beside its record.
    let cells = std::mem::take(&mut mycelium.cells);
    drop(mycelium);
    of_cells(cells, &heard)
}

/// The records of the cells `made` holds, which it is left without,
/// each cell let go as its record is made: for one making that gives
/// the networks' records too ([`network::records_of`]), which are made
/// after, of the networks it still holds.
pub(super) fn records_of(made: &mut Made) -> BTreeMap<String, daemon::Record> {
    of_cells(std::mem::take(&mut made.mycelium.cells), &made.heard)
}

/// Says each of the cells' records `cells` heard when `heard` says
/// its cell was, as a making of the same would ([`of_cells`]): one
/// heard then already is left the very record it was.
pub(super) fn heard_again(
    cells: &mut BTreeMap<String, daemon::Record>,
    heard: &HashMap<String, i64>,
) {
    let kind = daemon::key(KIND, "");
    for (key, record) in cells {
        let name = key.strip_prefix(&kind).unwrap_or(key);
        let latest = heard.get(name).copied().unwrap_or_default();
        network::heard_at(record, latest);
    }
}

/// Each of `cells` but a builder's as its record, by key, heard when
/// `heard` says its own record was.
fn of_cells(
    cells: Vec<networks::Cell>,
    heard: &HashMap<String, i64>,
) -> BTreeMap<String, daemon::Record> {
    cells
        .into_iter()
        .filter(|cell| cell.is != Is::Builder)
        .map(|cell| {
            let latest = heard.get(&cell.name).copied().unwrap_or_default();
            let record = network::record(KIND, &cell.name, latest, &cell);
            (daemon::key(KIND, &cell.name), record)
        })
        .collect()
}

#[cfg(test)]
mod tests;
