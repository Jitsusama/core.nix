//! A machine's, a receptor's or a builder's record made its cell, of
//! itself alone ([`RecordOf::cell`]). Each such record makes one cell
//! and the mycelium reads no more of it than that cell says, but its
//! key and when it was heard: so two records that make the same cell
//! make the same mycelium, whatever else either says.

use std::collections::HashMap;

use serde_json::Value;

use super::super::Aside;
use super::super::aside::Held;
use super::{Cell, Is, MACHINES, bare, builder_cell, receptor_cell};

/// The kinds of record that each make a cell of themselves alone.
#[derive(Clone, Copy)]
pub(crate) enum RecordOf {
    /// A machine's.
    Machine,
    /// A receptor's.
    Receptor,
    /// A builder's.
    Builder,
}

impl RecordOf {
    /// The cell `record`, one of this kind, makes of itself alone: a
    /// machine's as one that holds no session, and none for a
    /// receptor's or a builder's that makes none.
    pub(crate) fn cell(self, record: &Value) -> Option<Cell> {
        match self {
            Self::Machine => Some(machine_cell(record, &HashMap::new())),
            Self::Receptor => receptor_cell::cell(record),
            Self::Builder => builder_cell(record),
        }
    }
}

/// A machine record as a cell, with how many sessions it holds by name.
pub(super) fn machine_cell(machine: &Value, held: &HashMap<&str, Held>) -> Cell {
    let name = machine["name"].as_str().unwrap_or_default().to_owned();
    let held = held.get(name.as_str()).copied().unwrap_or_default();
    Cell {
        title: machine["model_name"].as_str().map(str::to_owned),
        state: machine["state"].as_str().map(str::to_owned),
        busy: machine["room"]["pressure"]["cpu"].as_f64(),
        runs: Some(held.runs),
        aside: Aside::of_machine(held.unreachable),
        networks: vec![MACHINES.to_owned()],
        ..bare(name, Is::Machine)
    }
}
