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

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::json_of;
use super::network::{self, Holding, Made, Standing};
use super::written::Written;
use crate::daemon;
use crate::networks::{self, Is, Mycelium};
use crate::record::Session;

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
/// with those cells kept for the making after: each written only
/// where it isn't what `last` kept, heard when that was
/// ([`Written::records`]). For one making that gives the networks'
/// records too ([`network::records_of`]), which are made after, of
/// the networks it still holds.
pub(super) fn records_of(
    made: &mut Made,
    last: &Written<networks::Cell>,
) -> (BTreeMap<String, daemon::Record>, Written<networks::Cell>) {
    let cells = std::mem::take(&mut made.mycelium.cells).into_iter();
    let heard = |cell: &networks::Cell| made.heard.get(&cell.name).copied().unwrap_or_default();
    Written::records(
        cells.filter(|cell| cell.is != Is::Builder),
        last,
        |cell| daemon::key(KIND, &cell.name),
        heard,
        |cell, heard| network::record(KIND, &cell.name, heard, cell),
    )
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

/// The fields of a session's cell that say words no other record
/// reads: what it is doing, by its step; its footer; and what it has
/// used ([`network::reads_the_same_but_own`]).
const OWN: [&str; 3] = ["doing", "footer", "usage"];

/// Sets in `session`'s record among `cells` the words only its own
/// cell reads ([`OWN`]), as a making would say them of it running
/// on the node of `machine` and `standing` so: its cell made alone,
/// and those fields of it put in the record kept or taken from it.
/// False where it makes no cell or none is kept by its address, so
/// nothing here says what a making would.
pub(super) fn said_again(
    cells: &mut BTreeMap<String, daemon::Record>,
    session: &Session,
    machine: &str,
    standing: Option<&str>,
) -> bool {
    let lean = network::lean(session, machine, standing);
    let alone = Mycelium::of_records("", &[], [lean], &[], &[], &[], &BTreeSet::new());
    let its = |cell: &networks::Cell| cell.is == Is::Session && cell.name == session.address;
    let Some(made) = alone.cells.iter().find(|cell| its(cell)).map(json_of) else {
        return false;
    };
    says_as(cells, &session.address, Is::Session, &made, &OWN)
}

/// Sets in the record among `cells` of the machine `machine` is the
/// cell of how busy it says it is, the one word of a machine's
/// measure that its own cell alone reads, or takes it from it where
/// it says nothing of it. False where none is kept by its name.
pub(super) fn busy_said(
    cells: &mut BTreeMap<String, daemon::Record>,
    machine: &networks::Cell,
) -> bool {
    says_as(
        cells,
        &machine.name,
        Is::Machine,
        &json_of(machine),
        &["busy"],
    )
}

/// Puts in the record among `cells` of the cell called `name`, one
/// that is `is`, each of `words` as `made` says it, and takes from
/// it each that `made` says nothing of. False where no such record
/// is kept.
fn says_as(
    cells: &mut BTreeMap<String, daemon::Record>,
    name: &str,
    is: Is,
    made: &serde_json::Value,
    words: &[&str],
) -> bool {
    let Some(record) = cells.get_mut(&daemon::key(KIND, name)) else {
        return false;
    };
    let mut said = record.value();
    let Some(fields) = said.as_object_mut() else {
        return false;
    };
    if fields.get("type") != Some(&json_of(&is)) {
        return false;
    }
    for word in words {
        match made.get(word) {
            Some(says) => fields.insert((*word).to_owned(), says.clone()),
            None => fields.remove(*word),
        };
    }
    *record = daemon::Record::from(said);
    true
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
